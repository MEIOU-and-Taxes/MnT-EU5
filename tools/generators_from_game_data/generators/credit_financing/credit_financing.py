"""
CREDIT FINANCING GENERATOR

Writes the Financed copies of the production methods of the building types you name.
A Financed copy makes 21.25% (0.85x of 25%) of its source method's output from 25% of its inputs, and adds a
credit input sized from the unpenalized 25% scale to leave a 0.2% markup over cost at base prices. A higher building tier multiplies that credit input.

    python3 credit_financing.py                          buildings from credit_financing_settings.txt
    python3 credit_financing.py RGO_building_iron mason  these buildings only
    python3 credit_financing.py --all                    every building that has a financing slot now
    python3 credit_financing.py --from FOLDER            read building types and methods from FOLDER
    python3 credit_financing.py --compare FILE           report how the new copies differ from FILE

The script writes into the output folder and changes no mod file:
    MnT_credit_financing.txt        the header, mnt_no_credit_financing, and one section per building
    MnT_credit_financing_slots.txt  each building's financing slot, to paste first in the building
    MnT_credit_financing_l_english.yml  the names of the copies: today's lines, or "$source$ (Financed)"
Paste the sections over the matching sections of in_game/common/production_methods/MnT_credit_financing.txt.
"""

import math
import argparse
import os
import re
import sys
from decimal import ROUND_HALF_UP, Decimal
from pathlib import Path

SCRIPT_FOLDER = Path(__file__).resolve().parent
MOD_ROOT = SCRIPT_FOLDER.parents[3]

sys.path.insert(0, str(MOD_ROOT))
sys.path.insert(0, str(MOD_ROOT / "tools" / "shared"))
from tools.shared.fetch_logs import get_from_config  # noqa: E402
from pdx_tree import TOKEN, read  # noqa: E402

SETTINGS_FILE = SCRIPT_FOLDER / "credit_financing_settings.txt"
OUTPUT_FOLDER = SCRIPT_FOLDER / "output"
METHODS_OUTPUT = OUTPUT_FOLDER / "MnT_credit_financing.txt"
SLOTS_OUTPUT = OUTPUT_FOLDER / "MnT_credit_financing_slots.txt"
LOC_OUTPUT = OUTPUT_FOLDER / "MnT_credit_financing_l_english.yml"
LOC_FILE = MOD_ROOT / "main_menu" / "localization" / "english" / "MnT_credit_financing_l_english.yml"
LOC_FOLDERS = ("main_menu/localization/english", "in_game/localization/english", "loading_screen/localization/english")
LOC_KEY = re.compile(r"(?m)^[ \t]*([\w.\-]+):\d*[ \t]")
BUILDINGS_FOLDER = "in_game/common/building_types"
METHODS_FOLDER = "in_game/common/production_methods"
GOODS_FOLDER = "in_game/common/goods"
ADVANCES_FOLDER = "in_game/common/advances"

SCALE = 0.25
# Output efficiency penalty on Financed copies (0.85 -> 0.2125x output for 0.25x raw inputs),
# applied after sizing the credit input so narrow-margin recipes stay positive and staying factories
# do not consume extra Credit while marginal high-PE factories drop out at lower Credit prices.
OUTPUT_EFFICIENCY = 0.85
# The game logs "too small a profit" at load for a method that sells below its cost at base prices.
# The credit input leaves the copy this markup over its cost, so the copy breaks even at a credit
# price just above the base price (before OUTPUT_EFFICIENCY and tier scaling).
BASE_PRICE_MARKUP = 0.002
# Production efficiency rises late in the game, and it rises most in the higher building tiers.
# A copy in a higher tier takes more credit, so its break-even credit price stays close to tier 1.
# The building's employment size names its tier. Any other employment size is tier 1.
TIER_1_CREDIT_SCALE = 1.0
CREDIT_SCALE_OF_EMPLOYMENT = {
    "employment_size_RGO_tier_2": 1.2, "workshop_employment": 1.2, "plantation_employment": 1.2,
    "mnt_rural_industry_t2_employment": 1.2,
    "employment_size_RGO_tier_3": 1.4, "manufactory_employment": 1.4, "mnt_rural_industry_t3_employment": 1.4,
    # The industrial works hold methods that were deep works methods, so they keep the deep works scale
    "employment_size_RGO_tier_4": 1.4,
    "mills_employment": 1.6,
}
# The hand cannon guild has the employment size of a manufactory, but it is a guild
CREDIT_SCALE_OF_BUILDING = {"hand_cannon_guild": TIER_1_CREDIT_SCALE}
DECIMALS = 5
NO_FINANCING = "mnt_no_credit_financing"
PREFIX = "mnt_fin_"
CREDIT = "credit"
FINANCING_ADVANCE = "mnt_financing"
SLOT_KEYS = ("possible_production_methods", "unique_production_methods")
# Only RGO methods use this category. An RGO building copies every slot that makes its good.
# Any other building copies only its last slot, because its earlier slots are add-ons such as ammunition.
RGO_CATEGORY = "building_maintenance"
# INJECT adds these statements next to the ones the block has
APPENDED_KEYS = SLOT_KEYS + ("unlock_production_method",)
OPERATORS = ("=", "<", ">", "<=", ">=", "!=", "?=", "==")

FILE_HEADER = """\
# Credit financing production methods.
# Every Financing Slot pairs mnt_no_credit_financing (zero Credit dependency) with 25%-input / 21.25%-output
# (0.85x output efficiency) Financed copies of the building's base Production Slot recipes, sized before the
# output trim for a ~10.02d nominal Credit break-even at 100% efficiency (Credit base price = 10d).
# Tiered credit-input PE-counterbalance scaling (keeps live break-even ~11-14d as late-game production_efficiency rises to 135-180%):
#   Tier 1 (Age 1-2 RGOs/guilds): 1.00x | Tier 2 (workshops/works/plantations): 1.20x (+20%) | Tier 3 (manufactories/deep works/retort): 1.40x (+40%) | Tier 4 (mills/factories): 1.60x (+60%).
# TODO(icons): Create dedicated icons for Financed PMs (currently inheriting base PM icons; https://github.com/Genny4Real1/MnT-EU5/issues/2).

mnt_no_credit_financing = {
\ticon_type = goods
\ticon = credit
\tno_upkeep = yes
\tcategory = building_maintenance
}
"""


class Problem(Exception):
    pass


# ------------------------------------------------------------------ reading script

class Entry:
    """One statement of a script block. value is the word, or the inner text of a block.
    text is the statement as written."""

    def __init__(self, key, op, value, is_block, text):
        self.key, self.op, self.value, self.is_block, self.text = key, op, value, is_block, text


def entries(text):
    """The top-level statements of a script text. A bare word, such as a method name in a slot, has no op."""
    tokens = [(m.group(0), m.start(), m.end()) for m in TOKEN.finditer(text) if m.group(0)[0] != "#"]
    result, index = [], 0

    def block_end(start):
        depth = 0
        for position in range(start, len(tokens)):
            if tokens[position][0] == "{":
                depth += 1
            elif tokens[position][0] == "}":
                depth -= 1
                if depth == 0:
                    return position
        raise Problem("A block has no closing brace.")

    while index < len(tokens):
        word, start, end = tokens[index]
        if word == "{":
            index = block_end(index) + 1
            continue
        if word == "}":
            index += 1
            continue
        if index + 2 < len(tokens) and tokens[index + 1][0] in OPERATORS:
            op = tokens[index + 1][0]
            value_index = index + 2
            # A tagged block, such as color = rgb { ... }
            if (tokens[value_index][0] != "{" and value_index + 1 < len(tokens) and tokens[value_index + 1][0] == "{"
                    and re.fullmatch(r"[a-z]+", tokens[value_index][0])):
                value_index += 1
            if tokens[value_index][0] == "{":
                close = block_end(value_index)
                inner = text[tokens[value_index][2]:tokens[close][1]]
                result.append(Entry(word, op, inner, True, text[start:tokens[close][2]]))
                index = close + 1
            else:
                value = tokens[value_index]
                result.append(Entry(word, op, value[0].strip('"'), False, text[start:value[2]]))
                index = value_index + 1
        else:
            result.append(Entry(word, None, None, False, word))
            index += 1
    return result


def value_of(items, key):
    return next((item.value for item in items if item.key == key), None)


class Definition:
    """A top-level block as the game loads it: the full block, then the INJECT blocks in load order."""

    def __init__(self, body, path):
        self.body, self.path, self.injects = body, path, []

    def statements(self):
        """INJECT adds a slot or an unlock, and replaces any other statement it names."""
        result = entries(self.body)
        for inject in self.injects:
            for item in entries(inject):
                index = next((i for i, old in enumerate(result) if old.key == item.key), None)
                if index is None or item.key in APPENDED_KEYS:
                    result.append(item)
                else:
                    result[index] = item
        return result


def script_files(folder, roots):
    """{file name: path} in load order. A later root's file replaces an earlier root's file of the same name."""
    files = {}
    for root in roots:
        if root and os.path.isdir(root):
            for name in sorted(os.listdir(root)):
                if name.endswith(".txt"):
                    files.pop(name, None)
                    files[name] = os.path.join(root, name)
    return list(files.values())


def load_definitions(paths):
    """{name: Definition} for the top-level blocks of these files, in load order.
    REPLACE and a plain block with a used name replace the block. INJECT adds its statements after it."""
    definitions = {}
    for path in paths:
        for item in entries(read(path)):
            if not item.is_block:
                continue
            mode, _, name = item.key.rpartition(":")
            mode = mode.upper()
            if mode in ("INJECT", "TRY_INJECT", "INJECT_OR_CREATE") and name in definitions:
                definitions[name].injects.append(item.value)
            elif mode not in ("INJECT", "TRY_INJECT"):
                definitions[name] = Definition(item.value, path)
    return definitions


def scaled(amount):
    """SCALE times an amount, rounded half up, as the copies have it: 0.0503 becomes 0.01258."""
    exact = Decimal(repr(amount)) * Decimal(repr(SCALE))
    return float(exact.quantize(Decimal(1).scaleb(-DECIMALS), rounding=ROUND_HALF_UP))


def number(value):
    """A rounded amount as the copies write it: 0.25, 0.00125, 1."""
    text = f"{round(value, DECIMALS):.{DECIMALS}f}".rstrip("0").rstrip(".")
    return text if text not in ("", "-0") else "0"


# ------------------------------------------------------------------ the game data

class Game:
    """Building types and production methods from the chosen folder; goods and advances from the mod."""

    def __init__(self, game_folder, source_folder=None):
        def roots(folder):
            if source_folder is None:
                return [os.path.join(game_folder, folder), os.path.join(MOD_ROOT, folder)]
            # A folder with the mod's layout, or one flat folder that holds both building and method files
            nested = os.path.join(source_folder, folder)
            return [os.path.join(game_folder, folder), nested if os.path.isdir(nested) else source_folder]

        self.buildings = load_definitions(script_files(BUILDINGS_FOLDER, roots(BUILDINGS_FOLDER)))
        self.methods = load_definitions(script_files(METHODS_FOLDER, roots(METHODS_FOLDER)))
        mod_roots = [os.path.join(game_folder, GOODS_FOLDER), os.path.join(MOD_ROOT, GOODS_FOLDER)]
        self.prices = {}
        for name, definition in load_definitions(script_files(GOODS_FOLDER, mod_roots)).items():
            price = value_of(definition.statements(), "default_market_price")
            if price is not None:
                self.prices[name] = float(price)
        if CREDIT not in self.prices:
            raise Problem("The goods files define no price for credit.")
        advance_roots = [os.path.join(game_folder, ADVANCES_FOLDER), os.path.join(MOD_ROOT, ADVANCES_FOLDER)]
        self.unlocked_by = {}
        for name, definition in load_definitions(script_files(ADVANCES_FOLDER, advance_roots)).items():
            for item in definition.statements():
                if item.key == "unlock_production_method" and name not in self.unlocked_by.setdefault(item.value, []):
                    self.unlocked_by[item.value].append(name)

    def inline_methods(self):
        """{method name: statements} of every method defined inside a building's slot."""
        if not hasattr(self, "_inline"):
            self._inline = {}
            for definition in self.buildings.values():
                for item in definition.statements():
                    if item.key in SLOT_KEYS and item.is_block:
                        for method in entries(item.value):
                            if method.is_block:
                                self._inline.setdefault(method.key, entries(method.value))
        return self._inline

    def slots(self, building):
        """[[(method name, its statements or None when unknown)]] for each slot of a building, in order."""
        if building not in self.buildings:
            raise Problem(f"No building type is named {building}.")
        result = []
        for item in self.buildings[building].statements():
            if item.key in SLOT_KEYS and item.is_block:
                slot = []
                for method in entries(item.value):
                    if method.is_block:
                        slot.append((method.key, entries(method.value)))
                    else:
                        shared = self.methods.get(method.key)
                        if shared:
                            slot.append((method.key, shared.statements()))
                        else:
                            # A building can list another building's inline method by name.
                            slot.append((method.key, self.inline_methods().get(method.key)))
                result.append(slot)
        return result


# ------------------------------------------------------------------ choosing the source methods

def is_financing_slot(slot):
    return any(name == NO_FINANCING or name.startswith(PREFIX) for name, _ in slot)


def financed_sources(game, building):
    """(sources, current financing slot). sources are [(method name, statements)] in the order of the
    financing slot: the last production slot first, then the others from the top."""
    slots = game.slots(building)
    current = next(([name for name, _ in slot] for slot in slots if is_financing_slot(slot)), [])
    # The slave labor slot of an RGO is an extra, so it gets no copies
    production = [slot for slot in slots if not is_financing_slot(slot)
                  and not any(name == "mnt_no_slave_labor" for name, _ in slot)]
    for name, statements in (method for slot in production for method in slot):
        if statements is None:
            raise Problem(f"{building} uses {name}, but no file defines {name}.")
    if not production:
        return [], current
    # The last slot is the base production slot. Its good is the building's good.
    main_good = next((value_of(statements, "produced") for _, statements in production[-1]
                      if value_of(statements, "produced")), None)
    sources = []
    for slot in [production[-1]] + production[:-1]:
        goods = {value_of(statements, "produced") for _, statements in slot} - {None}
        is_rgo = all(value_of(statements, "category") == RGO_CATEGORY for _, statements in slot)
        # A slot for another good, such as provisions or recovered silver, gets no copies
        if slot is not production[-1] and not (is_rgo and goods == {main_good}):
            continue
        # A method that makes nothing, such as a no-deposit fallback, gets no copy
        sources += [(name, statements) for name, statements in slot if value_of(statements, "produced") == main_good]
    return sources, current


def copy_name(source, current):
    """The copy keeps the name it has in the building's financing slot today. Older copies dropped the mnt_ of
    their source, and RGO sources lost their MNT_ after the copies were made. A new copy is mnt_fin_ + source."""
    older = []
    if source.startswith("mnt_"):
        older.append(PREFIX + source[len("mnt_"):])
    if source.startswith("PM_RGO_"):
        older.append(PREFIX + "PM_MNT_RGO_" + source[len("PM_RGO_"):])
    for name in older:
        if name in current:
            return name
    return PREFIX + source


# ------------------------------------------------------------------ writing a copy

def indented(statement, depth):
    """A statement as written in the source, moved to this depth of tabs.
    The closing brace of a block on several lines shows the indent the statement had in the source."""
    lines = statement.text.split("\n")
    source_indent = re.match(r"[ \t]*", lines[-1]).group(0)
    out = ["\t" * depth + lines[0].strip()]
    for line in lines[1:]:
        out.append("\t" * depth + (line[len(source_indent):] if line.startswith(source_indent) else line.lstrip()))
    return "\n".join(out)


def credit_scale(game, building):
    """The multiple of the tier 1 credit input that a copy in this building takes."""
    if building in CREDIT_SCALE_OF_BUILDING:
        return CREDIT_SCALE_OF_BUILDING[building]
    employment = value_of(game.buildings[building].statements(), "employment_size")
    return CREDIT_SCALE_OF_EMPLOYMENT.get(employment, TIER_1_CREDIT_SCALE)


def make_copy(game, building, name, statements):
    """(text lines, numbers) of the copy of one source method, for the building that holds it."""
    goods = [(item.key, float(item.value)) for item in statements
             if item.key in game.prices and item.key != CREDIT and not item.is_block and item.op == "="]
    produced = value_of(statements, "produced")
    output = float(value_of(statements, "output") or 0)
    inputs = [(good, scaled(amount)) for good, amount in goods]
    scaled_output = scaled(output)
    # The game checks the amounts the file holds, so the credit comes from the unpenalized 0.25x amounts
    revenue = scaled_output * game.prices.get(produced, 0)
    input_cost = sum(game.prices[good] * amount for good, amount in inputs)
    credit_cost = revenue / (1 + BASE_PRICE_MARKUP) - input_cost
    # Rounding down keeps the markup at or above the minimum
    credit = math.floor(credit_cost / game.prices[CREDIT] * 10 ** DECIMALS + 1e-7) / 10 ** DECIMALS
    scale = Decimal(repr(credit)) * Decimal(repr(credit_scale(game, building)))
    credit = float(scale.quantize(Decimal(1).scaleb(-DECIMALS), rounding=ROUND_HALF_UP))
    financed_output = float((Decimal(repr(scaled_output)) * Decimal(repr(OUTPUT_EFFICIENCY))).quantize(
        Decimal(1).scaleb(-DECIMALS), rounding=ROUND_HALF_UP
    ))
    lines = [f"\ticon_type = {value_of(statements, 'icon_type') or 'goods'}",
             f"\ticon = {value_of(statements, 'icon') or produced}",
             "\tpotential = {",
             f"\t\thas_advance = {FINANCING_ADVANCE}"]
    lines += [f"\t\thas_advance = {advance}" for advance in game.unlocked_by.get(name, [])]
    for item in statements:
        if item.key == "potential" and item.is_block:
            lines += [indented(inner, 2) for inner in entries(item.value)]
    lines.append("\t}")
    for key in ("allow", "location_allow"):
        for item in statements:
            if item.key == key:
                lines.append(indented(item, 1))
    lines += [f"\t{good} = {number(amount)}" for good, amount in inputs if amount != 0]
    lines += [f"\t{CREDIT} = {number(credit)}",
              f"\tproduced = {produced}",
              f"\toutput = {number(financed_output)}",
              "\tdebug_max_profit = -1",
              f"\tcategory = {value_of(statements, 'category') or RGO_CATEGORY}"]
    values = {"inputs": {good: amount for good, amount in inputs if amount != 0},
              "credit": credit, "output": financed_output, "produced": produced}
    return lines, values


# ------------------------------------------------------------------ the run

def read_settings_buildings():
    """The building list of the settings file: buildings = [ "a", "b" ] under [general]."""
    if not SETTINGS_FILE.exists():
        raise Problem(f"The settings file is missing. It should be here:\n  {SETTINGS_FILE}")
    text = re.sub(r"(^|\s)#[^\n]*", r"\1", SETTINGS_FILE.read_text(encoding="utf-8-sig"))
    match = re.search(r"(?m)^\s*buildings\s*=\s*(\[.*?\]|none)", text, re.S | re.I)
    if not match or match.group(1).lower() == "none":
        return []
    return [name.strip().strip("\"'") for name in match.group(1)[1:-1].replace("\n", ",").split(",")
            if name.strip().strip("\"'")]


def financed_buildings(game):
    """Every building that has a financing slot now, in load order."""
    return [name for name in game.buildings if any(is_financing_slot(slot) for slot in game.slots(name))]


def generate(game, buildings):
    """Returns (method sections, slot sections, copies {name: (building, lines, values)}, notes)."""
    sections, slot_sections, copies, notes = [], [], {}, []
    for building in buildings:
        sources, current = financed_sources(game, building)
        names, new_blocks = [], []
        for source, statements in sources:
            name = copy_name(source, current)
            names.append(name)
            if name in copies:
                continue  # Another building wrote this copy first
            lines, values = make_copy(game, building, source, statements)
            values["source"] = source
            copies[name] = (building, lines, values)
            new_blocks.append(f"{name} = {{\n" + "\n".join(lines) + "\n}")
            if values["credit"] <= 0:
                notes.append(f"{building}: {source} makes no profit at base prices, so {name} has no credit input")
        if new_blocks:
            sections.append(f"# {building}\n" + "\n".join(new_blocks) + "\n")
        slot_sections.append(f"# {building}\n\tpossible_production_methods = {{\n\t\t{NO_FINANCING}\n"
                             + "".join(f"\t\t{name}\n" for name in names) + "\t}\n")
        old_names = [name for name in current if name != NO_FINANCING]
        dropped = [name for name in old_names if name not in names]
        added = [name for name in names if name not in old_names]
        line = f"{building}: {len(names)} copies"
        if not sources:
            line += ", no production slot to copy"
        if added and current:
            line += f", new in the slot: {' '.join(added)}"
        if dropped:
            line += f", no source for: {' '.join(dropped)}"
        if not added and not dropped and names != old_names:
            line += ", slot order changed"
        notes.append(line)
    return sections, slot_sections, copies, notes


def write_outputs(sections, slot_sections):
    OUTPUT_FOLDER.mkdir(parents=True, exist_ok=True)
    METHODS_OUTPUT.write_text(FILE_HEADER + "".join("\n" + section for section in sections),
                              encoding="utf-8-sig", newline="\n")
    SLOTS_OUTPUT.write_text("\n".join(slot_sections), encoding="utf-8", newline="\n")


def loc_keys(game_folder):
    """Every English loc key in the game and the mod."""
    keys = set()
    for root in (game_folder, str(MOD_ROOT)):
        for folder in LOC_FOLDERS:
            for path in Path(root, folder).rglob("*.yml"):
                keys.update(LOC_KEY.findall(path.read_text(encoding="utf-8-sig", errors="replace")))
    return keys


def write_loc(copies, game_folder):
    """Writes the loc of every copy, in the order of the methods file. A copy that has a line in the mod's
    financing loc file keeps that line and its _desc line as written. Returns (kept, written, sources with no loc)."""
    lines_of = {}
    for line in LOC_FILE.read_text(encoding="utf-8-sig").splitlines():
        match = LOC_KEY.match(line)
        if match:
            lines_of.setdefault(match.group(1), line)
    keys = loc_keys(game_folder)
    out, kept, written, unnamed = ["l_english:"], 0, 0, []
    for name, (_, _, values) in copies.items():
        if name in lines_of:
            out += [lines_of[key] for key in (name, name + "_desc") if key in lines_of]
            kept += 1
        else:
            out.append(f' {name}: "${values['source']}$ (Financed)"')
            written += 1
        if values["source"] not in keys:
            unnamed.append(values["source"])
    LOC_OUTPUT.write_text("\n".join(out) + "\n", encoding="utf-8-sig", newline="\n")
    return kept, written, unnamed


# ------------------------------------------------------------------ compare

def existing_copies(text):
    """{copy name: its values} for the copies in the text of a financing file."""
    result = {}
    for item in entries(text):
        if not item.is_block or not item.key.startswith(PREFIX):
            continue
        statements = entries(item.value)
        potential = next((entries(entry.value) for entry in statements if entry.key == "potential"), [])
        result[item.key] = {
            "inputs": {entry.key: float(entry.value) for entry in statements
                       if not entry.is_block and entry.op == "=" and re.fullmatch(r"-?[0-9.]+", entry.value or "")
                       and entry.key not in ("output", "debug_max_profit", CREDIT)},
            "credit": float(value_of(statements, CREDIT) or 0),
            "output": float(value_of(statements, "output") or 0),
            "produced": value_of(statements, "produced"),
            "text": item.text,
            "potential": [entry.value for entry in potential if entry.key == "has_advance"],
            "gates": {entry.key: re.sub(r"\s+", " ", entry.value).strip() for entry in statements
                      if entry.key in ("allow", "location_allow")},
            "rest": {entry.key: entry.value for entry in statements if entry.key in ("icon_type", "icon", "category")},
        }
    return result


def compare(copies, path):
    old = existing_copies(read(path))
    same, problems = 0, []
    for name, (building, lines, values) in copies.items():
        if name not in old:
            problems.append(f"{building}: {name} is new, from {values['source']}")
            continue
        before = old[name]
        new_text = f"{name} = {{\n" + "\n".join(lines) + "\n}"
        if before["text"] == new_text:
            same += 1
            continue
        differences = []
        new = existing_copies(new_text)[name]
        for key in ("produced", "output", "credit"):
            if before[key] != new[key]:
                differences.append(f"{key} {number(before[key]) if key != 'produced' else before[key]} -> "
                                   f"{number(new[key]) if key != 'produced' else new[key]}")
        for good in sorted(set(before["inputs"]) | set(new["inputs"])):
            if before["inputs"].get(good) != new["inputs"].get(good):
                differences.append(f"{good} {number(before['inputs'].get(good, 0))} -> {number(new['inputs'].get(good, 0))}")
        for key in ("potential", "gates", "rest"):
            if before[key] != new[key]:
                differences.append(f"{key} {before[key]} -> {new[key]}")
        problems.append(f"{building}: {name}: " + ("; ".join(differences) if differences else "layout only"))
    for name in old:
        if name not in copies:
            problems.append(f"{name} is in {Path(path).name}, but no listed building has its source")
    return same, problems


# ------------------------------------------------------------------ main

def main():
    parser = argparse.ArgumentParser(description="Writes the credit financing copies of buildings' production methods.")
    parser.add_argument("buildings", nargs="*", help="building types; the settings file list when none are given")
    parser.add_argument("--all", action="store_true", help="every building that has a financing slot now")
    parser.add_argument("--from", dest="source_folder", type=Path, metavar="FOLDER",
                        help="read building types and production methods from FOLDER, a mod root or one flat folder")
    parser.add_argument("--compare", type=Path, metavar="FILE", help="report how the copies differ from this financing file")
    arguments = parser.parse_args()

    game_folder = get_from_config("Paths", "game_directory")
    game = Game(game_folder,
                str(arguments.source_folder.resolve()) if arguments.source_folder else None)
    if arguments.all:
        buildings = financed_buildings(game)
    else:
        buildings = arguments.buildings or read_settings_buildings()
    if not buildings:
        raise Problem("Name at least one building type, on the command line or in the settings file.")
    sections, slot_sections, copies, notes = generate(game, buildings)
    write_outputs(sections, slot_sections)
    for note in notes:
        print(note)
    kept, written, unnamed = write_loc(copies, game_folder)
    print(f"\n{len(copies)} copies for {len(buildings)} buildings written to {OUTPUT_FOLDER}")
    print(f"Loc: {kept} lines kept from {LOC_FILE.name}, {written} new lines")
    if unnamed:
        print("Source methods with no loc key: " + " ".join(unnamed))
    if arguments.compare:
        same, problems = compare(copies, arguments.compare)
        print(f"\nCompared with {arguments.compare}: {same} copies the same")
        for problem in problems:
            print("  " + problem)


if __name__ == "__main__":
    try:
        main()
    except Problem as problem:
        print(f"Error: {problem}")
        sys.exit(1)
