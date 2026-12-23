"""
MnT GENERATORS FROM A TERMINAL

Everything the generators window shows and changes, as commands. The window and these commands use the same code.

    python3 generators.py GENERATOR COMMAND [options]          (py on Windows, from any folder)

GENERATOR is one of:
    provisions     recipes, pop demands and the provisions price and food
    buildings      starting building levels
    units          unit maintenance
    credit         financed copies of production methods
    rgo-setup      the old RGO setup script. "buildings" writes the same file, so use that.
    rgo-levels     max level script and modifiers of the RGO buildings, into an output folder
    profit-table   an Excel table of every production method's profit, into the current folder

Read:
    list           the sections, with the numbers the window's sidebar shows
    show [NAME..]  settings and results. NAME is a section, a building or a production method
    names [KIND]   the names that settings accept
Change. Each takes the same edits, such as --set, and changes nothing without one of them or apply:
    diff           the exact change of every file that apply would write. Writes nothing
    report         the generator's own report on the edited settings. Writes nothing
    apply          writes the edits and the generated files, with one backup
Undo:
    backups        the backups, newest first
    restore [N]    back to the state before backup N

Edits are not kept between commands: give diff and apply the same ones. "GENERATOR apply --help" lists them.
A problem prints to the error output with exit code 1, and a wrong option gives exit code 2.
"""

import argparse
import difflib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

from generator_edits import ProvisionsEdits, RecipeEdits, SettingsEdits, UnitEdits
from generator_tools import TOOLS, GameDataReport
from provisions_files import WEALTH_FOOD, copies_that_differ, linked_values
from settings_files import (DEFAULT_SECTIONS, HELP, HERE, LOC_NAMES, MOD_ROOT, POP_PAGE, SettingsFile, diff_lines, list_text,
                            load_module, load_names, map_text, milk_source, number_text, parse_list, parse_map,
                            python_for_scripts, split_fixed_level)

# What apply can read or write. diff copies these, runs apply in the copy and compares.
COPIED_FOLDERS = ("in_game", "main_menu", "loading_screen", "tools/shared", "tools/generators_from_game_data")
COPIED_TYPES = (".txt", ".yml", ".csv", ".py", ".ini")
SKIPPED_FOLDERS = ("backups", "__pycache__")


class Stop(Exception):
    """A problem to print. The command ends with exit code 1."""


def unknown(what, name, choices):
    """The problem text for a name that does not exist, with the names closest to it."""
    close = difflib.get_close_matches(name, sorted(set(choices)), n=5, cutoff=0.5)
    return f"There is no {what} {name}." + (" Close names: " + ", ".join(close) + "." if close else "")


def split_edit(text, form):
    """(left side, value) of an edit such as NAME=VALUE."""
    left, equals, value = text.partition("=")
    if not equals or not left.strip() or not value.strip():
        raise Stop(f"{text} is not written as {form}.")
    return left.strip(), value.strip()


def split_name(text, form):
    """(name, part after the last dot)."""
    name, dot, part = text.rpartition(".")
    if not dot or not name or not part:
        raise Stop(f"{text} is not written as {form}.")
    return name, part


def number_of(text, what):
    try:
        value = float(text)
    except ValueError:
        value = float("nan")
    if not 0 <= value < float("inf"):
        raise Stop(f"{what} needs a number of 0 or more, not {text}.")
    return value


# ------------------------------------------------------------------ the generators

class Session(SettingsEdits):
    """One generator's settings files with the edits of this command. Nothing is written before apply."""

    def __init__(self, tool_class):
        self.app, self.names = self, {}  # The tool reads its names from app.names
        self.files = [(label, SettingsFile(path, kind)) for label, path, kind in tool_class.files]
        self.file, self.section_name = self.files[0][1], None
        self.tool = tool_class(self)
        self.names, self.problems = load_names(self.tool)
        self.force = False

    # The edit classes call these to keep the window's page in step. There is no page here.
    def commit(self):
        pass

    update_status = refresh = render_page = run_check = commit

    def open_page(self, page, focus=None):
        pass

    def side_label(self, name):
        return self.tool.label(name) if hasattr(self.tool, "label") else (name, None)

    # -------------------------------------------------------------- sections and settings

    def find(self, text, add=False):
        """(settings file, section name) of SECTION or FILE:SECTION. add makes a section the generator can have."""
        kind, colon, name = text.rpartition(":")
        files = [settings_file for _, settings_file in self.files if not colon or settings_file.kind == kind]
        if not files:
            raise Stop(unknown("settings file", kind, [settings_file.kind for _, settings_file in self.files])
                       + " Use " + " or ".join(settings_file.kind for _, settings_file in self.files) + ".")
        found = [(settings_file, other) for settings_file in files for other in settings_file.names() if other.lower() == name.lower()]
        if len(found) > 1:
            raise Stop(f"[{name}] is in more than one settings file. Write "
                       + " or ".join(f"{settings_file.kind}:{name}" for settings_file, _ in found) + ".")
        if found:
            return found[0]
        choices = [choice for settings_file in files for choice in self.tool.section_choices(settings_file)]
        owner = next((settings_file for settings_file in files if name in self.tool.section_choices(settings_file)), None)
        if add and owner:
            owner.add_section(name, self.tool.new_section_settings(name))
            owner.dirty = True
            return owner, name
        raise Stop(unknown("section", name, [other for settings_file in files for other in settings_file.names()] + choices))

    @staticmethod
    def setting(settings_file, name, key):
        section = settings_file.section(name)
        return next((setting for setting in section["settings"] if setting["key"] == key), None) if section else None

    def allowed(self, settings_file, name):
        return self.tool.allowed(settings_file, name)

    def put(self, settings_file, name, key, value):
        setting = self.setting(settings_file, name, key)
        if setting:
            settings_file.set_value(setting, value)
            settings_file.parse()
        else:
            settings_file.add_setting(settings_file.section(name), key, value)
        settings_file.dirty = True

    def set(self, text):
        form = "SECTION.KEY=VALUE or SECTION.KEY.NAME=VALUE"
        where, value = split_edit(text, form)
        parts = where.split(".")
        if len(parts) not in (2, 3) or not all(parts):
            raise Stop(f"{text} is not written as {form}.")
        settings_file, name = self.find(parts[0], add=True)
        if name == POP_PAGE:
            raise Stop("Change the pop demands with --pop, such as --pop nobles.total=8.")
        key = parts[1].lower()
        allowed = self.allowed(settings_file, name)
        if key not in allowed and not self.setting(settings_file, name, key):
            raise Stop(unknown(f"setting for [{name}] named", key, allowed) + " It takes " + ", ".join(allowed) + ".")
        spec = self.tool.fields.get(key, {"kind": ""})
        if len(parts) == 3:
            value = self.with_entry(settings_file, name, key, spec, parts[2], value)
        self.check_value(key, spec, value)
        self.put(settings_file, name, key, value)

    def with_entry(self, settings_file, name, key, spec, entry, value):
        """The whole value of a map or list setting after one of its names changed. A section that does not set it
        yet starts from the value it takes from the sections above, as the window's override does."""
        self.file = settings_file
        setting = self.setting(settings_file, name, key)
        current = settings_file.value(setting) if setting else self.inherited_value(self.tool.default_chain(settings_file, name), key)
        if spec["kind"] == "list":
            if value.lower() not in ("yes", "no"):
                raise Stop(f"{key} is a list. Use {name}.{key}.{entry}=yes to add a name, or =no to take it out.")
            names = [other for other in parse_list(current) or [] if other != entry]
            return list_text(names + [entry] if value.lower() == "yes" else names, "\n" in current)
        if spec["kind"] not in ("map", "number_or_map"):
            raise Stop(f"{key} is one value, so it takes no name after it.")
        use, levels = split_fixed_level(current) if spec["kind"] == "number_or_map" else ("", current)
        rows = parse_map(levels)
        if rows is None:
            raise Stop(f"{name}.{key} is {current}, not a map. Set the whole value.")
        rows = dict(rows)
        if value.lower() == "none":
            rows.pop(entry, None)
        else:
            rows[entry] = value
        text = map_text(list(rows.items()), "\n" in current)
        return f"{use} {text}" if rows and current.lower().startswith(use + " ") and use else text

    def check_value(self, key, spec, value):
        """Stops on a value the window would not offer. The generator checks the rest."""
        kind, low = spec["kind"], value.lower()
        if low == "none":
            return
        if kind == "choice" and low not in spec["choices"]:
            raise Stop(f"{key} is one of " + ", ".join(spec["choices"]) + f", not {value}.")
        if kind == "number":
            number_of(value, key)
        if kind == "profit" and value not in self.names.get("profit_values", {}) and not re.fullmatch(r"-?[0-9.]+%?", value):
            raise Stop(f"{key} is a percent or a script value name, not {value}.")
        if kind == "pick" and value not in self.files[1][1].names():
            raise Stop(unknown("maintenance demand", value, self.files[1][1].names()))
        text = split_fixed_level(value)[1] if kind == "number_or_map" else value
        if kind == "number_or_map" and not text.startswith("{"):
            number_of(text, key)
        elif kind in ("map", "number_or_map", "list"):
            rows = parse_list(text) if kind == "list" else parse_map(text)
            if rows is None:
                raise Stop(f"{key} is written as " + ('[ "name", "name" ].' if kind == "list" else '{ "name": 1, "name": 2 }.'))
            choices = self.names.get(spec["names"], [])
            for name in rows if kind == "list" else [name for name, _ in rows]:
                if choices and name not in choices and not milk_source(name):
                    raise Stop(unknown(f"name for {key}:", name, choices))
            for name, amount in rows if kind != "list" else []:
                if amount != "rest":
                    number_of(amount.rstrip("%"), f"{key}.{name}")

    def unset(self, text):
        settings_file, name = self.find(split_name(text, "SECTION.KEY")[0])
        key = split_name(text, "SECTION.KEY")[1].lower()
        setting = self.setting(settings_file, name, key)
        if not setting:
            raise Stop(f"[{name}] does not set {key}.")
        settings_file.remove_setting(setting)
        settings_file.dirty = True

    def add_section(self, text):
        kind, _, name = text.rpartition(":")
        if any(name in settings_file.names() for _, settings_file in self.files if kind in ("", settings_file.kind)):
            raise Stop(f"[{name}] is there already.")
        # A group of building types and a maintenance demand have a name of their own
        free = next((settings_file for _, settings_file in self.files if settings_file.kind in ("other", "demands")
                     and settings_file.kind == kind), None)
        if free and re.fullmatch(r"[\w ]+", name):
            free.add_section(name, self.tool.new_section_settings(name))
            free.dirty = True
        else:
            self.find(text, add=True)

    def remove_section(self, text):
        settings_file, name = self.find(text)
        settings_file.remove_section(settings_file.section(name))
        settings_file.dirty = True

    def nullify_section(self, text):
        self.file, name = self.find(text)
        self.nullify(name)

    def set_name(self, text):
        key, name = split_edit(text, "KEY=TEXT")
        if key not in self.named_keys():
            raise Stop(unknown("name to change for", key, self.named_keys()))
        loc = self.tool.loc
        if not loc.writable(key):
            raise Stop(f"The game defines the name of {key}, and this generator does not change it.")
        loc.set(key, name)

    def named_keys(self):
        return {name for _, settings_file in self.files for name in settings_file.names()}

    # -------------------------------------------------------------- reading

    def settings_of(self, settings_file, name):
        """{setting: its value, where the value comes from, and what it does} for every setting the section takes."""
        self.file, result = settings_file, {}
        chain = self.tool.default_chain(settings_file, name)
        own = {setting["key"]: settings_file.value(setting) for setting in settings_file.section(name)["settings"]}
        for key in list(own) + [key for key in self.allowed(settings_file, name) if key not in own]:
            source = name if key in own else next((other for other in chain if self.inherited_value([other], key) != "None"), None)
            value = own.get(key, self.inherited_value(chain, key))
            result[key] = {"value": None if value.lower() == "none" else value, "from": source, "help": self.help_of(settings_file, key)}
        return result

    def help_of(self, settings_file, key):
        return getattr(self.tool, "help", {}).get(key) or HELP.get(key) or settings_file.help.get(key, "")

    def english(self, name):
        return self.tool.loc.name(name)

    def results_of(self, settings_file, name):
        """What the settings give, as the window shows it next to them."""
        return {}

    def page(self, settings_file, name):
        return {"file": settings_file.kind, "about": self.tool.describe(settings_file, name), "english": self.english(name),
                "settings": self.settings_of(settings_file, name), **self.results_of(settings_file, name)}

    def pages(self, names):
        """{section: its page} for these names, or for every section."""
        wanted = [self.find(name) for name in names] if names else \
            [(settings_file, name) for _, settings_file in self.files for name in settings_file.names()]
        several = len({name for _, name in wanted}) < len(wanted)
        return {f"{settings_file.kind}:{name}" if several else name: self.page(settings_file, name) for settings_file, name in wanted}

    def line_of(self, settings_file, name):
        """The short result right of a section in the list."""
        totals = getattr(self.tool, "count", lambda *_: "")(settings_file, name)
        return totals

    def listing(self):
        """[{"file", "group", "section", "english", "result"}] in the order of the window's sidebar."""
        rows = []
        for _, settings_file in self.files:
            for label, head, members in self.tool.groups(settings_file):
                for name in ([head] if head else []) + [member for member in members if member and member != head]:
                    rows.append({"file": settings_file.kind, "group": label, "section": name, "english": self.english(name),
                                 "result": self.line_of(settings_file, name)})
        return rows

    def notices(self):
        return self.problems + ([self.tool.notice()] if self.tool.notice() else [])

    # -------------------------------------------------------------- writing

    OPTIONS = {}  # {settings file kind: the script's option that reads another file in its place}

    def check(self):
        """Stops when the edited settings cannot be applied."""

    def settings_arguments(self, folder):
        """The script's options that make it read the edited settings."""
        arguments = []
        for _, settings_file in self.files:
            if settings_file.content() != settings_file.path.read_bytes():
                path = folder / settings_file.path.name
                path.write_bytes(settings_file.content())
                arguments += [self.OPTIONS[settings_file.kind], str(path)]
        return arguments

    def write(self, folder):
        """Writes what the script does not write itself. Returns the script's arguments."""
        return self.settings_arguments(folder)

    def after_write(self):
        pass

    def report_arguments(self, folder):
        return ["--dry-run"] + self.settings_arguments(folder)


class BuildingSession(Session, GameDataReport):
    OPTIONS = {"rgo": "--rgo-settings", "other": "--building-settings"}

    @property
    def module(self):
        return self.tool.module

    def allowed(self, settings_file, name):
        """A section that is not a building type is a group, and a new group has no list of members yet."""
        if settings_file.kind == "other" and name.lower() not in DEFAULT_SECTIONS and name not in self.names["buildings"]:
            return self.module.GROUP_SETTINGS
        return self.tool.allowed(settings_file, name)

    def results_of(self, settings_file, name):
        totals = self.tool.placed_totals(settings_file, name)
        return {"locations": totals[0], "building_levels": totals[1]} if totals else {}

    def game_data(self):
        """How old the saved game data is, and how far the gathering of new data is."""
        saved = self.module.LOCATIONS_FILE
        state, detail = self.read_report() if self.dump_on() else ("off", 0)
        return {"saved_game_data": time.strftime("%Y-%m-%d %H:%M", time.localtime(saved.stat().st_mtime)) if saved.is_file() else None,
                "data_report": state, "locations_reported": detail if isinstance(detail, int) else 0,
                "problem": detail if state == "problem" else None}


class CreditSession(Session):
    """Generate writes into the generator's output folder, so there is no backup."""
    every = False

    def write(self, folder):
        for _, settings_file in self.files:
            if settings_file.content() != settings_file.path.read_bytes():
                settings_file.save()
        return ["--all"] if self.every else []


class UnitSession(Session, UnitEdits):
    OPTIONS = {"units": "--unit-settings", "demands": "--demand-settings"}

    def __init__(self, tool_class):
        super().__init__(tool_class)
        self.tool.document = self
        self.backup_before = self.newest_backup()

    def english(self, name):
        return self.tool.label(name)[0]

    def plan(self):
        plan = self.tool.plan()
        if plan is None:
            raise Stop(self.tool.plan_problem)
        return plan

    check = plan

    def after_write(self):
        self.save_names()

    def remove_section(self, text):
        settings_file, name = self.find(text)
        kind = self.tool.kind(settings_file, name)
        if kind in ("category", "global"):
            raise Stop(f"The generator needs [{name}].")
        users = self.users(name) if kind == "demand" else []
        if users:
            raise Stop(f"{len(users)} unit types use {name}. Give them another demand first: " + ", ".join(users) + ".")
        super().remove_section(text)

    def users(self, demand):
        return sorted(unit for unit, item in self.plan()["units"].items() if item["demand"] == demand)

    def set_good(self, text):
        where, amount = split_edit(text, "DEMAND.GOOD=AMOUNT")
        demand, good = split_name(where, "DEMAND.GOOD=AMOUNT")
        _, demand = self.find("demands:" + demand)
        if good not in self.names.get("goods", [good]):
            raise Stop(unknown("good", good, self.names["goods"]))
        self.put_good(demand, good, number_of(amount, where), self.plan())

    def copy_for(self, text):
        owner, _, name = text.partition("=")
        _, owner = self.find("units:" + owner, add=True)
        plan = self.plan()
        kind = self.tool.kind(self.units, owner)
        if kind not in ("unit", "category"):
            raise Stop(f"{owner} is not a unit type or a category.")
        if name and (name in self.demands.names() or not re.fullmatch(r"\w+", name)):
            raise Stop(f"{name} is taken." if name in self.demands.names() else f"{name} has letters a key cannot have.")
        demand = plan["units"][owner]["demand"] if kind == "unit" else self.tool.sections(self.units)[owner]["maintenance_demand"]
        self.copy_demand(demand, owner, name or None)

    def reset_unit(self, text):
        self.file, self.section_name = self.find("units:" + text)
        if self.tool.kind(self.file, self.section_name) != "unit":
            raise Stop(f"{self.section_name} is not a unit type.")
        self.reset_to_category()

    def results_of(self, settings_file, name):
        plan, kind = self.plan(), self.tool.kind(settings_file, name)
        prices, module = self.tool.game["prices_of_goods"], self.tool.module

        def goods_of(demand):
            goods = dict(plan["demands"][demand]["goods"])
            if plan["provisions"].get(demand):
                goods[module.PROVISIONS] = plan["provisions"][demand]
            return {"goods": {good: {"amount": amount, "price": prices.get(good, 0), "gold": round(amount * prices.get(good, 0), 5)}
                              for good, amount in goods.items()}, "daily_food": plan["demands"][demand]["food"]}
        if kind == "demand":
            return {"used_by": self.users(name), **goods_of(name)}
        if kind == "category":
            return {"unit_types": plan["categories"][name]["units"]}
        if kind == "unit":
            item = plan["units"][name]
            per = "gold_a_month_per_1000_men" if item["army"] else "gold_a_month_per_ship"
            result = {"category": item["category"], "demand": item["demand"], per: round(self.tool.cost(item), 5),
                      "salary": round(item["salary"], 5), **goods_of(item["demand"])}
            return result if item["army"] else {**result, "price": item["gold"], "age_factor": item["age_factor"], "crew": item["crew"]}
        return {}


class Number:
    """One number of a recipe, as text. The window has a field in its place."""

    def __init__(self, value):
        self.value = value

    def get(self):
        return self.value

    def set(self, value):
        self.value = value


class Recipe(RecipeEdits):
    """One provisions method's recipe, for the edits that keep today's amounts."""

    def __init__(self, session, name):
        self.doc = self.app = session
        self.name, self.tool, self.model, self.changed = name, session.tool, session.tool.model, set()
        self.section = session.file.section(name)
        self.read_values({setting["key"]: session.file.value(setting) for setting in self.section["settings"]}, Number)

    def touch(self, key):
        self.changed.add(key)

    def build_equation(self):
        pass

    update = build_equation


class ProvisionsSession(Session, ProvisionsEdits):
    GAME_VALUES = ("price", "food", "subsistence")

    def __init__(self, tool_class):
        super().__init__(tool_class)
        self.page_name = self.focus = self.backup_folder = None
        self.added, self.removed, self.renamed, self.value_edits, self.block_edits = {}, set(), {}, {}, {}
        self.other_cards, self.pops_changed = [], set()
        self.model = self.tool.model
        self.tool.loc.load(self.model.game_folder())
        self.model.load_game()
        self.run_check()

    # -------------------------------------------------------------- the calls the window answers with a dialog

    def run_check(self):
        if self.model.game is not None:
            self.model.analyse(self.file.lines, self.game_values())

    def confirm(self, title, question):
        if not self.force:
            raise Stop(question.replace("\n\nRemove it anyway?", "\n\nAdd --force to remove it anyway."))
        return True

    def show_problem(self, title, text):
        raise Stop(text)

    def open_page(self, page, focus=None):
        self.focus = focus

    @property
    def page(self):
        return self.page_name

    # -------------------------------------------------------------- edits

    def set(self, text):
        super().set(text)
        self.run_check()

    def unset(self, text):
        super().unset(text)
        self.run_check()

    def named_keys(self):
        game = self.model.game
        return set(game["methods"]) | set(game["others"]) | set(game["slots"]) | {
            f"{building}_slot_{number}" for building, slots in game["slots"].items() for number in range(len(slots))}

    def method(self, name):
        """The name of a production method the edits can change. A method the mod does not define once cannot change."""
        game = self.model.game
        if name not in game["methods"] and name not in game["others"]:
            raise Stop(unknown("production method", name, list(game["methods"]) + list(game["others"])))
        if not self.removable(name):
            raise Stop(f"{name} is not defined once in the mod, so it cannot change here.")
        return name

    def set_game_value(self, text):
        key, value = split_edit(text, "KEY=NUMBER")
        if key not in self.GAME_VALUES:
            raise Stop(unknown("game value", key, self.GAME_VALUES) + " Use " + ", ".join(self.GAME_VALUES) + ".")
        if not number_of(value, key):
            raise Stop(f"{key} cannot be 0.")
        self.value_edits.pop(key, None)
        if value != self.model.values[key]:
            self.value_edits[key] = value
        self.run_check()

    def pop_values(self):
        """The values the pop demands need. A problem in the settings leaves the goods without food, so it stops here."""
        if self.model.problem:
            raise Stop(self.model.problem)
        return self.game_values()

    def luxury_goods(self, values):
        return [good for good in values["luxury"] if values["food_per_unit"].get(good, 0) > 0]

    def set_pop(self, text):
        form = "POP.total=FOOD, POP.luxury=PERCENT or POP.GOOD=PERCENT"
        where, value = split_edit(text, form)
        pop, key = split_name(where, form)
        values = self.pop_values()
        goods = self.luxury_goods(values)
        if pop not in values["pops"]:
            raise Stop(unknown("pop type", pop, values["pops"]) + " Use " + ", ".join(values["pops"]) + ".")
        if key not in ["total", "luxury"] + goods:
            raise Stop(f"{key} is not total, luxury or a luxury good ({', '.join(goods)}). --add-luxury adds a good.")
        self.set_demand_row(pop, {**self.demand_row(pop, values, goods), key: number_of(value.rstrip("%"), where)})
        self.pops_changed.add(pop)

    def add_luxury(self, good):
        values = self.pop_values()
        if good in self.luxury_goods(values):
            raise Stop(f"{good} is a luxury good already.")
        if not values["food_per_unit"].get(good, 0) > 0:
            raise Stop(f"{good} has no food value. Set it first: --set general.food_per_unit.{good}=10.")
        if good not in values["goods_at"]:
            raise Stop(f"The mod's goods files do not define {good}.")
        self.change_luxury(good, True)

    def remove_luxury(self, good):
        goods = self.luxury_goods(self.pop_values())
        if good not in goods:
            raise Stop(unknown("luxury good", good, goods) + " There are " + ", ".join(goods) + ".")
        self.change_luxury(good, False)

    def new_key(self, key):
        game = self.model.game
        if not re.fullmatch(r"[A-Za-z_]\w*", key):
            raise Stop(f"{key} is not a key: letters, digits and _ only.")
        if key in game["methods"] or key in game["others"] or key in self.renamed.values():
            raise Stop(f"{key} is already used.")
        return key

    def building(self, name):
        slots = self.model.game["slots"]
        if name not in slots:
            raise Stop(unknown("building with provisions methods", name, slots))
        return slots[name]

    def new_method(self, text):
        where, key = split_edit(text, "BUILDING=KEY or BUILDING:SLOT=KEY")
        building, _, number = where.partition(":")
        slots = self.building(building)
        if number and (not number.isdigit() or not 1 <= int(number) <= len(slots)):
            raise Stop(f"{building} has slots 1 to {len(slots)}, not {number}.")
        if number and slots[int(number) - 1]["shared"]:
            raise Stop(f"Slot {number} of {building} holds shared production methods, so nothing can be added here.")
        self.add_method(building, int(number) if number else None, self.new_key(key))

    def new_slot(self, building):
        self.building(building)
        self.add_slot(building)

    def drop_method(self, name):
        self.remove_method(self.method(name))

    def new_method_key(self, text):
        old, new = split_edit(text, "OLD=NEW")
        problem = self.rename_method(self.method(old), new)
        if problem or new == old:
            raise Stop(f"{new}: {problem or 'that is its key now'}.")

    def set_method(self, text):
        form = "METHOD.GOOD=AMOUNT, METHOD.output=AMOUNT or METHOD.produced=GOOD"
        where, value = split_edit(text, form)
        name, key = split_name(where, form)
        game = self.model.game
        if self.method(name) in game["methods"]:
            raise Stop(f"{name} makes provisions. Change its settings with --set, such as --set {name}.food_out=10.")
        if key not in ("output", "produced") and key not in game["goods"]:
            raise Stop(unknown("good", key, game["goods"]))
        now = self.block_edits.get(name) or game["others"][name]
        amounts = {"inputs": dict(now["inputs"]), "output": now["output"], "produced": now["produced"]}
        if key == "produced" and value == "provisions":
            self.convert_to_provisions(name)
            return
        if key == "produced":
            if value.lower() != "none" and value not in game["goods"]:
                raise Stop(unknown("good", value, game["goods"]))
            # A new output starts at 1, as in the window
            amounts["produced"], amounts["output"] = (None, 0.0) if value.lower() == "none" else (value, amounts["output"] or 1.0)
        elif key == "output":
            if not amounts["produced"]:
                raise Stop(f"{name} makes nothing. Set {name}.produced first.")
            amounts["output"] = number_of(value, where)
        elif value.lower() == "none":
            amounts["inputs"].pop(key, None)
        else:
            amounts["inputs"][key] = number_of(value, where)
        self.block_edits[name] = amounts

    def recipe(self, name):
        if name not in self.model.results or not self.file.section(name):
            raise Stop(unknown("provisions method in the settings", name, self.file.names()))
        return Recipe(self, name)

    def keep_recipe(self, recipe):
        self.write_edits(self.file, recipe.edits())
        self.file.dirty = True
        self.run_check()

    def fix_side(self, text):
        name, side = split_edit(text, "METHOD=inputs or METHOD=output")
        if side not in ("inputs", "output"):
            raise Stop(f"The fixed side is inputs or output, not {side}.")
        recipe = self.recipe(name)
        if recipe.fixed_side() != side:
            recipe.set_fixed(side)
            self.keep_recipe(recipe)

    def swap_good_unit(self, text):
        name, good = split_name(text, "METHOD.GOOD")
        recipe = self.recipe(name)
        row = next((row for row in recipe.recipe if row[0] == good), None)
        other = next((row for row in recipe.other if row[0] == good), None)
        if row is None and other is None:
            raise Stop(unknown(f"input of {name} named", good, [row[0] for row in recipe.recipe + recipe.other]))
        if row:
            recipe.swap_recipe_unit(row)
        else:
            recipe.swap_unit(other)
        self.keep_recipe(recipe)

    # -------------------------------------------------------------- reading

    def margin_of(self, name):
        """(margin, profit) of an other production method, at base prices."""
        info = self.block_edits.get(name) or self.model.game["others"][name]
        prices = getattr(self.model, "prices", None) or self.model.game["prices"]
        value = info["output"] * prices.get(info["produced"], 0)
        cost = sum(prices.get(good, 0) * amount for good, amount in info["inputs"].items())
        return 1 - cost / value if value > 0 else None, value - cost

    def method_page(self, name):
        """A production method's live check, as its card in the window shows it."""
        game = self.model.game
        page = {"english": self.english(name), "state": "Apply removes it." if name in self.removed else
                f"Apply renames it to {self.renamed[name]}." if name in self.renamed else None}
        result = self.model.results.get(name)
        if result:
            building, slot = game["slot_of"].get(name, (None, None))
            return {**page, "buildings": result["owners"], "slot": slot, "inputs": {good: round(amount, 5) for good, amount in result["inputs"].items()},
                    "provisions": round(result["output"], 5), "food_out": round(result["food_out"], 5),
                    "margin_percent": None if result["margin"] is None else round(result["margin"] * 100, 2),
                    "profit": round(result["profit"], 5), "health": result["health"], "problems": result["reasons"] + result["flags"],
                    "pending": result["pending"] or None}
        if name not in game["others"]:
            return {**page, "problems": ["No production method has this name."]}
        info = self.block_edits.get(name) or game["others"][name]
        margin, profit = self.margin_of(name)
        where = [(building, number) for building, slots in game["slots"].items() for number, slot in enumerate(slots, 1)
                 if name in slot["methods"]]
        return {**page, "buildings": sorted({building for building, _ in where}), "slot": where[0][1] if where else None,
                "inputs": info["inputs"], "produced": info["produced"], "output": info["output"],
                "margin_percent": None if margin is None else round(margin * 100, 2), "profit": round(profit, 5),
                "shared": game["others"][name]["shared"], "can_change": self.removable(name)}

    def results_of(self, settings_file, name):
        if name.lower() == "general":
            values = self.game_values()
            follow = linked_values(values) or {}
            return {"game_values": {key: values[key] for key in self.GAME_VALUES},
                    "follow_game_values": {"base_production": follow.get("base_production"), "FOOD_PRICE": follow.get("food_price"),
                                           "mnt_food divide": follow.get("divide"), WEALTH_FOOD: values["subsistence"]},
                    "do_not_follow_yet": [f"{what} is {has}, needs {needs} ({path})" for what, path, has, needs
                                          in copies_that_differ(MOD_ROOT, self.model.values)],
                    "army_demands_to_write": [f"{plan['name']}: provisions {plan['provisions']}" for plan in self.model.army_pending]}
        if name in self.model.game["slots"]:
            return {"slots": {str(number): ("shared: " if slot["shared"] else "") + ", ".join(slot["methods"])
                              for number, slot in enumerate(self.model.game["slots"][name], 1)}}
        return self.method_page(name)

    def pop_page(self):
        values = self.game_values()
        goods = self.luxury_goods(values)
        pops = {}
        for pop in values["pops"]:
            row = self.demand_row(pop, values, goods)
            pops[pop] = {"total": round(row["total"], 5), "luxury": round(row["luxury"], 2), "provisions_food": values["pops"][pop],
                         "provisions_food_in_game_files": self.model.values["pops"][pop],
                         **{good: round(row.get(good, 0), 2) for good in goods}}
        return {"about": "Food per 1,000 pops a month. luxury is the percent of it that luxury goods carry. "
                         "A good's number is its percent of the luxury food.", "pops": pops}

    def pages(self, names):
        game, result = self.model.game, {}
        if not names:
            names = [name for name in self.file.names() if name != POP_PAGE] + [POP_PAGE] \
                + [name for name in list(game["slots"]) + list(self.model.results) if not self.file.section(name)] + list(game["others"])
        for name in names:
            if name.lower() == POP_PAGE:
                result[POP_PAGE] = self.pop_page()
            elif self.file.section(name) or name.lower() == "general":
                settings_file, name = self.find(name)
                result[name] = {"about": self.tool.describe(settings_file, name), "english": self.english(name),
                                "settings": self.settings_of(settings_file, name), **self.results_of(settings_file, name)}
            elif name in game["slots"]:
                result[name] = {"about": "Building type.", "english": self.english(name), **self.results_of(self.file, name)}
            elif name in self.model.results or name in game["others"]:
                result[name] = self.method_page(name)
            else:
                raise Stop(unknown("section, building or production method", name,
                                   self.file.names() + list(game["slots"]) + list(game["methods"]) + list(game["others"])))
        return result

    def listing(self):
        rows = [{"group": None, "section": name, "english": None, "result": ""} for name in ("general", POP_PAGE)]
        game = self.model.game
        seen = set()
        for building, slots in game["slots"].items():
            for number, slot in enumerate(slots, 1):
                for name in slot["methods"]:
                    page = self.method_page(name)
                    margin = "" if page["margin_percent"] is None else f"{page['margin_percent']:+.0f}%"
                    notes = [page.get("health") if page.get("health") in ("bad", "warn") else "", page.get("pending") or "",
                             "not provisions" if name in game["others"] else ""]
                    rows.append({"group": f"{building} slot {number}", "section": name, "english": page["english"],
                                 "result": "  ".join(note for note in [margin] + notes if note)})
                    seen.add(name)
        return rows + [{"group": "Other sections", "section": name, "english": self.english(name), "result": ""}
                       for name in list(self.model.results) + self.file.names()
                       if name not in seen and name not in game["slots"] and name not in ("general", POP_PAGE)]

    # -------------------------------------------------------------- writing

    def check(self):
        self.run_check()
        if self.model.problem:
            raise Stop(self.model.problem)
        for pop in self.pops_changed:
            row = self.demand_settings().get(pop, {})
            shares = sum(value for key, value in row.items() if key not in ("total", "luxury"))
            if row.get("total") and row.get("luxury") and abs(shares - 100) >= 0.05:
                raise Stop(f"The luxury goods of {pop} total {number_text(shares)}%, and they need 100%.")

    def write_files(self, contents):
        """The settings and the names go into the same backup as the building files, so one restore undoes it all."""
        writer = load_module(self.tool.script, "provisions_methods_write")
        self.backup_folder = writer.write_with_backup(contents, "apply", [], self.backup_folder)

    def write(self, folder):
        self.write_changes()
        if self.file.content() != self.file.path.read_bytes():
            self.write_files({self.file.path: self.file.content()})
        return ["--apply"] + (["--into-backup", str(self.backup_folder)] if self.backup_folder else [])

    def report_arguments(self, folder):
        path = folder / self.file.path.name
        path.write_bytes(self.file.content())
        return ["--settings", str(path)]


SESSIONS = {"provisions": ProvisionsSession, "buildings": BuildingSession, "units": UnitSession, "credit": CreditSession}

# The generators that have no settings file and no window
SCRIPTS = {"rgo-setup": (HERE / "rgo_setup" / "rgo_setup.py",
                         "The old RGO setup script. It writes main_menu/setup/1337/98_mnt_rgo_setup.txt. \"buildings apply\" "
                         "writes that file too, from settings with more choices, so use \"buildings\". "
                         "Its settings are at the top of the script."),
           "rgo-levels": (HERE / "rgo_building" / "rgo_building.py",
                          "Writes the max level script, modifiers and texts of the RGO buildings into rgo_building/output. "
                          "Its templates are in rgo_building/input_templates."),
           "profit-table": (HERE / "pm_profitability_excel" / "pm_profitability_excel.py",
                            "Writes production_methods.xlsx into the current folder. It needs the pandas and xlsxwriter packages.")}


# ------------------------------------------------------------------ the edits

# option: (session method, what it takes, help). Each edit runs in the order it is written.
COMMON_EDITS = {
    "--set": ("set", "SECTION.KEY[.NAME]=VALUE", "set a setting, or one NAME in a map or list setting. In a map, None takes the "
              "name out. In a list, yes adds it and no takes it out. A section that is not there yet is added. Write "
              "FILE:SECTION when two settings files have the section"),
    "--unset": ("unset", "SECTION.KEY", "take a setting out, so the section uses its default"),
    "--add-section": ("add_section", "SECTION", "add a section"),
    "--remove-section": ("remove_section", "SECTION", "delete a section and its settings"),
}
NAME_EDIT = {"--name": ("set_name", "KEY=TEXT", "set the English name of a key")}
EDITS = {
    "provisions": {**COMMON_EDITS, **NAME_EDIT,
        "--game-value": ("set_game_value", "price|food|subsistence=NUMBER", "set the provisions price, the food in one unit, or the "
                         "subsistence food. The values that follow them change too"),
        "--pop": ("set_pop", "POP.total|luxury|GOOD=NUMBER", "set a pop type's food per 1,000 pops, the percent of it that luxury "
                  "goods carry, or one good's percent of the luxury food"),
        "--add-luxury": ("add_luxury", "GOOD", "let pops buy a good as luxury food"),
        "--remove-luxury": ("remove_luxury", "GOOD", "stop pops from buying a good as luxury food"),
        "--add-method": ("new_method", "BUILDING[:SLOT]=KEY", "add a blank production method. Set it up with --set KEY.recipe and "
                         "--set KEY.food_out, or with --method when the slot does not make provisions"),
        "--add-slot": ("new_slot", "BUILDING", "add a production slot for provisions. Fill it with --add-method BUILDING:SLOT=KEY"),
        "--remove-method": ("drop_method", "METHOD", "remove a production method and its names from the mod"),
        "--rename-method": ("new_method_key", "OLD=NEW", "rename a production method everywhere in the mod. Other edits in the same "
                            "command use the old key"),
        "--method": ("set_method", "METHOD.GOOD|output|produced=VALUE", "change a production method that does not make provisions. "
                     "None takes an input out. produced=provisions turns it into a provisions method"),
        "--fix-side": ("fix_side", "METHOD=inputs|output", "choose which side stays when food values change. Today's amounts stay"),
        "--swap-unit": ("swap_good_unit", "METHOD.GOOD", "switch an input between a flat amount and a percent. Today's amount stays")},
    "buildings": {**COMMON_EDITS,
        "--nullify": ("nullify_section", "SECTION", "set every default that the section can turn off to None")},
    "units": {**COMMON_EDITS, **NAME_EDIT,
        "--good": ("set_good", "DEMAND.GOOD=AMOUNT", "set one good of a maintenance demand. 0 takes it out. provisions sets the daily food"),
        "--copy-demand": ("copy_for", "UNIT[=NAME]", "copy the demand of a unit type or category under a new name, for it alone"),
        "--reset-unit": ("reset_unit", "UNIT", "take every setting out of a unit type, so it uses its category's values")},
    "credit": {"--set": COMMON_EDITS["--set"]},
}
EXAMPLES = {
    "provisions": ["show PM_RGO_wheat_provisions --json", "diff --set general.food_per_unit.wheat=13 --pop nobles.total=9",
                   "apply --game-value subsistence=1.25"],
    "buildings": ["list", "diff --set \"rgo:all rgo buildings.level_ceiling=4\"", "game-data"],
    "units": ["show army_infantry", "diff --good artillery_maintenance.cannons=0.2", "apply --copy-demand a_age_3_discovery_artillery"],
    "credit": ["show", "diff --set general.buildings.farming_village=yes", "apply --all"],
}


class Edit(argparse.Action):
    """Keeps the edits in the order they were written."""

    def __call__(self, parser, namespace, value, option=None):
        namespace.edits = (namespace.edits or []) + [(option, value)]


# ------------------------------------------------------------------ running the scripts

def script_run(script, arguments):
    """Runs a generator script. Returns (exit code, its output)."""
    environment = dict(os.environ, PYTHONIOENCODING="utf-8", PYTHONUTF8="1",
                       PYTHONPATH=os.pathsep.join([str(MOD_ROOT)] + [path for path in [os.environ.get("PYTHONPATH")] if path]))
    done = subprocess.run([python_for_scripts(), str(script), *arguments], env=environment, encoding="utf-8", errors="replace",
                          stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    return done.returncode, done.stdout


def run_and_print(script, arguments):
    """Runs a generator script and prints what it says."""
    code, output = script_run(script, arguments)
    if code:
        raise Stop(output.strip())
    print(output.strip())


def file_copy():
    """(copy of the mod's script files and these tools, {path in the copy: bytes}). The caller deletes the folder."""
    root, before = Path(tempfile.mkdtemp(prefix="mnt_gen_")), {}

    def keep(source, target, **_):
        content = Path(source).read_bytes()
        Path(target).write_bytes(content)
        before[Path(target)] = content

    def ignored(folder, names):
        return [name for name in names if name in SKIPPED_FOLDERS
                or Path(name).suffix.lower() not in COPIED_TYPES and (Path(folder) / name).is_file()]
    for folder in COPIED_FOLDERS:
        shutil.copytree(MOD_ROOT / folder, root / folder, ignore=ignored, copy_function=keep)
    return root, before


def preview(arguments):
    """Runs the same apply in a copy of the files, and prints how each file changes."""
    root, before = file_copy()
    try:
        script = root / Path(__file__).resolve().relative_to(MOD_ROOT)
        code, output = script_run(script, arguments)
        if code:
            raise Stop(output.strip())
        after = {path: path.read_bytes() for path in root.rglob("*") if path.is_file() and path.suffix != ".pyc"
                 and not set(SKIPPED_FOLDERS) & set(path.relative_to(root).parts)}
        changed = sorted(path for path in set(before) | set(after) if before.get(path) != after.get(path))
        for path in changed:
            old, new = (content.decode("utf-8-sig", errors="replace").replace("\r\n", "\n").split("\n") if content is not None else []
                        for content in (before.get(path), after.get(path)))
            print(path.relative_to(root).as_posix() + ("  (new file)" if path not in before else "  (deleted)" if path not in after else ""))
            print("\n".join(diff_lines(old, new)) or "Only the line endings or the byte order mark change.")
            print()
        print(f"{len(changed)} files change. Nothing was written." if changed else "No files change.")
    finally:
        shutil.rmtree(root, ignore_errors=True)


def apply(session):
    """Writes the edits, runs the generator and prints the files that changed."""
    session.check()
    writer = load_module(session.tool.script, session.tool.script.stem + "_backups")
    backups = writer.backups if hasattr(writer, "backups") else list
    before = backups()
    folder = Path(tempfile.mkdtemp(prefix="mnt_gen_"))
    outputs = output_files(session)
    try:
        code, output = script_run(session.tool.script, session.write(folder))
    finally:
        shutil.rmtree(folder, ignore_errors=True)
    if code == 0:
        session.after_write()
    new = [backup for backup in backups() if backup not in before]
    if code:
        raise Stop(output.strip() + (f"\nSome files were written before the problem. \"restore 1\" takes backup {new[0].name} back." if new else ""))
    if new:
        files = sorted(path.relative_to(new[0] / "after").as_posix() for path in (new[0] / "after").rglob("*") if path.is_file())
        print("\n".join(files))
        print(f"\nWrote {len(files)} files. Backup {new[0].name}: \"restore 1\" takes it back.")
    elif hasattr(writer, "backups"):
        print("No files change.")
    else:
        changed = [path.relative_to(MOD_ROOT).as_posix() for path, content in output_files(session).items() if outputs.get(path) != content]
        print(output.strip())
        print("\n" + ("\n".join(changed) + f"\n\nWrote {len(changed)} files. There is no backup." if changed else "No files change."))


def output_files(session):
    """{path: bytes} of the settings and the output folder of a generator that makes no backups."""
    folder = session.tool.script.parent
    return {path: path.read_bytes() for path in [*folder.glob("*.txt"), *(folder / "output").glob("*")] if path.is_file()}


# ------------------------------------------------------------------ printing

def print_value(key, value, indent):
    space = "  " * indent
    if isinstance(value, dict):
        if value and not any(isinstance(inner, (dict, list)) for inner in value.values()) and indent > 1:
            print(f"{space}{key}: " + ", ".join(f"{name} {inner}" for name, inner in value.items()))
            return
        print(f"{space}{key}:" + ("" if value else " none"))
        for name, inner in value.items():
            print_value(name, inner, indent + 1)
    elif isinstance(value, list):
        if not any(" " in str(item) for item in value):
            print(f"{space}{key}: " + (", ".join(map(str, value)) or "none"))
            return
        print(f"{space}{key}:")
        for item in value:
            print(f"{space}  {item}")
    elif value is not None:
        print(f"{space}{key}: {value}")


def print_pages(pages):
    for name, page in pages.items():
        print(f"[{name}]" + "".join(f"   {page[key]}" for key in ("english", "about") if page.get(key) and page[key] != name))
        settings = page.get("settings", {})
        width = max((len(key) for key in settings), default=0)
        for key, setting in settings.items():
            where = "" if setting["from"] == name.rpartition(":")[2] else f"   from [{setting['from']}]" if setting["from"] else ""
            value = re.sub(r"\s+", " ", setting["value"]) if setting["value"] is not None else "None" if setting["from"] else "-"
            print(f"  {key:<{width}} = {value}{where}")
        for key, value in page.items():
            if key not in ("settings", "english", "about"):
                print_value(key, value, 1)
        print()


def print_json(data):
    print(json.dumps(data, indent=2, ensure_ascii=False))


def show_names(session, kind, as_json):
    """The lists of names, and the settings with what each takes."""
    kinds = {key: value for key, value in session.names.items() if isinstance(value, list)}
    kinds["profit"] = kinds.get("profit", [])
    settings = {}
    for _, settings_file in session.files:
        for name in settings_file.names():
            for key in session.allowed(settings_file, name) if name != POP_PAGE else []:
                spec = session.tool.fields.get(key, {})
                takes = " or ".join(spec.get("choices", [])) or {
                    "map": f"a map of {spec.get('names')}", "list": f"a list of {spec.get('names')}", "pick": "a maintenance demand",
                    "number_or_map": f"a number, or a map of {spec.get('names')}. base or minimum can stand before it",
                    "profit": "a percent or a name from profit"}.get(spec.get("kind"), "a value")
                settings.setdefault(key, {"takes": takes, "help": session.help_of(settings_file, key)})
    if kind is None:
        data = {**{key: len(names) for key, names in kinds.items()}, "settings": len(settings)}
    elif kind == "settings":
        data = settings
    elif kind in kinds:
        loc = getattr(session.tool, "loc", None) if kind in LOC_NAMES or kind in ("methods", "goods", "recipe") else None
        data = {name: (loc.name(name) if loc else None) or "" for name in kinds[kind]}
    else:
        raise Stop(unknown("list of names", kind, list(kinds) + ["settings"]) + " There are " + ", ".join([*kinds, "settings"]) + ".")
    if as_json:
        print_json(data)
        return
    width = max((len(name) for name in data), default=0)
    for name, value in data.items():
        print((f"{name:<{width}}  " + (f"{value['takes']}. {value['help']}" if isinstance(value, dict) else str(value))).rstrip())


def print_list(session, as_json):
    rows, group = session.listing(), None
    if as_json:
        print_json({"notices": session.notices(), "sections": rows})
        return
    several = len(session.files) > 1
    width = max((len(row["section"]) for row in rows), default=0)
    for row in rows:
        heading = " ".join(part for part in ((f"{row['file']}:" if several else ""), row["group"] or "") if part)
        if heading != group:
            group = heading
            print("\n" + heading if heading else "")
        print(f"  {row['section']:<{width}}  {row['result']:<14}  {row['english'] or ''}".rstrip())


# ------------------------------------------------------------------ the command line

def make_parser():
    parser = argparse.ArgumentParser(prog="generators.py", description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    generators = parser.add_subparsers(dest="generator", metavar="GENERATOR", required=True)
    for name in SESSIONS:
        lines = [f"    python3 generators.py {name} {example}" for example in EXAMPLES[name]]
        tool = generators.add_parser(name, help=TOOLS[name].purpose, description=f"{TOOLS[name].title}. {TOOLS[name].purpose}",
                                     epilog="Examples:\n" + "\n".join(lines), formatter_class=argparse.RawDescriptionHelpFormatter)
        commands = tool.add_subparsers(dest="command", metavar="COMMAND", required=True)

        def command(key, text, edits=False, as_json=False, name=name, commands=commands):
            made = commands.add_parser(key, help=text, description=text[0].upper() + text[1:] + ".")
            made.set_defaults(edits=None)
            if as_json:
                made.add_argument("--json", action="store_true", help="print JSON")
            for option, (_, takes, help_text) in EDITS[name].items() if edits else ():
                made.add_argument(option, action=Edit, metavar=takes, help=help_text, dest="edits")
            if edits and name == "provisions":
                made.add_argument("--force", action="store_true", help="remove a production method that other files still name")
            return made
        command("list", "print the sections with the numbers of the window's sidebar", as_json=True)
        command("show", "print settings and results, with the edits put in when there are any", edits=True, as_json=True).add_argument(
            "names", nargs="*", metavar="NAME", help="a section, a building or a production method. All of them when left out")
        command("names", "print the names that settings accept", as_json=True).add_argument(
            "kind", nargs="?", metavar="KIND", help="one of the lists. \"settings\" lists every setting and what it takes")
        changes = [command("diff", "print the exact change of every file that apply would write, and write nothing", edits=True),
                   command("apply", "write the edits and the generated files" + ("" if name == "credit" else ", with one backup"), edits=True)]
        if name == "credit":
            for made in changes:
                made.add_argument("--all", action="store_true", help="every building that has a financing slot now")
            continue
        command("report", "print the generator's own report on the edited settings, and write nothing", edits=True)
        if name in ("provisions", "units"):
            command("import", "add the production methods that the settings do not have yet" if name == "provisions" else
                    "replace both settings files with the values in the game files now, with a backup")
        else:
            command("game-data", "print how old the saved game data is and how far a new report is", as_json=True).add_argument(
                "--prepare", action="store_true", help="turn the data report on and remove the old setup files, so that the next new "
                "game reports every location. Start a new game with only this mod, then run apply")
        command("backups", "list the backups, newest first")
        restore = command("restore", "undo to a backup")
        restore.add_argument("number", nargs="?", type=int, default=1, metavar="N", help="the backup's number, 1 when left out")
        restore.add_argument("--force", action="store_true", help="also when a file changed after the backup")
    for name, (_, text) in SCRIPTS.items():
        tool = generators.add_parser(name, help=text.partition(".")[0], description=text)
        commands = tool.add_subparsers(dest="command", metavar="COMMAND", required=True)
        if name != "profit-table":
            commands.add_parser("diff", help="print what apply would change, and write nothing")
        commands.add_parser("apply", help="run the script")
    return parser


def open_session(arguments):
    session = SESSIONS[arguments.generator](TOOLS[arguments.generator])
    session.force = getattr(arguments, "force", False)
    for option, value in arguments.edits or []:
        getattr(session, EDITS[arguments.generator][option][0])(value)
    return session


def main():
    for stream in (sys.stdout, sys.stderr):
        if hasattr(stream, "reconfigure"):
            stream.reconfigure(encoding="utf-8", errors="replace")
    arguments = make_parser().parse_args()
    command = arguments.command
    if command == "diff":
        # The command line again, with apply in place of diff
        index = sys.argv.index("diff", 2)
        preview(sys.argv[1:index] + ["apply"] + sys.argv[index + 1:])
        return
    if arguments.generator in SCRIPTS:
        run_and_print(SCRIPTS[arguments.generator][0], [])
        return
    script = TOOLS[arguments.generator].script
    plain = {"import": ["--import"], "backups": ["--backups"],
             "restore": ["--restore", str(getattr(arguments, "number", 1))] + (["--force"] if getattr(arguments, "force", False) else []),
             "game-data": ["--setup-data-dump"] if getattr(arguments, "prepare", False) else None}.get(command)
    if plain:
        run_and_print(script, plain)
        return

    session = open_session(arguments)
    if command == "list":
        print_list(session, arguments.json)
    elif command == "names":
        show_names(session, arguments.kind, arguments.json)
    elif command == "show":
        pages = session.pages(arguments.names)
        if arguments.json:
            print_json({"notices": session.notices(), "sections": pages})
        else:
            print_pages(pages)
    elif command == "game-data":
        data = session.game_data()
        if arguments.json:
            print_json(data)
        else:
            for key, value in data.items():
                print_value(key, value, 0)
    elif command == "report":
        session.check()
        folder = Path(tempfile.mkdtemp(prefix="mnt_gen_"))
        try:
            run_and_print(script, session.report_arguments(folder))
        finally:
            shutil.rmtree(folder, ignore_errors=True)
    elif command == "apply":
        session.every = getattr(arguments, "all", False)
        apply(session)
    if not getattr(arguments, "json", False):
        for notice in session.notices():
            print(notice, file=sys.stderr)


if __name__ == "__main__":
    try:
        main()
    except Stop as problem:
        print(problem, file=sys.stderr)
        sys.exit(1)
