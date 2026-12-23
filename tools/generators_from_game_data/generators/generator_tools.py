"""
What each generator's settings mean: its files, its sections, the names a setting takes and its defaults.

The generators window and the command line share this file. It needs no window.
"""

import collections
import re

from provisions_files import ProvisionsModel
from settings_files import (BUILDING_FIELDS, BUILDING_SETUP, CREDIT_FIELDS, CREDIT_FINANCING, DEFAULT_SECTIONS, DUMP_ON, HERE,
                            PROVISIONS, PROVISIONS_FIELDS, UNIT_MAINTENANCE, Localization, load_module, parse_list, scaled_text,
                            short_name, short_number)


class NoIcons:
    """Stands in for the window's icons. Every icon is None."""

    def __getattr__(self, name):
        return lambda *arguments: None


class BuildingSetup:
    title = "Building setup"
    purpose = "Starting building levels."
    script = BUILDING_SETUP
    fields = BUILDING_FIELDS
    files = [("RGO building types", HERE / "building_setup" / "rgo_setup_settings.txt", "rgo"),
             ("Other building types", HERE / "building_setup" / "building_setup_settings.txt", "other")]
    none_turns_off = True  # A missing setting uses the default section; None turns the default off
    # The generator needs a value for these, so Nullify Global Settings leaves them alone
    keep_on_nullify = ("place", "place_as_secondary", "destroy_vanilla_building_levels_before_counting",
                       "final_level_multiplier", "round_levels", "thousand_pops_per_level", "development_per_level")
    actions = [
        ("Restore Backup Data", "restore", None, "Restore a backup version, Apply always creates one before running", False),
        ("Gather Foundational Building Setup Data", "game data", None,
         "To avoid completely overriding the existing setup files, this tool gathers a report on the buildings present "
         "at each location by default so it can account for them when setting up our custom building levels. This is "
         "non-destructive and a walkthrough prompt will direct you through the steps to do it correctly.", False),
    ]
    console_hint = ""

    names_from_loc = True  # load_names reads the English names into self.loc

    def __init__(self, app):
        self.app = app
        self.module = load_module(BUILDING_SETUP, "building_setup_settings_lists")
        self.loc = Localization()
        try:
            game_folder = self.module.find_game_folder()
        except Exception:  # Icons then come from the mod only
            game_folder = None
        self.game_folder, self.icons = game_folder, NoIcons()

    def placed(self):
        """{building type: (locations, building levels) in the setup files}, read again when a setup file changes."""
        paths = (self.module.RGO_OUTPUT_FILE, self.module.BUILDING_OUTPUT_FILE)
        stamp = tuple(path.stat().st_mtime if path.is_file() else 0 for path in paths)
        if getattr(self, "placed_stamp", None) != stamp:
            self.placed_stamp, self.placed_counts = stamp, {}
            for path in paths:
                if path.is_file():
                    for building, locations in self.module.placed_levels(path.read_bytes()).items():
                        self.placed_counts[building] = (len(locations), sum(locations.values()))
        return self.placed_counts

    def file_count(self, settings_file):
        """Locations / building levels the setup files place for the building types of one settings file."""
        rgo = self.module.RGO_PREFIX
        counts = [count for building, count in self.placed().items() if building.startswith(rgo) == (settings_file.kind == "rgo")]
        return f"{sum(count[0] for count in counts):,} / {sum(count[1] for count in counts):,}" if counts else ""

    def placed_totals(self, settings_file, name):
        """(locations, building levels) the setup files place for a building type, or for every member of a
        distribution group. None when they place none."""
        placed = self.placed()
        members = self.group_members(settings_file).get(name)
        counts = [placed[member] for member in (members if members is not None else [name]) if member in placed]
        if members is None and not counts:
            return None
        return sum(count[0] for count in counts), sum(count[1] for count in counts)

    def count(self, settings_file, name):
        totals = self.placed_totals(settings_file, name)
        return f"{totals[0]:,} / {totals[1]:,}" if totals else ""

    def count_hint(self, settings_file, name):
        totals = self.placed_totals(settings_file, name)
        return f"{totals[0]:,} locations / {totals[1]:,} building levels in the setup files" if totals else ""

    def label(self, name, size=16):
        """(text, icon) for a section: a building type's English name and icon, other sections as named."""
        lower = name.lower()
        if lower == "general":
            return "General", None
        if lower in DEFAULT_SECTIONS or name not in self.app.names.get("buildings", [name]):
            return name, None  # A distribution group has the name it was given
        return self.loc.name(name) or short_name(name), self.icons.building(name, size)

    def notice(self):
        """A warning above the form while the data dump is on."""
        path = self.module.DUMP_EFFECT_FILE
        if path.is_file() and DUMP_ON.search(path.read_text(encoding="utf-8-sig")):
            return "Gathering the foundational building setup data is not finished. Click here to continue."
        return None

    def group_members(self, settings_file):
        """{group section: its member building types}."""
        groups = {}
        for section in settings_file.sections:
            for setting in section["settings"]:
                if setting["key"] == self.module.GROUP_SETTING:
                    groups[section["name"]] = parse_list(settings_file.value(setting)) or []
        return groups

    def allowed(self, settings_file, name):
        module = self.module
        if name.lower() == "general":
            return module.RGO_GENERAL_SETTINGS if settings_file.kind == "rgo" else module.BUILDING_GENERAL_SETTINGS
        if settings_file.kind == "rgo":
            return module.RGO_BUILDING_SETTINGS
        groups = self.group_members(settings_file)
        if name in groups:
            return module.GROUP_SETTINGS
        if any(name in members for members in groups.values()):
            return module.GROUP_MEMBER_SETTINGS
        return module.OTHER_BUILDING_SETTINGS

    def groups(self, settings_file):
        """[(group label or None, the section the label opens or None, member sections)] for the sidebar.
        None puts the members straight under the file."""
        names = settings_file.names()
        defaults = [name for name in names if name.lower() in DEFAULT_SECTIONS]
        result, placed = [(None, None, defaults)], set(defaults)
        for group, members in self.group_members(settings_file).items():
            inside = [name for name in members if name in names]
            result.append((group, group, inside))
            placed.update(inside + [group])
        result.append((None, None, [name for name in names if name not in placed]))
        return result

    def describe(self, settings_file, name):
        lower = name.lower()
        if lower == "general":
            return "Settings for the whole file."
        if lower in DEFAULT_SECTIONS:
            return "Default settings for every building type in this file."
        groups = self.group_members(settings_file)
        if name in groups:
            return "Building types in this group share one level."
        group = next((group for group, members in groups.items() if name in members), None)
        if group:
            return f"In group {group}."
        return "RGO building type." if settings_file.kind == "rgo" else "Building type."

    def default_chain(self, settings_file, name):
        """The sections a missing setting falls back to, nearest first."""
        if name.lower() == "general" or name.lower() in DEFAULT_SECTIONS:
            return []
        default = self.module.RGO_DEFAULT_SECTION if settings_file.kind == "rgo" else self.module.BUILDING_DEFAULT_SECTION
        group = next((group for group, members in self.group_members(settings_file).items() if name in members), None)
        return ([group] if group else []) + [default]

    def section_choices(self, settings_file):
        return self.app.names.get("rgo_buildings" if settings_file.kind == "rgo" else "other_buildings", [])

    def new_section_settings(self, name):
        return []


class GameDataReport:
    """How far the gathering of new game data is. self.module is the building setup script.
    The report follows the files: the dump effect's gate and debug.log."""

    log_seen, report = None, ("waiting", 0)

    def dump_on(self):
        path = self.module.DUMP_EFFECT_FILE
        return path.is_file() and bool(DUMP_ON.search(path.read_text(encoding="utf-8-sig")))

    def read_report(self):
        """("waiting" | "writing" | "ready" | "problem", locations or text) for the debug.log written after Prepare.
        debug.log is read again only when it changed."""
        try:
            log = self.module.find_debug_log()
        except self.module.Problem as problem:
            return "problem", str(problem)
        prepared = self.module.DUMP_EFFECT_FILE.stat().st_mtime
        if log is None or log.stat().st_mtime <= prepared:
            self.log_seen = None
            return "waiting", 0
        seen = (log.stat().st_mtime, log.stat().st_size)
        if seen != self.log_seen:
            self.log_seen = seen
            text = log.read_text(encoding="utf-8", errors="replace")
            prefix = self.module.DUMP_PREFIX
            start = text.rfind(f"{prefix}record=start;version={self.module.DUMP_VERSION}")
            end = text.find(prefix + "record=end", start) if start >= 0 else -1
            if start < 0:
                self.report = ("started", 0)
            elif end < 0:
                self.report = ("writing", text.count(prefix + "record=location;", start))
            else:
                self.report = ("ready", text.count(prefix + "record=location;", start, end))
        return self.report


class ProvisionsMethods:
    title = "Provisions methods"
    purpose = "Recipe and food amount for each method."
    script = PROVISIONS
    fields = PROVISIONS_FIELDS
    files = [("Provisions methods", HERE / "provisions_methods" / "provisions_methods_settings.txt", "provisions")]
    none_turns_off = False  # None and a missing setting both use the default
    actions = [
        ("Sync From Files", ["--import"], None, "Sync existing production method code to tool config", False),
        ("Restore Backup Data", "restore", None, "Restore a backup version, Apply always creates one before running", False),
    ]
    console_hint = ""

    def __init__(self, app):
        self.app = app
        self.model, self.loc = ProvisionsModel(), Localization()
        try:
            game_folder = self.model.game_folder()
        except Exception:  # Icons and names then come from the mod only
            game_folder = None
        self.game_folder, self.icons = game_folder, NoIcons()

    def notice(self):
        return self.model.problem

    def is_building(self, name):
        return name in self.app.names.get("method_owners", []) and name not in self.app.names.get("methods", [])

    def allowed(self, settings_file, name):
        if name.lower() == "general":
            return ["food_per_unit", "milk_food", "efficiency", "min_profit", "max_profit", "round_food_inputs", "round_percent_inputs", "fixed",
                    "spare_labor_output"]
        if self.is_building(name):
            return ["efficiency", "spare_labor"]
        return ["food_out", "recipe", "recipe_fixed", "other", "other_percent", "efficiency", "min_profit", "max_profit", "fixed",
                "round_food_inputs", "round_percent_inputs"]

    def groups(self, settings_file):
        """Methods under the building that uses them, as the report shows them."""
        names = settings_file.names()
        owners_of = self.app.names.get("owners_of", {})
        defaults = [name for name in names if name.lower() == "general"]
        result, placed, by_owner = [(None, None, defaults)], set(defaults), {}
        for name in names:
            if name in owners_of:
                by_owner.setdefault((owners_of[name] or ["Shared methods"])[0], []).append(name)
        for owner, members in by_owner.items():
            head = owner if owner in names else None
            result.append((owner, head, members))
            placed.update(members + [head])
        rest = [name for name in names if name not in placed]
        if rest:
            result.append(("Other sections", None, rest))
        return result

    def describe(self, settings_file, name):
        if name.lower() == "general":
            return "Settings for every method."
        if self.is_building(name):
            return "Food conversion efficiency for this building's methods."
        owners = self.app.names.get("owners_of", {}).get(name)
        if owners:
            return "Used by " + ", ".join(owners) + "."
        if owners is None and self.app.names.get("methods"):
            return "Not found in the game files."
        return "Method."

    def default_chain(self, settings_file, name):
        """The sections a missing setting falls back to, nearest first."""
        if name.lower() == "general":
            return []
        owners = self.app.names.get("owners_of", {}).get(name, [])
        return [owner for owner in owners if settings_file.section(owner)] + ["general"]

    def section_choices(self, settings_file):
        return self.app.names.get("methods", []) + self.app.names.get("method_owners", [])

    def new_section_settings(self, name):
        if name in self.app.names.get("methods", []):
            return [("food_out", "1"), ("recipe", "None")]
        return [("efficiency", "100")]


class CreditFinancing:
    title = "Credit financing"
    purpose = "Financed copies of production methods."
    script = CREDIT_FINANCING
    fields = CREDIT_FIELDS
    files = [("Credit financing", HERE / "credit_financing" / "credit_financing_settings.txt", "credit")]
    none_turns_off = False
    actions = [
        ("Generate", [], None, "Write the copies of the listed buildings into the output folder. No mod file changes.", True),
        ("Generate All", ["--all"], None, "Write the copies of every building that has a financing slot now", False),
    ]
    console_hint = "Generate writes into tools/generators_from_game_data/generators/credit_financing/output.\n"
    names_from_loc = True  # load_names reads the English names into self.loc

    def __init__(self, app):
        self.app = app
        self.loc = Localization()
        try:
            game_folder = load_module(BUILDING_SETUP, "building_setup_for_credit_window").find_game_folder()
        except Exception:  # Icons then come from the mod only
            game_folder = None
        self.game_folder, self.icons = game_folder, NoIcons()

    def notice(self):
        return None

    def allowed(self, settings_file, name):
        return ["buildings"]

    def groups(self, settings_file):
        return [(None, None, settings_file.names())]

    def describe(self, settings_file, name):
        return "The buildings Generate writes copies for."

    def default_chain(self, settings_file, name):
        return []

    def section_choices(self, settings_file):
        return []

    def new_section_settings(self, name):
        return []


class UnitMaintenance:
    title = "Unit maintenance"
    purpose = "Goods, food, gold, manpower and sailors each unit type needs."
    script = UNIT_MAINTENANCE
    files = [("Units", HERE / "unit_maintenance" / "unit_settings.txt", "units"),
             ("Maintenance demands", HERE / "unit_maintenance" / "demand_settings.txt", "demands")]
    none_turns_off = False  # None and a missing setting both use the category's value
    actions = [
        ("Sync From Files", ["--import"], "Sync From Files replaces both settings files with the values in the game files now. "
         "Settings that differ from the game files are lost.\n\nContinue?", "Write the settings files from the game files as they are now", False),
        ("Restore Backup Data", "restore", None, "Restore a backup version, Apply always creates one before running", False),
    ]
    console_hint = ""
    names_from_loc = True  # load_names reads the English names into self.loc
    inherit_in_place = True  # A unit page shows every field, filled with its category's value until it sets its own
    show_file_label = False
    groups_start_open = False
    NOT_USED = "Not used"  # The sidebar group of demands that no unit type uses
    GLOBAL_TITLES = {"all_land_units": "All land units", "all_ships": "All ships"}
    # What each game define on the All land units and All ships pages does
    help = {
        "recruitment_per_upkeep": "Goods a land unit takes each month while it is recruited, as a multiple of its monthly maintenance goods. Includes provisions.",
        "base_regiment_price_scale": "Men per regiment price, in thousands.",
        "levy_maintenance_factor": "Share of maintenance that levies pay.",
        "max_food_consumption_penalty": "Cap on extra food eaten over the supply limit, as a share of normal food. 0 is no cap.",
        "mercenary_monthly_maintenance_multiplier": "Mercenary monthly fee, as a multiple of maintenance.",
        "mercenary_prisoner_monthly_maintenance_multiplier": "Monthly fee of mercenaries hired from prisoners, as a multiple of maintenance.",
        "base_scale_ship_double_per_age": "Ship price multiplier in the first age. It doubles each age.",
        "mothball_maintenance_factor": "Share of maintenance that mothballed ships pay.",
        "mothball_percent": "Share of crew that mothballed ships keep.",
    }

    def __init__(self, app):
        self.app, self.document = app, None
        self.module = load_module(UNIT_MAINTENANCE, "unit_maintenance_for_window")
        self.loc = Localization()
        english = HERE.parents[2] / "main_menu" / "localization" / "english"
        self.loc.new_names, self.loc.replace_names = english / "MnT_units_l_english.yml", english / "replace" / "MnT_units_l_english.yml"
        try:
            game_folder = load_module(BUILDING_SETUP, "building_setup_for_units_window").find_game_folder()
        except Exception:  # Icons then come from the mod only
            game_folder = None
        self.game_folder, self.icons = game_folder, NoIcons()
        self.plans, self.plan_problem = {}, None

    def load_data(self, names):
        names["unit_game"] = self.module.read_game(written=False)

    def categories(self):
        """{category: army or navy}, army first."""
        if getattr(self, "category_cache", (None,))[0] is not self.game:
            kinds = self.module.category_kinds(self.game)
            self.category_cache = (self.game, {name: kinds[name] for name in sorted(kinds, key=lambda name: (kinds[name] == "navy", name))})
        return self.category_cache[1]

    @property
    def game(self):
        return self.app.names.get("unit_game")

    @property
    def fields(self):
        return {"maintenance_demand": {"kind": "pick", "items": self.demand_items, "show": lambda name: self.label(name)[0],
                                       "title": "Maintenance demand", "prompt": "Choose the demand. The number is how many unit types use it now."},
                "soldier_salary": {"kind": "number", "scale": self.module.MEN_PER_STRENGTH,
                                   "show": lambda value: scaled_text(value, self.module.MEN_PER_STRENGTH)},
                "goods": {"kind": "map", "names": "goods", "new_value": "0.01",
                          "price": lambda good: self.game["prices_of_goods"].get(good) if self.game else None}}

    def demand_items(self):
        """(name and user count, demand) for the demand picker, sorted by name."""
        plan = self.plan() or {"units": {}}
        users = collections.Counter(item["demand"] for item in plan["units"].values())
        names = self.document.files[1][1].names()
        return sorted(((f"{self.label(name)[0]}   ({users[name]})", name) for name in names), key=lambda item: item[0].lower())

    # -------------------------------------------------------------- the plan behind the numbers

    def sections(self, settings_file, edits=None):
        """{section: {key: value}} of a settings file. edits = (section, {key: value}) puts the page's values in."""
        result = {section["name"]: {setting["key"]: settings_file.value(setting) for setting in section["settings"]}
                  for section in settings_file.sections}
        if edits and edits[0] in result:
            result[edits[0]].update(edits[1])
        return result

    def plan(self, units_edits=None, demand_edits=None):
        """The generator's plan for the settings in the window, or None with plan_problem set."""
        if not self.game or not self.document:
            self.plan_problem = "Reading the game files..."
            return None
        units_file, demands_file = self.document.files[0][1], self.document.files[1][1]
        key = (units_file.content(), demands_file.content(), repr(units_edits), repr(demand_edits))
        # A page asks for the plan with and without its edits, so the last few plans stay
        if key not in self.plans:
            if len(self.plans) >= 4:
                self.plans.pop(next(iter(self.plans)))
            try:
                self.plans[key] = (self.module.plan(self.game, self.sections(units_file, units_edits),
                                                    self.sections(demands_file, demand_edits)), None)
            except Exception as problem:  # The page shows why there are no numbers
                self.plans[key] = (None, str(problem))
        plan, self.plan_problem = self.plans[key]
        return plan

    def main_category(self, demand):
        """The category whose unit types use the demand most, or None."""
        plan = self.plan()
        if plan is None:
            return None
        if getattr(self, "main_key", None) is not plan:
            users = {}
            for item in plan["units"].values():
                users.setdefault(item["demand"], collections.Counter())[item["category"]] += 1
            self.main_key, self.main_categories = plan, {name: counter.most_common(1)[0][0] for name, counter in users.items()}
        return self.main_categories.get(demand)

    def kind(self, settings_file, name):
        """global, category, unit, demand or other."""
        game = self.game or {}
        if settings_file.kind == "demands":
            return "demand"
        if name in self.GLOBAL_TITLES:
            return "global"
        if name in (self.categories() if game else ()) or (not game and name.startswith(("army_", "navy_"))):
            return "category"
        return "unit" if not game or name in game["units"] else "other"

    def is_army(self, settings_file, name):
        game = self.game
        if not game:
            return True
        if settings_file.kind == "demands":
            plan = self.plan()
            users = [item for item in (plan or {}).get("units", {}).values() if item["demand"] == name]
            return not users or any(item["army"] for item in users)
        if name in game["units"]:
            return game["units"][name]["army"]
        if name in self.GLOBAL_TITLES:
            return name == "all_land_units"
        return self.categories().get(name, "army") == "army"

    # -------------------------------------------------------------- the sidebar and the page

    def is_fixed_section(self, settings_file, name):
        return self.kind(settings_file, name) in ("category", "global")

    FIELD_ICONS = {"maintenance_demand": "icons/unit_types/maintenance.dds", "manpower_maintenance": "icons/resources/manpower.dds",
                   "sailor_maintenance": "icons/resources/sailors.dds", "soldier_salary": "icons/resources/gold.dds",
                   "sailor_salary": "icons/resources/gold.dds", "food_per_strength": "icons/unit_types/food_consumption_per_strength.dds"}

    def field_icon(self, key, size=16):
        return self.icons.get(self.FIELD_ICONS[key], size) if key in self.FIELD_ICONS else None

    def category_icon(self, category, size=16):
        return self.icons.get(f"icons/unit_category/{category}.dds", size)

    def label(self, name, size=16):
        """A category shows its icon, a unit type its category's icon, and a demand the icon of the category that uses it most."""
        if name in self.GLOBAL_TITLES:
            return self.GLOBAL_TITLES[name], self.icons.get("icons/unit_types/maintenance.dds", size)
        text = self.loc.name(name)
        if text:
            # The game's name commands, such as [ShowShortAgeNameWithNoTooltip('age_1_traditions')], show the named key's name
            text = re.sub(r"\[Show\w*NameWithNoTooltip\('(\w+)'\)\]", lambda match: self.loc.name(match[1]) or match[1], text)
            # A $key$ shows that key's name
            text = re.sub(r"\$(\w+)\$", lambda match: self.loc.name(match[1]) or match[0], text)
        text = text if text and "$" not in text and "[" not in text else name
        if not self.game:
            return text, None
        units = self.game["units"]
        if name in units:
            return text, self.category_icon(units[name]["category"], size)
        if name in self.categories():
            return text, self.category_icon(name, size)
        category = self.main_category(name)
        return text, self.category_icon(category, size) if category else None

    def group_members(self, settings_file):
        """{category section: its unit type sections}."""
        if settings_file.kind != "units" or not self.game:
            return {}
        names = tuple(settings_file.names())
        if getattr(self, "members_key", None) != (id(self.game), names):
            members = {category: [] for category in self.categories() if category in names}
            for name in names:
                category = self.game["units"].get(name, {}).get("category")
                if category in members:
                    members[category].append(name)
            self.members_key, self.members = (id(self.game), names), members
        return self.members

    def groups(self, settings_file):
        names = settings_file.names()
        if settings_file.kind == "demands":
            # Each demand goes under the category that uses it most
            if self.plan() is None:
                return [(None, None, names)]
            by_category = {}
            for name in names:
                by_category.setdefault(self.main_category(name) or self.NOT_USED, []).append(name)
            order = [category for category in self.categories() if category in by_category]
            return [(category, None, by_category[category]) for category in order + ([self.NOT_USED] if self.NOT_USED in by_category else [])]
        groups = self.group_members(settings_file)
        globals_ = [name for name in self.GLOBAL_TITLES if name in names]
        placed = set(groups) | {name for members in groups.values() for name in members} | set(globals_)
        result = ([(None, None, globals_)] if globals_ else []) + [(self.label(category)[0], category, members) for category, members in groups.items()]
        rest = [name for name in names if name not in placed]
        return result + ([(None, None, rest)] if rest else [])

    def allowed(self, settings_file, name):
        if self.kind(settings_file, name) == "global":
            return list(self.module.GLOBAL_SECTIONS[name])
        kind = "army" if self.is_army(settings_file, name) else "navy"
        return (self.module.DEMAND_SETTINGS if settings_file.kind == "demands" else self.module.UNIT_SETTINGS)[kind]

    def default_chain(self, settings_file, name):
        if self.kind(settings_file, name) != "unit" or not self.game:
            return []
        return [self.game["units"][name]["category"]]

    def describe(self, settings_file, name):
        return "" if self.kind(settings_file, name) in ("demand", "unit", "category", "global") else "Not a unit type or category in the game."

    def section_choices(self, settings_file):
        if settings_file.kind != "units" or not self.game:
            return []
        return sorted(self.game["units"]) + sorted(self.categories())

    def new_section_settings(self, name):
        return [("goods", "None")] if self.game and name not in self.game["units"] else []

    def notice(self):
        return None

    def count(self, settings_file, name):
        plan = self.plan()
        if not plan:
            return ""
        kind = self.kind(settings_file, name)
        if kind == "demand":
            return str(sum(item["demand"] == name for item in plan["units"].values()))
        if kind == "category":
            return str(len(plan["categories"][name]["units"])) if name in plan["categories"] else ""
        item = plan["units"].get(name)
        if not item:
            return ""
        return short_number(item["value"] + item["salary"]) if item["army"] else short_number(item["game_gold"])

    def count_icon(self, settings_file, name):
        """Gold right of a unit type's cost."""
        return self.icons.get("icons/resources/gold.dds", 14) if self.kind(settings_file, name) == "unit" else None

    def count_hint(self, settings_file, name):
        kind = self.kind(settings_file, name)
        return {"demand": "unit types that use it", "category": "unit types",
                "unit": "base cost in gold a month, per 1,000 men for land units"}.get(kind, "")

    def file_count(self, settings_file):
        return ""

    def cost(self, item):
        """A unit's gold a month: per 1,000 men for land units, per ship for ships."""
        return item["value"] + item["salary"] if item["army"] else item["game_gold"]

    def summary(self, settings_file, name, edits):
        """The lines at the top of the page. A line is (text, style, icon, hint), ("grid", rows, style) with cells
        (text, icon) or (text, icon, command) and a bold last row when total is true, or ("button", text, command).
        A grid line is ("grid", rows, style, total). ("below", line) puts a line under the settings.
        ("field", text, icon, value, change, unit) is a number field. ("row", [(text, icon right of it)], style) is one line. A cell or field with a change dict
        {"group", "scale", "set"} is a field: fields of one group show base × scale, and Enter calls set(base)."""
        kind = self.kind(settings_file, name)
        if kind == "global":
            return []
        plan = self.plan(edits if settings_file.kind == "units" else None, edits if settings_file.kind == "demands" else None)
        if plan is None:
            return [(self.plan_problem, "Warn.TLabel" if self.game else "Help.TLabel")]
        lines, icon, prices = [], self.icons.get, self.game["prices_of_goods"]
        coin = icon("icons/resources/gold.dds", 14)  # Right of every cost
        gold, food = icon("icons/resources/gold.dds", 16), icon("icons/unit_types/food_consumption_per_strength.dds", 16)

        def demand_goods(demand):
            goods = dict(plan["demands"][demand]["goods"])
            if plan["provisions"].get(demand):
                goods[self.module.PROVISIONS] = plan["provisions"][demand]
            return goods

        # Provisions per daily food: the food field and the provisions row change each other
        per_food = self.module.DAYS_PER_MONTH / self.game["food_per_provisions"] if self.game.get("food_per_provisions") else None

        def food_field(demand, army):
            provisions = plan["provisions"].get(demand)
            if not provisions or not per_food:
                return None
            change = {"group": self.module.PROVISIONS, "scale": 1 / per_food,
                      "set": lambda amount: self.document.change_good(demand, self.module.PROVISIONS, amount)}
            per = " (per 1k)" if army else " (per ship)"
            return ("field", f"Daily food consumption{per}", food, short_number(provisions / per_food), change, "")

        def goods_table(demand, army, salary=0):
            """Each good of the demand with its amount and default price. Land demands also show the gold and the total.
            Ship gold does not come from the goods, so ship demands show no gold."""
            per = " (per 1k)" if army else " (per ship)"
            rows = [[("Good", None), (f"Demand{per}", None), ("Default price", None)] + ([(f"Gold{per}", None)] if army else [])]
            total = 0
            for good, amount in demand_goods(demand).items():
                price = prices.get(good, 0)
                total += amount * price
                # The amount and gold cells are fields. A change to one changes the other, and Enter writes it to the demand.
                change = {"group": good, "scale": 1, "set": lambda amount, good=good: self.document.change_good(demand, good, amount)}
                rows.append([(self.loc.name(good) or good, self.icons.good(good, 16)),
                             (short_number(amount), None, None, change), (short_number(price), None, None, None, coin)] +
                            ([(short_number(amount * price), None, None, dict(change, scale=price, icon=coin))] if army and price else
                             [("", None)] if army else []))
            if army and salary:
                rows.append([("Soldier salary", gold), ("", None), ("", None), (short_number(salary), None, None, None, coin)])
                total += salary
            if army:
                rows.append([("Total", None), ("", None), ("", None), (short_number(total), None, None, None, coin)])
            return ("grid", rows, "TLabel", army)

        if kind == "demand":
            users = sorted((unit for unit, item in plan["units"].items() if item["demand"] == name), key=lambda unit: self.label(unit)[0])
            below = [("button", "+ Add unit types", lambda: self.document.add_unit_types(name))]
            if users:
                before = self.plan() or plan
                changed = any(abs(self.cost(before["units"][unit]) - self.cost(plan["units"][unit])) > 1e-9 for unit in users)
                per = " (per 1k)" if any(plan["units"][unit]["army"] for unit in users) else " (per ship)"
                rows = [[("Unit type", None), ("Category", None), (f"Cost{per}", None)] + ([("New cost", None), ("Change", None)] if changed else [])]
                for unit in users:
                    old, new = self.cost(before["units"][unit]), self.cost(plan["units"][unit])
                    category = plan["units"][unit]["category"]
                    row = [(self.label(unit)[0], None, lambda unit=unit: self.document.open_unit(unit)),
                           (self.label(category)[0], self.category_icon(category)), (short_number(old), None, None, None, coin)]
                    if changed:
                        row += [(short_number(new), None, None, None, coin),
                                ((("+" if new > old else "") + short_number(new - old), None, None, None, coin) if new != old else ("", None))]
                    rows.append(row)
                below.append(("grid", rows, "TLabel", False))
            else:
                below.append(("No unit type uses this demand.", "Muted.TLabel"))
            lines += [("below", line) for line in below]
        elif kind == "category":
            army = plan["categories"][name]["kind"] == "army"
            demand = (edits[1].get("maintenance_demand") if edits and edits[0] == name else None) or \
                self.sections(settings_file).get(name, {}).get("maintenance_demand")
            if demand in plan["demands"]:
                lines += [line for line in (goods_table(demand, army), food_field(demand, army)) if line]
            if not army:
                # Each unit type's cost after the game's age multiplier
                members = sorted(plan["categories"][name]["units"], key=lambda unit: (plan["units"][unit]["age_factor"], self.label(unit)[0]))
                rows = [[("Unit type", None), ("Age", None), ("Multiplier", None), ("Cost (per ship)", None)]]
                for unit in members:
                    item = plan["units"][unit]
                    rows.append([(self.label(unit)[0], None, lambda unit=unit: self.document.open_unit(unit)),
                                 (self.loc.name(item["age"] or "") or "First", None), (f"× {item['age_factor']}", None),
                                 (short_number(item["game_gold"]), None, None, None, coin)])
                lines.append(("below", ("grid", rows, "TLabel", False)))
        elif kind == "unit" and name in plan["units"]:
            item = plan["units"][name]
            lines.append(goods_table(item["demand"], item["army"], item["salary"] if item["army"] else 0))
            if food_field(item["demand"], item["army"]):
                lines.append(food_field(item["demand"], item["army"]))
            if not item["army"]:
                parts = [("Cost (per ship)", None), (short_number(item["game_gold"]), coin), ("= price", None),
                         (short_number(item["gold"] or 0), coin), (f"× {item['age_factor']} for the {self.loc.name(item['age'] or '') or 'first'} age", None)]
                if item["salary"]:
                    parts += [(", salary", None), (short_number(item["salary"]), coin), ("included", None)]
                lines.append(("row", parts, "TLabel"))
                lines.append((f"Crew {item['crew']} sailors.", "Muted.TLabel", icon("icons/unit_types/crew_size.dds", 16)))
        return lines


TOOLS = {"provisions": ProvisionsMethods, "buildings": BuildingSetup, "units": UnitMaintenance, "credit": CreditFinancing}
