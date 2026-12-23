"""
The changes a person makes in the generators window that are more than one setting: new, renamed and removed
production methods, pop demands, game values, recipe units, and maintenance demands.

The window's pages and generators.py both inherit these classes, so a change means the same in both. The class
that inherits one gives it the files, the tool, and the calls that show a page or a problem.
"""

import itertools
import os
import re

from provisions_files import MILK, prefixed, read_game_values, rewrite_amounts, write_game_values
from settings_files import (MOD_ROOT, POP_ORDER, POP_PAGE, PROVISIONS, load_module, map_text, milk_source, mod_script_files,
                            number_text, parse_map)


class SettingsEdits:
    """Edits of one settings file's sections. self.file is the SettingsFile."""

    def inherited_value(self, chain, key):
        """The value of the nearest section in chain that sets key, as the file has it. None when no section does."""
        for section_name in chain:
            section = next((section for section in self.file.sections if section["name"].lower() == section_name.lower()), None)
            setting = next((setting for setting in section["settings"] if setting["key"] == key), None) if section else None
            if setting:
                return self.file.value(setting)
        return "None"

    def nullable_settings(self, name):
        """The settings this section takes from the sections above it that it can turn off with None."""
        keep = getattr(self.tool, "keep_on_nullify", None)
        if keep is None:
            return []
        own = {setting["key"] for setting in self.file.section(name)["settings"]}
        allowed = self.tool.allowed(self.file, name)
        inherited = []
        for section_name in self.tool.default_chain(self.file, name):
            section = self.file.section(next((other for other in self.file.names() if other.lower() == section_name.lower()), ""))
            for setting in section["settings"] if section else []:
                key = setting["key"]
                if (key in allowed and key not in keep and key not in own and key not in inherited
                        and self.file.value(setting).lower() != "none"):
                    inherited.append(key)
        return inherited

    def nullify(self, name):
        """Turns off every setting the section could take from the sections above it."""
        for key in self.nullable_settings(name):
            self.file.add_setting(self.file.section(name), key, "None")
        self.file.dirty = True


class ProvisionsEdits:
    """Edits of the provisions production methods, the pop demands and the game values."""

    def add_method(self, building, number=None, key=None):
        """A blank production method in one slot. It is written to the building file on Apply."""
        game, model = self.tool.model.game, self.tool.model
        slots = game["slots"].get(building, [])
        if number is None:
            number = next((index for index, slot in enumerate(slots, 1)
                           if any(name in game["methods"] for name in slot["methods"])), None)
            if number is None:
                return
        slot = slots[number - 1]
        provisions = slot.get("new") or any(name in game["methods"] for name in slot["methods"])
        siblings = [name for name in slot["methods"] if name in game["methods"]] if provisions else \
            [name for name in slot["methods"] if game["others"].get(name, {}).get("produced")]
        names = siblings or [name for each in slots for name in each["methods"]]
        prefix = os.path.commonprefix(names) if len(names) > 1 else names[0] if names else building + "_"
        prefix = prefix[:prefix.rfind("_") + 1]
        # A blank production method with a free key. Its name and key are typed on its card.
        taken = set(game["methods"]) | set(game["others"]) | set(self.renamed.values())
        key = key or next(key for key in (prefix + "new" + (f"_{count}" if count > 1 else "") for count in itertools.count(1))
                          if key not in taken)
        name = ""
        self.commit()
        copied = game["fields"].get(siblings[-1], {}) if siblings else {}
        if provisions:
            fields = {"produced": "provisions", "output": "0", "category": copied.get("category", "building_maintenance")}
            game["methods"][key] = {"block": [], "owners": [building], "inputs": {}, "output": 0.0, "max_profit": None}
            game["slot_of"][key] = (building, number)
            model.added.add(key)
            if not self.file.section(key):
                self.file.add_section(key, [("food_out", "0")])
            self.file.dirty = True
        else:
            produced = game["others"][siblings[-1]]["produced"] if siblings else None
            fields = {key_: value for key_, value in (("icon_type", copied.get("icon_type")), ("icon", copied.get("icon")),
                                                      ("produced", produced), ("output", "0" if produced else None),
                                                      ("category", copied.get("category"))) if value}
            game["others"][key] = {"inputs": {}, "produced": produced, "output": 0.0, "shared": False, "users": 1}
        game["places"][key] = []
        slot["methods"].append(key)
        self.added[key] = {"building": building, "slot": slot, "fields": fields}
        if name:
            self.tool.loc.set(key, name)
        self.run_check()
        self.open_page(building, key)
        self.update_status()

    def game_values(self):
        """The game values with the edits made here."""
        values = getattr(self.tool.model, "values", None)
        if not values:
            return None
        order = {pop: index for index, pop in enumerate(POP_ORDER)}
        pops = dict(sorted(values["pops"].items(), key=lambda item: order.get(item[0], len(order))))
        added = [key[1] for key in self.value_edits if isinstance(key, tuple) and key[0] == "add_good"]
        removed = [key[1] for key in self.value_edits if isinstance(key, tuple) and key[0] == "remove_good"]
        demands = dict(values.get("luxury", {}), **{good: {"add": None, "multiply": {}} for good in added})
        luxury = {good: {"add": demand["add"], "multiply": {pop: demand["multiply"].get(pop, "0") for pop in pops}}
                  for good, demand in demands.items() if good not in removed}
        food_per_unit = dict(self.tool.model.food_per_unit)
        # The Pop Demands settings hold each class's numbers as typed, and they win over the game files
        for pop, row in self.demand_settings().items():
            if pop not in pops:
                continue
            luxury_food = row.get("total", 0) * row.get("luxury", 0) / 100
            pops[pop] = number_text(round(row.get("total", 0) - luxury_food, 5))
            for good, demand in luxury.items():
                if food_per_unit.get(good, 0) > 0:
                    demand["multiply"][pop] = number_text(round(luxury_food * row.get(good, 0) / 100, 5))
        return dict(values, **{key: self.value_edits.get(key, values[key]) for key in ("price", "food", "subsistence")}, pops=pops,
                    luxury=luxury, removed_luxury=removed, food_per_unit=food_per_unit)

    def demand_settings(self):
        """{pop type: {"total", "luxury", good: share}} from the Pop Demands section of the settings."""
        section = self.file.section(POP_PAGE)
        rows = {}
        for setting in section["settings"] if section else []:
            try:
                rows[setting["key"]] = {key: float(value) for key, value in parse_map(self.file.value(setting)) or []}
            except ValueError:
                pass
        return rows

    def demand_row(self, pop, values, goods):
        """A class's total, luxury share and goods shares: from the settings, else worked out from the game files."""
        row = self.demand_settings().get(pop)
        if row is not None:
            return dict(row)
        foods = {good: float(values["luxury"][good]["multiply"].get(pop, 0)) for good in goods}
        luxury = sum(foods.values())
        total = float(values["pops"][pop]) + luxury
        row = {"total": total, "luxury": luxury / total * 100 if total else 0}
        row.update({good: food / luxury * 100 if luxury else 0 for good, food in foods.items()})
        return row

    def set_demand_row(self, pop, row):
        """Writes a class's numbers to the settings as typed. Apply works out the game values from them."""
        text = map_text([(key, number_text(round(value, 5))) for key, value in row.items() if value or key in ("total", "luxury")])
        section = self.file.section(POP_PAGE)
        setting = next((setting for setting in section["settings"] if setting["key"] == pop), None) if section else None
        if setting and self.file.value(setting) == text:
            return
        self.write_edits(self.file, [(POP_PAGE, pop, text)])
        self.file.dirty = True
        self.update_status()

    def change_luxury(self, good, add):
        """Adds a luxury good column, or removes one. Apply writes the demand lines."""
        if add:
            if ("remove_good", good) in self.value_edits:
                self.value_edits.pop(("remove_good", good))
            else:
                self.value_edits[("add_good", good)] = True
        else:
            # Each class keeps its total and luxury share: the good's share goes to the other luxury goods by their
            # shares, or to provisions when the class buys no other luxury good
            values = self.game_values()
            goods = [other for other in values["luxury"] if values["food_per_unit"].get(other, 0) > 0]
            for pop in values["pops"]:
                row = self.demand_row(pop, values, goods)
                share = row.pop(good, 0)
                if not share and pop not in self.demand_settings():
                    continue
                kept = sum(row.get(other, 0) for other in goods if other != good)
                for other in goods:
                    if other != good and kept:
                        row[other] = row.get(other, 0) * (kept + share) / kept
                if share and not kept:
                    row["luxury"] = 0
                self.set_demand_row(pop, row)
            if ("add_good", good) in self.value_edits:
                self.value_edits.pop(("add_good", good))
            else:
                self.value_edits[("remove_good", good)] = True
        self.render_page()
        self.update_status()

    def convert_to_provisions(self, name):
        """An other production method that now makes provisions gets settings, so the generator sets its food."""
        game, model = self.tool.model.game, self.tool.model
        building, number = next((building, number) for building, slots in game["slots"].items()
                                for number, slot in enumerate(slots, 1) if name in slot["methods"])
        self.commit()
        for card in self.other_cards:
            if card.name == name:
                card.changed = False  # Its old output must not be kept over the change below
        game["others"].pop(name)
        game["methods"][name] = {"block": [], "owners": [building], "inputs": {}, "output": 0.0, "max_profit": None}
        game["slot_of"][name] = (building, number)
        # Apply first writes produced = provisions into the block, then the generator writes the inputs and output
        self.block_edits[name] = {"inputs": {}, "output": 0.0, "produced": "provisions"}
        if name in self.added:
            self.added[name]["fields"] = {key: value for key, value in self.added[name]["fields"].items()
                                          if key in ("icon_type", "icon", "category")}
            model.added.add(name)
        else:
            model.converted.add(name)
        # A section kept from before is used as it is, so the settings do not hold the method twice
        if not self.file.section(name):
            self.file.add_section(name, [("food_out", "0")])
        self.file.dirty = True
        self.run_check()
        self.open_page(building, name)
        self.update_status()

    def add_slot(self, building):
        self.tool.model.game["slots"][building].append({"shared": False, "methods": [], "new": True})
        self.open_page(building, self.focus)
        self.update_status()

    def remove_method(self, name):
        """Marks the production method for removal on Apply. A production method added since the last Apply goes now."""
        game, model = self.tool.model.game, self.tool.model
        self.commit()
        # A removed production method is not renamed
        self.renamed.pop(name, None)
        self.tool.loc.renames.pop(name, None)
        if name in self.added:
            spec = self.added.pop(name)
            spec["slot"]["methods"].remove(name)
            for table in ("methods", "others", "places", "slot_of"):
                game[table].pop(name, None)
            model.added.discard(name)
            section = self.file.section(name)
            if section:
                self.file.remove_section(section)
            self.tool.loc.pending.pop(name, None)
        else:
            path = game["places"][name][0][0]
            used = sorted({str(other.relative_to(MOD_ROOT)) for other in mod_script_files() if other != path and re.search(
                r"\b" + re.escape(name) + r"\b", other.read_text(encoding="utf-8-sig", errors="replace"))})
            if used and not self.confirm(
                    "Still used elsewhere",
                    f"{self.tool.loc.name(name) or name} is also used in:\n\n" + "\n".join(used) +
                    "\n\nIf you remove it, those files will point to a production method that no longer exists."
                    "\n\nRemove it anyway?"):
                return
            self.removed.add(name)
        if self.focus == name:
            self.focus = None
        self.run_check()
        self.open_page(self.page, self.focus)
        self.update_status()

    def removable(self, name):
        places = self.tool.model.game["places"].get(name) if self.tool.model.game else None
        return name in self.added or (places is not None and len(places) == 1)

    def rename_method(self, name, new):
        """Apply renames the key everywhere the mod uses it. Returns the problem with the new key, or ""."""
        game, loc = self.tool.model.game, self.tool.loc
        taken = (set(game["methods"]) | set(game["others"]) | set(self.renamed.values())) - {self.renamed.get(name), name}
        self.renamed.pop(name, None)
        loc.renames.pop(name, None)
        if new and new != name and re.fullmatch(r"[A-Za-z_]\w*", new) and new not in taken:
            self.renamed[name] = loc.renames[name] = new
        self.update_status()
        if not new or new == name:
            return ""
        return "letters, digits and _ only" if not re.fullmatch(r"[A-Za-z_]\w*", new) else "already used" if new in taken else ""

    @staticmethod
    def rename_section(settings_file, old, new):
        section = settings_file.section(old)
        # A left-over section with the new key holds no method, so the renamed one replaces it
        stale = settings_file.section(new)
        if section and stale:
            settings_file.remove_section(stale)
            settings_file.parse()
            section = settings_file.section(old)
        if section:
            settings_file.lines[section["header"]] = f"[{new}]"
            settings_file.parse()

    def new_slots(self):
        game = self.tool.model.game
        return [(building, slot) for building, slots in (game["slots"].items() if game else []) for slot in slots if slot.get("new")]

    def write_building_files(self):
        """Writes the added and removed production methods, new slots, the other production methods' amounts
        and the game values. Works out every file first, so a problem stops it before anything is written."""
        writer = load_module(PROVISIONS, "provisions_methods_write")
        self.backup_folder = None
        worked = self.building_texts(writer)
        if worked is None:
            return False
        texts = worked[0]
        if not texts:
            return True
        names = list(self.added) + sorted(self.removed) + [name for name in self.block_edits if name not in self.removed] \
            + list(self.renamed.values())
        self.backup_folder = writer.write_with_backup({path: ("\ufeff" + text).encode("utf-8") for path, text in texts.items()},
                                                      "apply", names)
        return True

    def building_texts(self, writer, title="Not applied"):
        """({path: new text}, {added method: path}) for the window's own changes. None after a problem."""
        game = self.tool.model.game
        texts, where = {}, {}

        def text_of(path):
            if path not in texts:
                texts[path] = path.read_bytes().decode("utf-8-sig")
            return texts[path]

        def path_of(name):
            places = game["places"].get(name)
            return where.get(name) or (places[0][0] if places and len(places) == 1 else None)

        def blank(key, fields, indent, newline):
            return newline.join([f"{indent}{key} = {{"] + [f"{indent}\t{field} = {value}" for field, value in fields.items()]
                                + [f"{indent}}}"])

        def fail(text):
            self.show_problem(title, text + " Nothing was written.")
            return None

        for key, spec in self.added.items():
            slot = spec["slot"]
            if slot.get("new"):
                continue
            anchor = next((name for name in reversed(slot["methods"][:slot["methods"].index(key)]) if path_of(name)), None)
            if anchor is None:
                return fail(f"{key}: the mod does not define the other production methods in its slot.")
            path = path_of(anchor)
            text = text_of(path)
            spans = writer.block_span(text, anchor)
            if len(spans) != 1:
                return fail(f"{anchor} is not defined once in {path.name}.")
            start, end = spans[0]
            newline = "\r\n" if "\r\n" in text else "\n"
            indent = re.match(r"[ \t]*", text[start:]).group(0)
            texts[path] = text[:end] + newline * 2 + blank(key, spec["fields"], indent, newline) + text[end:]
            where[key] = path
        for building, slot in self.new_slots():
            if not slot["methods"]:
                continue
            path = next((path_of(name) for each in game["slots"][building] for name in each["methods"] if path_of(name)), None)
            text = text_of(path) if path else ""
            spans = next((spans for spans in (writer.block_span(text, name) for name in prefixed(building))
                          if len(spans) == 1), None)
            if not spans:
                return fail(f"{building} is not defined once in the mod.")
            start, end = spans[0]
            newline = "\r\n" if "\r\n" in text else "\n"
            indent = re.match(r"[ \t]*", text[start:]).group(0)
            closing = text.rfind("\n", 0, end - 1) + 1
            body = (newline * 2).join(blank(key, self.added[key]["fields"], indent + "\t\t", newline) for key in slot["methods"])
            texts[path] = (text[:closing] + newline + f"{indent}\tunique_production_methods = {{{newline}{body}{newline}"
                           f"{indent}\t}}{newline}" + text[closing:])
            for key in slot["methods"]:
                where[key] = path
        for name in self.removed:
            path = path_of(name)
            text = text_of(path)
            spans = writer.block_span(text, name)
            if len(spans) != 1:
                return fail(f"{name} is not defined once in {path.name}.")
            start, end = spans[0]
            before, after = text[:start], text[end:]
            # The rest of the block's last line goes, and one blank line, so the blocks around it keep their spacing
            after = re.sub(r"^[ \t]*\r?\n", "", after, count=1)
            if re.match(r"[ \t]*\r?\n", after) and (re.search(r"\n[ \t]*\r?\n$", before) or before.rstrip().endswith("{")):
                after = re.sub(r"^[ \t]*\r?\n", "", after, count=1)
            texts[path] = before + after
        for name, values in self.block_edits.items():
            if name in self.removed:
                continue
            path = path_of(name)
            text = text_of(path)
            spans = writer.block_span(text, name)
            if len(spans) != 1:
                return fail(f"{name} is not defined once in {path.name}.")
            start, end = spans[0]
            try:
                block = rewrite_amounts(text[start:end], values["inputs"], values["output"], game["goods"], values["produced"],
                                        "\r\n" if "\r\n" in text else "\n")
            except ValueError as problem:
                return fail(f"{name}: {problem}")
            texts[path] = text[:start] + block + text[end:]
        for old, new in self.renamed.items():
            if old in self.removed:
                continue
            for path in mod_script_files():
                text = texts.get(path) or path.read_bytes().decode("utf-8-sig", errors="replace")
                if re.search(r"\b" + re.escape(old) + r"\b", text):
                    texts[path] = re.sub(r"\b" + re.escape(old) + r"\b", new, text)
        try:
            current = lambda path: texts.get(path) or path.read_bytes().decode("utf-8-sig")
            for path, text in write_game_values(writer.MOD_FOLDER, self.game_values(), current).items():
                if text != current(path):
                    texts[path] = text
        except ValueError as problem:
            return fail(f"Game values: {problem}")
        return texts, where

    def remove_names(self, names):
        """Takes each name and its _desc line out of the mod's localization."""
        loc, lines_of = self.tool.loc, {}
        for name in names:
            for key in (name, name + "_desc"):
                if key in loc.where:
                    path, index = loc.where[key]
                    lines_of.setdefault(path, []).append(index)
        contents = {}
        for path, indexes in lines_of.items():
            lines = path.read_bytes().decode("utf-8-sig").split("\n")
            for index in sorted(set(indexes), reverse=True):
                del lines[index]
            contents[path] = "\n".join(lines).encode("utf-8-sig")
        if contents:
            self.write_files(contents)

    def write_edits(self, target, edits):
        """Changes first, last line first so line numbers hold, then new settings and new sections."""
        existing, new = [], []
        for section_name, key, value in edits:
            section = target.section(section_name)
            setting = next((setting for setting in section["settings"] if setting["key"] == key), None) if section else None
            (existing if setting else new).append((setting or section_name, key, value))
        for setting, _, value in sorted(existing, key=lambda edit: -edit[0]["start"]):
            target.set_value(setting, value)
        target.parse()
        for section_name, key, value in new:
            if value.strip().lower() == "none":
                continue
            section = target.section(section_name)
            if section:
                target.add_setting(section, key, value)
            else:
                target.add_section(section_name, [(key, value)])

    def write_changes(self):
        """Writes the building files and the names, and puts removed and renamed methods into the settings lines.
        The settings file itself is not saved here. False after a problem."""
        if not self.write_building_files():
            return False
        loc = self.tool.loc
        for name in self.removed:
            section = self.file.section(name)
            if section:
                self.file.remove_section(section)
                self.file.dirty = True
            loc.pending.pop(name, None)
            loc.renames.pop(name, None)
        for old, new in self.renamed.items():
            if old not in self.removed:
                self.rename_section(self.file, old, new)
        self.reload_names = bool(loc.pending or self.removed or self.renamed)
        loc.save(self.write_files)
        self.remove_names(self.removed)
        for _, slot in self.new_slots():
            slot.pop("new")
        self.added, self.removed, self.block_edits, self.renamed = {}, set(), {}, {}
        self.tool.model.added, self.tool.model.converted = set(), set()
        self.tool.model.values = read_game_values(self.tool.model.module.MOD_FOLDER)
        self.value_edits = {}
        return True

    def write_files(self, contents):
        """Writes {path: bytes}."""
        for path, content in contents.items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(content)


class RecipeEdits:
    """One provisions method's recipe. The amounts are objects with get() and set(), such as a tkinter variable."""

    def read_values(self, values, number):
        """Fills the card from the method's settings. number(value=text) makes one number that the card can change."""
        self.food_out = number(value="" if values.get("food_out", "None").lower() == "none" else values["food_out"])
        # Each food input: good, number, and whether the number is a flat amount or a percent
        self.recipe = [[good, number(value=share), False] for good, share in parse_map(values.get("recipe", "None")) or []]
        self.recipe += [[good, number(value=amount), True]
                        for good, amount in parse_map(values.get("recipe_fixed", "None")) or []]
        # Each other input: good, amount, and whether the amount is a percent of the provisions made
        self.other = [[good, number(value=amount), False] for good, amount in parse_map(values.get("other", "None")) or []]
        self.other += [[good, number(value=share), True]
                       for good, share in parse_map(values.get("other_percent", "None")) or []]
        self.small = {key: number(value="" if values.get(key, "None").lower() == "none" else values[key])
                      for key in ("efficiency", "min_profit", "max_profit", "round_food_inputs", "round_percent_inputs")}
        self.fixed = "" if values.get("fixed", "None").lower() == "none" else values["fixed"].lower()

    def inherited(self):
        """The building's or the general value each small setting falls back to, as placeholder text."""
        found = {}
        for section_name in self.tool.default_chain(self.doc.file, self.name):
            section = self.doc.file.section(section_name)
            for setting in section["settings"] if section else []:
                if setting["key"] not in found:
                    found[setting["key"]] = (self.doc.file.value(setting), section_name)
        return found

    def share_total(self):
        total = 0.0
        for _, share, fixed in self.recipe:
            if fixed:
                continue
            try:
                total += float(share.get().rstrip("%"))
            except ValueError:
                pass
        return round(total, 3)

    def fixed_side(self):
        """This method's fixed side, else the general one, else output."""
        return self.fixed or (self.inherited().get("fixed", ("output", None))[0] or "output").lower()

    def set_fixed(self, side):
        """Switches the fixed side and keeps today's numbers: the inputs become fixed amounts, or the food
        out and the food shares come back from the amounts."""
        result = self.model.results.get(self.name)
        amounts = dict(result["inputs"]) if result else {}
        if side == "inputs":
            amounts.update(self.plain_milk_to_type())
            for row in self.recipe:
                if row[0] in amounts:
                    row[1].set(number_text(round(amounts[row[0]], 5)))
        else:
            self.reshare()
            if result:
                self.food_out.set(number_text(round(result["food_out"], 5)))
        self.fixed = side
        self.touch("fixed")
        self.touch("recipe")
        self.build_equation()
        self.update()

    def plain_milk_to_type(self):
        """Plain milk has no amount to fix. It becomes the milk type of the building's herd, with the same food.
        Returns {milk type: amount}, or nothing when there is no plain milk or no milk type for the herd."""
        plain = next((row for row in self.recipe if row[0] == MILK), None)
        raw = self.model.raw.get(self.name, {})
        owners = " ".join(raw.get("owners", []))
        milk_type = next((good for good in self.model.food_per_unit if milk_source(good) and milk_source(good) in owners), None)
        if plain is None or milk_type is None or not raw.get("setting"):
            return {}
        try:
            share = float(plain[1].get())
        except ValueError:
            share = 0.0
        setting = raw["setting"]
        milk_food = share / 100 * raw["food_out"] / setting["efficiency"]
        plain[0] = milk_type
        return {milk_type: milk_food / self.model.food_per_unit[milk_type]}

    def reshare(self):
        """Sets the shares from today's amounts: each share good's part of the food the fixed goods leave."""
        amounts = self.model.results[self.name]["inputs"] if self.name in self.model.results else {}
        food = {row[0]: amounts.get(row[0], 0) * self.model.food_per_unit.get(row[0], 0) for row in self.recipe if not row[2]}
        total = sum(food.values())
        for row in self.recipe:
            if not row[2]:
                row[1].set(number_text(round(100 * food[row[0]] / total, 2)) if total else "0")

    def swap_recipe_unit(self, row):
        """A share becomes a fixed amount, or back. Today's amounts stay; the other shares change to fit."""
        amounts = self.model.results[self.name]["inputs"] if self.name in self.model.results else {}
        row[2] = not row[2]
        if row[2]:
            row[1].set(number_text(round(amounts.get(row[0], 0), 5)))
        self.reshare()
        self.touch("recipe")
        self.build_equation()
        self.update()

    def swap_unit(self, row):
        """A fixed amount becomes a percent of the provisions made, or back, with the same amount."""
        result = self.model.results.get(self.name)
        output = result["output"] if result else 0
        try:
            value = float(row[1].get())
        except ValueError:
            value = 0.0
        if row[2]:
            row[1].set(number_text(round(value / 100 * output, 5)))
        else:
            row[1].set(number_text(round(value / output * 100, 3)) if output else "0")
        row[2] = not row[2]
        self.touch("other")
        self.build_equation()
        self.update()

    def edits(self):
        """(section, setting, value) for each setting changed on this card."""
        if self.section is None:
            return []
        out = []
        for key in self.changed:
            if key == "food_out":
                value = self.food_out.get().strip() or "None"
            elif key == "recipe":
                out.append((self.name, "recipe_fixed",
                            map_text([(good, amount.get().strip() or "0") for good, amount, fixed in self.recipe if fixed])))
                value = map_text([(good, share.get().strip() or "0") for good, share, fixed in self.recipe if not fixed])
            elif key == "fixed":
                value = self.fixed or "None"
            elif key == "other":
                out.append((self.name, "other_percent",
                            map_text([(good, amount.get().strip() or "0") for good, amount, is_percent in self.other if is_percent])))
                value = map_text([(good, amount.get().strip() or "0") for good, amount, is_percent in self.other if not is_percent])
            else:
                value = self.small[key].get().strip() or "None"
            out.append((self.name, key, value))
        return out


class UnitEdits:
    """Edits of the unit types and their maintenance demands."""

    def put_good(self, demand, good, amount, plan):
        """Writes a new amount of one good to a demand. plan is the plan from before the change."""
        module = self.tool.module
        if good == module.PROVISIONS:
            food = amount * self.tool.game["food_per_provisions"] / module.DAYS_PER_MONTH
            self.set_demand_value(demand, "food_per_strength", module.number(food))
        else:
            goods = dict(plan["demands"][demand]["goods"]) if demand in plan["demands"] else \
                dict(self.tool.plan()["demands"][demand]["goods"])
            if amount:
                goods[good] = amount
            else:
                goods.pop(good, None)
            self.set_demand_value(demand, "goods", module.goods_map(goods))

    def set_demand_value(self, demand, key, value):
        section = self.demands.section(demand)
        setting = next((setting for setting in section["settings"] if setting["key"] == key), None)
        if setting:
            self.demands.set_value(setting, value)
            self.demands.parse()
        else:
            self.demands.add_setting(section, key, value)
        self.demands.dirty = True

    def copy_demand(self, demand, owner, name=None):
        """Copies a demand under name, or under <owner>_maintenance, gives it to the owner section, and returns the name."""
        number = 2
        name, taken = name or f"{owner}_maintenance", not name
        while taken and name in self.demands.names():
            name, number = f"{owner}_maintenance_{number}", number + 1
        source = self.demands.section(demand)
        settings = [(setting["key"], self.demands.value(setting)) for setting in source["settings"]] if source else []
        self.demands.add_section(name, settings or self.tool.new_section_settings(name))
        self.demands.dirty = True
        self.tool.loc.set(name, f"{self.side_label(owner)[0]} Maintenance")
        self.set_demand(owner, name)
        return name

    def newest_backup(self):
        found = self.tool.module.backups()
        return found[0] if found else None

    def save_names(self):
        """Writes the English names into the backup the generator just made, so Restore takes them back too."""
        newest = self.newest_backup()
        into = newest if newest != self.backup_before else None
        self.tool.loc.save(lambda contents: self.tool.module.setup.write_with_backup(contents, "apply", into))

    @property
    def units(self):
        return self.files[0][1]

    @property
    def demands(self):
        return self.files[1][1]

    def set_demand(self, unit, demand):
        """Gives a unit type section its own maintenance_demand."""
        section = self.units.section(unit)
        if section is None:
            self.units.add_section(unit, [("maintenance_demand", demand)])
        else:
            setting = next((setting for setting in section["settings"] if setting["key"] == "maintenance_demand"), None)
            if setting:
                self.units.set_value(setting, demand)
                self.units.parse()
            else:
                self.units.add_setting(section, "maintenance_demand", demand)
        self.units.dirty = True

    def reset_to_category(self):
        """Takes every setting out of the unit type section, so it uses its category's values."""
        self.commit()
        while self.file.section(self.section_name)["settings"]:
            self.file.remove_setting(self.file.section(self.section_name)["settings"][-1])
        self.file.dirty = True
        self.refresh()
