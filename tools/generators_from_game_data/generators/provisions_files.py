"""
The game values behind provisions, and the live check of the provisions methods.

The generators window and the command line share this file. It needs no window.
"""

import re
import sys
import tempfile
from pathlib import Path

from settings_files import MOD_ROOT, PROVISIONS, load_module, number_text

sys.path.insert(0, str(MOD_ROOT / "tools" / "shared"))
from pdx_tree import PREFIXES  # noqa: E402

MILK = "milk"  # A recipe share of food from the herd. It is not a good and needs no input.
# Values outside the settings that the provisions system depends on, and the mod files that hold them
VALUE_FILES = {"goods": "in_game/common/goods/MnT_provisions.txt", "defines": "loading_screen/common/defines/MnT_Defines.txt",
               "pops": "in_game/common/pop_types/MnT_pop_types.txt", "demand": "in_game/common/scripted_effects/MnT_provisions.txt",
               "food_goods": "in_game/common/goods/03_food.txt"}
# The wealth system has its own copy of SUBSISTENCE_AGRICULTURE
WEALTH_FILE, WEALTH_FOOD = "in_game/common/script_values/mnt_wealth_tuning.txt", "mnt_wealth_subsistence_food_per_peasant"
GOODS_FOLDER = "in_game/common/goods"
DEMAND_DIVIDE = r"(name = mnt_food divide = )([0-9.]+)"


def block_of(text, header):
    """(start, end) of the block that opens with this header, by brace count. None when it is missing."""
    match = re.search(r"(?m)^[ \t]*" + re.escape(header) + r"\s*=\s*\{", text)
    if not match:
        return None
    depth, comment = 0, False
    for index in range(match.end() - 1, len(text)):
        # Braces in comments do not count: some goods keep their old demand blocks commented out
        char = text[index]
        if comment:
            comment = char != "\n"
        elif char == "#":
            comment = True
        else:
            depth += {"{": 1, "}": -1}.get(char, 0)
            if depth == 0:
                return match.start(), index + 1
    return None


def inner_block(text, header, span):
    """(start, end) of a block inside span, in the whole text's positions. None when it is missing."""
    found = block_of(text[span[0]:span[1]], header) if span else None
    return (span[0] + found[0], span[0] + found[1]) if found else None


def prefixed(name):
    """The name with each prefix a mod file can put before it, such as REPLACE:, and then without one."""
    return [prefix + name for prefix in PREFIXES] + [name]


def good_span(text, good):
    """(start, end) of a good's block, with or without a prefix such as REPLACE:. None when it is missing."""
    return next((span for span in (block_of(text, name) for name in prefixed(good)) if span), None)


def pop_span(text, pop):
    """(start, end) of the block that sets a pop type's food, with or without a prefix. None when it is missing."""
    return next((span for span in (block_of(text, name) for name in prefixed(pop))
                 if span and value_in(text, "pop_food_consumption", span) is not None), None)


def luxury_spans(text, good):
    """(demand_add span, demand_multiply span) of a good. Either is None when it is missing."""
    span = good_span(text, good)
    return inner_block(text, "demand_add", span), inner_block(text, "demand_multiply", span)


def add_lines(text, span, lines):
    """The text with lines put just before the closing brace of span, one tab deeper than that brace."""
    close = span[1] - 1
    start = text.rfind("\n", 0, close) + 1
    indent = re.match(r"[ \t]*", text[start:close]).group(0) + "\t"
    newline = "\r\n" if "\r\n" in text else "\n"
    if text[start:close].strip():
        # The brace shares its line with other text: start a new line
        return text[:close] + newline + "".join(indent + line + newline for line in lines) + text[close:]
    return text[:start] + "".join(indent + line.replace("\n", newline + indent) + newline for line in lines) + text[start:]


def remove_line(text, key, span):
    """The text without the line that sets key inside span."""
    found = re.search(r"(?m)^[ \t]*" + re.escape(key) + r"\s*=\s*-?[0-9.]+[^\n]*\n?", text[span[0]:span[1]])
    return text[:span[0] + found.start()] + text[span[0] + found.end():] if found else text


def remove_if_empty(text, span):
    """The text without the block at span when only comments and blank space are left in it."""
    if span is None or re.sub(r"#[^\n]*", "", text[text.index("{", span[0]) + 1:span[1] - 1]).strip():
        return text
    start, end = text.rfind("\n", 0, span[0]) + 1, span[1]
    end = text.index("\n", end) + 1 if "\n" in text[end:] else end
    return text[:start] + text[end:]


def value_in(text, key, span=None):
    """The number after "key =" inside span (or anywhere), as text. None when it is missing."""
    start, end = span or (0, len(text))
    match = re.search(r"(?m)^[ \t]*" + re.escape(key) + r"\s*=\s*(-?[0-9.]+)", text[start:end])
    return match.group(1) if match else None


def set_value_in(text, key, value, span=None):
    """The text with the number after "key =" inside span replaced. The line's comment stays."""
    start, end = span or (0, len(text))
    current = value_in(text, key, span)
    if current is not None and float(current) == float(value):
        return text
    part, count = re.subn(r"(?m)^([ \t]*" + re.escape(key) + r"\s*=\s*)(-?[0-9.]+)", lambda match: match.group(1) + value,
                          text[start:end], count=1)
    if not count:
        raise ValueError(f"{key} is missing.")
    return text[:start] + part + text[end:]


def read_game_values(mod_folder):
    """{"price", "food", "subsistence", "pops": {pop type: food}} as text, from the mod's files."""
    texts = {key: (mod_folder / path).read_bytes().decode("utf-8-sig") for key, path in VALUE_FILES.items()}
    goods = block_of(texts["goods"], "provisions")
    pops = {}
    for match in re.finditer(r"(?m)^((?:\w+:)?(\w+))\s*=\s*\{", texts["pops"]):
        food = value_in(texts["pops"], "pop_food_consumption", block_of(texts["pops"], match.group(1)))
        if food is not None:
            pops[match.group(2)] = food
    # Luxury food: goods with demand_add "all" (units per food) and demand_multiply (each class's food)
    luxury, goods_at = {}, {}
    for path in sorted((mod_folder / GOODS_FOLDER).glob("*.txt")):
        text = path.read_bytes().decode("utf-8-sig")
        for match in re.finditer(r"(?m)^(?:\w+:)?(\w+)\s*=\s*\{", text):
            good = match.group(1)
            goods_at.setdefault(good, f"{GOODS_FOLDER}/{path.name}")
            add_span, multiply_span = luxury_spans(text, good)
            add = value_in(text, "all", add_span) if add_span else None
            if add is not None and multiply_span and good not in luxury:
                start, end = multiply_span
                luxury[good] = {"add": add, "multiply": dict(re.findall(r"(?m)^[ \t]*(\w+)\s*=\s*(-?[0-9.]+)", text[start:end]))}
    return {"price": value_in(texts["goods"], "default_market_price", goods), "food": value_in(texts["goods"], "food", goods),
            "subsistence": value_in(texts["defines"], "SUBSISTENCE_AGRICULTURE"), "pops": pops, "luxury": luxury,
            "goods_at": goods_at}


def linked_values(values):
    """The values that follow the provisions price, food and subsistence food. None when one is not a number."""
    try:
        price, food, subsistence = float(values["price"]), float(values["food"]), float(values["subsistence"])
    except (TypeError, ValueError):
        return None
    if food <= 0:
        return None
    return {"food_price": number_text(round(price / food, 5)), "base_production": number_text(round(subsistence / food, 5)),
            "divide": number_text(food)}


def copies_that_differ(mod_folder, values):
    """[(name, file, the number it has, the number it needs)] for each value that must follow the provisions price, food
    or subsistence food and does not. Apply in the window writes them all, so a difference comes from an edit by hand."""
    linked = linked_values(values)
    if linked is None:
        return []
    texts = {path: (mod_folder / path).read_bytes().decode("utf-8-sig") if (mod_folder / path).is_file() else ""
             for path in (VALUE_FILES["goods"], VALUE_FILES["defines"], VALUE_FILES["demand"], WEALTH_FILE)}
    goods = texts[VALUE_FILES["goods"]]
    divide = re.search(DEMAND_DIVIDE, texts[VALUE_FILES["demand"]])
    copies = [("base_production", VALUE_FILES["goods"], value_in(goods, "base_production", block_of(goods, "provisions")), linked["base_production"]),
              ("FOOD_PRICE", VALUE_FILES["defines"], value_in(texts[VALUE_FILES["defines"]], "FOOD_PRICE"), linked["food_price"]),
              ("mnt_food divide", VALUE_FILES["demand"], divide and divide.group(2), linked["divide"]),
              (WEALTH_FOOD, WEALTH_FILE, value_in(texts[WEALTH_FILE], WEALTH_FOOD), values["subsistence"])]
    return [copy for copy in copies if copy[2] is not None and float(copy[2]) != float(copy[3])]


def write_game_values(mod_folder, values, text_of):
    """{path: text} for the files these values change. text_of(path) gives a file's current text."""
    linked = linked_values(values)
    if linked is None:
        raise ValueError("the provisions price, food or subsistence food is not a number.")
    paths = {key: mod_folder / path for key, path in VALUE_FILES.items()}
    out = {}
    text = text_of(paths["goods"])
    for key, value in (("default_market_price", values["price"]), ("food", values["food"]),
                       ("base_production", linked["base_production"])):
        text = set_value_in(text, key, value, block_of(text, "provisions"))
    out[paths["goods"]] = text
    text = set_value_in(text_of(paths["defines"]), "SUBSISTENCE_AGRICULTURE", values["subsistence"])
    out[paths["defines"]] = set_value_in(text, "FOOD_PRICE", linked["food_price"])
    path = mod_folder / WEALTH_FILE
    if path.is_file():
        out[path] = set_value_in(text_of(path), WEALTH_FOOD, values["subsistence"])
    text = text_of(paths["pops"])
    for pop, food in values["pops"].items():
        text = set_value_in(text, "pop_food_consumption", food, pop_span(text, pop))
    out[paths["pops"]] = text
    text, count = re.subn(DEMAND_DIVIDE, lambda match: match.group(1) + linked["divide"], text_of(paths["demand"]), count=1)
    if not count:
        raise ValueError("the monthly provisions demand script has no divide by food.")
    out[paths["demand"]] = text
    # Luxury goods: demand_add is the units that hold one food, so it follows the good's food value.
    # A new luxury good gets the lines it is missing; a removed one loses its "all" line and its class lines.
    for good in values.get("removed_luxury", []):
        path = mod_folder / values["goods_at"][good]
        text = out.get(path) or text_of(path)
        add_span, _ = luxury_spans(text, good)
        if add_span:
            text = remove_line(text, "all", add_span)
            text = remove_if_empty(text, luxury_spans(text, good)[0])
        for pop in values["pops"]:
            _, multiply_span = luxury_spans(text, good)
            if multiply_span:
                text = remove_line(text, pop, multiply_span)
        _, multiply_span = luxury_spans(text, good)
        if multiply_span:
            text = remove_if_empty(text, multiply_span)
        out[path] = text
    for good, demand in values.get("luxury", {}).items():
        food = values.get("food_per_unit", {}).get(good, 0)
        if food <= 0:
            continue
        path = mod_folder / values["goods_at"][good]
        text = out.get(path) or text_of(path)
        units = number_text(round(1 / food, 5))
        add_span, _ = luxury_spans(text, good)
        if add_span is None:
            text = add_lines(text, good_span(text, good), ["demand_add = {\n\tall = " + units + "\n}"])
        elif value_in(text, "all", add_span) is None:
            text = add_lines(text, add_span, ["all = " + units])
        else:
            text = set_value_in(text, "all", units, add_span)
        if luxury_spans(text, good)[1] is None:
            text = add_lines(text, good_span(text, good), ["demand_multiply = {\n}"])
        for pop, amount in demand["multiply"].items():
            _, multiply_span = luxury_spans(text, good)
            if value_in(text, pop, multiply_span) is None:
                text = add_lines(text, multiply_span, [f"{pop} = {amount}"])
            else:
                text = set_value_in(text, pop, amount, multiply_span)
        out[path] = text
    return out


class ProvisionsModel:
    """The provisions script's own check, run on the unsaved settings, so each method's health shows while you type."""

    def __init__(self):
        self.module = load_module(PROVISIONS, "provisions_methods_live")
        self.game, self.results, self.problem = None, {}, None
        self.food_per_unit = {}
        self.added = set()  # Production methods that Apply adds to the building files
        self.converted = set()  # Other production methods that Apply turns into provisions methods
        self.army_eaters, self.army_pending = {}, []  # Army maintenance demands whose provisions line Apply writes
        self.temp = Path(tempfile.gettempdir()) / "mnt_provisions_live_settings.txt"

    def game_folder(self):
        return self.module.get_from_config("Paths", "game_directory")

    def load_game(self):
        """Reads the goods and every building file. Run again after a run changes the building files."""
        module = self.module
        goods, building_names, prices, food_per_provisions, methods = module.read_game()
        slots, others, slot_of = self.read_slots(set(goods), methods)
        self.game = {"goods": goods, "building_names": building_names, "prices": prices, "methods": methods,
                     "food_per_provisions": food_per_provisions, "script_values": module.read_script_values(),
                     "places": module.locate(list(methods) + list(others)), "slots": slots, "others": others,
                     "slot_of": slot_of, "fields": self.fields}
        self.values = read_game_values(module.MOD_FOLDER)
        self.army_eaters = module.army_food()

    def read_slots(self, goods, methods):
        """Each production methods block in a building is one slot: one of its production methods runs at a time.
        Returns the slots of each building with provisions methods, the other production methods in them,
        and each provisions method's (building, slot number)."""
        module = self.module
        game_folder, mod = module.get_from_config("Paths", "game_directory"), str(module.MOD_FOLDER)
        buildings = module.load_folder("in_game/common/building_types", game_folder, mod)
        shared = module.load_folder("in_game/common/production_methods", game_folder, mod)
        slots, others, slot_of, users, fields = {}, {}, {}, {}, {}
        for building, (block, _, _) in buildings.items():
            building_slots = []
            for key, _, value in block:
                if key not in ("unique_production_methods", "possible_production_methods") or not isinstance(value, list):
                    continue
                is_shared = key == "possible_production_methods"
                names = []
                for name, _, method in value:
                    if is_shared:
                        method = shared[name][0] if name in shared else None
                        users[name] = users.get(name, 0) + 1
                    names.append((name, method))
                    if isinstance(method, list):
                        fields[name] = {key: module.get(method, key) for key in ("icon_type", "icon", "category")
                                        if module.get(method, key)}
                building_slots.append({"shared": is_shared, "methods": names})
            if not any(name in methods for slot in building_slots for name, _ in slot["methods"]):
                continue
            for slot in building_slots:
                for name, method in slot["methods"]:
                    if name not in methods and isinstance(method, list):
                        others.setdefault(name, {
                            "inputs": {good: float(amount) for good, _, amount in method if good in goods and isinstance(amount, str)
                                       and re.fullmatch(r"[0-9.]+", amount)},
                            "produced": module.get(method, "produced"), "output": float(module.get(method, "output") or 0),
                            "shared": slot["shared"]})
                slot["methods"] = [name for name, _ in slot["methods"]]
            slots[building] = building_slots
            for number, slot in enumerate(building_slots, 1):
                for name in slot["methods"]:
                    if name in methods:
                        slot_of.setdefault(name, (building, number))
        for name, info in others.items():
            info["users"] = users.get(name, 1)
        self.fields = fields
        return slots, others, slot_of

    def analyse(self, lines, values=None):
        """values: the game values as edited. The check uses their provisions price and food."""
        module, game = self.module, self.game
        if game is None:
            return
        prices, food_per_provisions = game["prices"], game["food_per_provisions"]
        if values and linked_values(values):
            prices = dict(prices, **{module.PROVISIONS: float(values["price"])})
            food_per_provisions = float(values["food"])
        self.prices = prices
        self.temp.write_text("\n".join(lines), encoding="utf-8-sig")
        module.SETTINGS_FILE = self.temp
        try:
            self.food_per_unit, settings = module.read_settings(game["goods"], game["building_names"], game["methods"], game["script_values"])
        except module.Problem as problem:
            self.problem = str(problem)
            return
        self.problem = None
        self.army_pending = [plan for plan in module.army_plans(self.army_eaters, food_per_provisions) if plan["changed"]]
        self.results, self.raw = {}, {}
        for name, method in game["methods"].items():
            result = module.check(name, method, settings.get(name), game["places"].get(name, []), self.food_per_unit,
                                  food_per_provisions, prices, game["script_values"])
            self.results[name] = self.summary(result)
            self.raw[name] = result

    def summary(self, result):
        """Health is about profit only. Work for Apply and problems this window cannot fix are flags."""
        module, prices = self.module, getattr(self, "prices", self.game["prices"])
        inputs = dict(result.get("amounts", result["inputs"]), **result.get("milk", {}))
        output = result.get("new_output", result["output"])
        profit = output * prices.get(result["produced"], 0) - sum(prices.get(good, 0) * amount for good, amount in inputs.items())
        margin, health, reasons = result["margin"], "good", []
        if margin is None:
            health = "none"
            if output > 0:
                reasons.append("The output has no price.")
        elif margin < 0:
            health = "bad"
            reasons.append(f"Loses money: profit {margin * 100:+.0f}%.")
        elif module.below_min(result):
            health = "warn"
            reasons.append(f"Profit {margin * 100:+.0f}% is below the min of {result['min_profit'] * 100:+.0f}%.")
        elif module.above_max(result):
            health = "warn"
            reasons.append(f"Profit {margin * 100:+.0f}% is above the max of {result['max_profit'] * 100:+.0f}%.")
        flags, pending = [], ""
        places = result["places"]
        if result["setting"] is None:
            flags.append("Not in settings. Sync From Files adds it.")
        elif len(places) > 1:
            flags.append(f"Defined {len(places)} times in the mod. Apply cannot write it.")
        elif result["name"] in self.added:
            pending = "Apply adds it."
        elif result["name"] in self.converted:
            pending = "Apply makes it a provisions method."
        elif not places:
            flags.append("Only in vanilla. Copy it into the mod before Apply can write it.")
        elif result["changes"]:
            parts = []
            for good, old, new in result["changes"]:
                old, new = (number_text(value) if isinstance(value, float) else value for value in (old, new))
                parts.append(good if good == "generator note" else f"+{good} {new}".strip() if old is None else f"-{good} {old}" if new is None else f"{good} {old} → {new}")
            pending = "Apply writes: " + ", ".join(parts)
        return {"health": health, "reasons": reasons, "flags": flags, "pending": pending, "name": result["name"],
                "margin": margin, "profit": profit, "inputs": inputs, "output": output, "food_out": result["food_out"],
                "in_settings": result["setting"] is not None, "owners": result["owners"]}


def block_pairs(inside):
    """The key = value pairs inside a block on one line. A nested block stays whole as its pair's value."""
    pairs, index = [], 0
    while match := re.compile(r"\s*([\w.:]+\s*=\s*)").match(inside, index):
        index = match.end()
        if inside.startswith("{", index):
            depth, end = 0, index
            while end < len(inside):
                depth += {"{": 1, "}": -1}.get(inside[end], 0)
                end += 1
                if depth == 0:
                    break
        else:
            end = re.compile(r"[^\s{}]*").match(inside, index).end()
        pairs.append(match.group(1) + inside[index:end])
        index = end
    return pairs


def rewrite_amounts(block, inputs, output, goods, produced, newline):
    """The block with these input amounts, output good and output amount. Other lines and their notes stay."""
    lines = block.split("\n")
    if len(lines) < 3:
        # A block on one or two lines, such as "name = { }", is opened up over several lines first
        match = re.match(r"^([ \t]*)([^\n]*?\{)(.*)\}([^\n]*)$", block, re.DOTALL)
        if not match:
            raise ValueError("its block could not be read.")
        indent = match.group(1)
        pairs = block_pairs(match.group(3))
        cr = "\r" if newline == "\r\n" else ""
        lines = [f"{indent}{match.group(2)}{cr}"] + [f"{indent}\t{pair}{cr}" for pair in pairs] + [f"{indent}}}{match.group(4)}"]
    cr = "\r" if lines[0].endswith("\r") else ""
    body, written = [], set()
    for line in lines[1:-1]:
        match = re.match(r"^([ \t]*)(\w+)(\s*=\s*)([0-9.]+)(.*)$", line)
        if match and match.group(2) in goods:
            if match.group(2) in inputs:
                body.append(f"{match.group(1)}{match.group(2)}{match.group(3)}{number_text(inputs[match.group(2)])}{match.group(5)}")
                written.add(match.group(2))
            continue
        if match and match.group(2) == "output":
            if produced:
                body.append(f"{match.group(1)}output{match.group(3)}{number_text(output)}{match.group(5)}")
                written.add("output")
            continue
        made = re.match(r"^([ \t]*)produced(\s*=\s*)(\w+)(.*)$", line)
        if made:
            if produced:
                body.append(f"{made.group(1)}produced{made.group(2)}{produced}{made.group(4)}")
                written.add("produced")
            continue
        body.append(line)
    indent = re.match(r"^[ \t]*", lines[0]).group(0) + "\t"
    if produced and "produced" not in written:
        body.append(f"{indent}produced = {produced}{cr}")
    if produced and "output" not in written:
        anchor = next(index for index, line in enumerate(body) if re.match(r"^[ \t]*produced\s*=", line))
        body.insert(anchor + 1, f"{indent}output = {number_text(output)}{cr}")
    new = [good for good in inputs if good not in written]
    if new:
        anchor = next((index for index, line in enumerate(body) if re.match(r"^[ \t]*produced\s*=", line)), len(body))
        body[anchor:anchor] = [f"{indent}{good} = {number_text(inputs[good])}{cr}" for good in new]
    return "\n".join([lines[0]] + body + [lines[-1]])
