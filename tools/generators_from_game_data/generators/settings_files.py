"""
Settings files, game names and paths that the generators window and the command line share.

Nothing here needs a window, so generators.py can use it on a computer without tkinter.
"""

import difflib
import importlib.util
import os
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
MOD_ROOT = HERE.parents[2]
BUILDING_SETUP = HERE / "building_setup" / "building_setup.py"
PROVISIONS = HERE / "provisions_methods" / "provisions_methods.py"
UNIT_MAINTENANCE = HERE / "unit_maintenance" / "unit_maintenance.py"
CREDIT_FINANCING = HERE / "credit_financing" / "credit_financing.py"
DEFAULT_SECTIONS = ("general", "all buildings", "all rgo buildings")
POP_PAGE = "pop demands"  # The Pop Demands page, and its section in the settings
POP_ORDER = ("nobles", "clergy", "burghers", "soldiers", "laborers", "peasants", "slaves", "tribesmen")
DUMP_ON = re.compile(r"limit\s*=\s*\{\s*always\s*=\s*yes\s*\}")
LOC_LINE = re.compile(r'^(\s+)([\w.\-]+)(:\d*)\s*"(.*)"(.*)$')


def script_environment():
    """Generator runs print UTF-8, such as the arrows in their change tables, whatever the Windows code page is."""
    return dict(os.environ, FORCE_COLOR="1", MNT_GENERATORS_WINDOW="1", PYTHONIOENCODING="utf-8", PYTHONUTF8="1")


def python_for_scripts():
    """The console Python next to the windowed one (pythonw.exe, or pythonw3.12.exe from the Store),
    so the scripts' output can be read."""
    executable = Path(sys.executable)
    console = executable.with_name(re.sub(r"^pythonw", "python", executable.name, flags=re.IGNORECASE))
    return str(console if console.exists() else executable)


# ------------------------------------------------------------------ what each setting is

# The window shows these instead of the longer notes in the settings files
HELP = {
    "report_building_types": "Building types the data dump reports.",
    "pop_types_counted_for_levels": "Pop types that count toward levels.",
    "respect_technology": "Skip building types the owner cannot build yet.",
    "place_secondary_rgos": "Also place secondary RGO buildings.",
    "max_secondary_rgos_per_location": "Most secondary RGO building types in one location.",
    "place": "No: this building type is not placed.",
    "place_as_secondary": "This building type can be a secondary RGO.",
    "secondary_rgo_priority": "Higher wins ties between secondary RGO building types.",
    "main_rgo_multiplier": "Multiplies the level of the location's main RGO building.",
    "destroy_vanilla_building_levels_before_counting": "Remove this building type's vanilla levels first.",
    "thousand_pops_per_level": "One level per this many thousand counted pops. 20 means one level per 20,000.",
    "development_per_level": "One level per this much development.",
    "additive_multiplier_per_development": "Added per development. 0.02 at 20 development gives 1.4x.",
    "additive_multiplier_per_population": "Added per thousand pops. 0.01 at 20,000 pops gives 1.2x.",
    "lake_multiplier": "Multiplier next to a lake.",
    "coastal_multiplier": "Multiplier on the coast.",
    "river_multiplier": "Multiplier by river size. Unlisted sizes count as 1.",
    "location_rank_multiplier": "Multiplier by location rank. Unlisted ranks count as 1.",
    "topography_multiplier": "Multiplier by topography. Unlisted topography counts as 1.",
    "vegetation_multiplier": "Multiplier by vegetation. Unlisted vegetation counts as 1.",
    "climate_multiplier": "Multiplier by climate. Unlisted climates count as 1.",
    "final_level_multiplier": "Multiplies the final level.",
    "round_levels": "How levels round.",
    "percentage_of_building_max_level": "Level cap, as a percent of the building type's max level.",
    "fixed_level": "Levels by location rank, or one level everywhere. Final: it is the level. Added to base: it is "
                   "added to the base level, before the multipliers. Minimum: the level is at least this.",
    "level_floor": "The lowest level, after every other setting.",
    "level_ceiling": "The highest level, after every other setting.",
    "max_level_from_rgo_levels": "Max level from the levels of these RGO buildings in the location at the start.",
    "max_level_base": "Max level before the RGO levels add theirs.",
    "max_level_per_rgo_level": "Max levels each RGO building level adds.",
    "place_only_with_raw_material": "Placed only where the location's raw material is one of these goods.",
    "place_only_with_vegetation": "Placed only where the location has one of these vegetation types.",
    "shares_max_level_with": "Levels of these building types in the location count against this one's max level.",
    "distribution_group": "Building types that share this level.",
    "food_per_unit": "Food in one unit of each good.",
    "milk_food": "Food in one unit of each milk type. Recipes use milk as an input with no good and no cost.",
    "efficiency": "Output food as a percent of input food. 100 when not set anywhere.",
    "other_percent": "Extra inputs as a percent of the provisions made.",
    "min_profit": "Flag methods below this profit.",
    "round_food_inputs": "Round food inputs to this many decimal places.",
    "round_percent_inputs": "Round percentage inputs to this many decimal places.",
    "fixed": "Which side stays when food values change. Output when not set. Each method can switch it.",
    "max_profit": "Flag methods above this profit. Also sets debug_max_profit.",
    "food_out": "Food made per level. 10 food is 1 provisions or 1 packaged provisions.",
    "recipe": "Each good's percent of the input food. Must total 100.",
    "recipe_fixed": "Food goods at a flat amount. The recipe percents divide the food left.",
    "other": "Extra inputs in flat amounts.",
    "buildings": "Building types that get Financed copies of their production methods.",
}

YES_NO = {"kind": "choice", "choices": ["yes", "no"]}
BUILDING_FIELDS = {
    "report_building_types": {"kind": "list", "names": "buildings"},
    "max_level_from_rgo_levels": {"kind": "list", "names": "buildings"},
    "place_only_with_raw_material": {"kind": "list", "names": "goods"},
    "place_only_with_vegetation": {"kind": "list", "names": "vegetation"},
    "shares_max_level_with": {"kind": "list", "names": "buildings"},
    "pop_types_counted_for_levels": {"kind": "list", "names": "pop_types"},
    "respect_technology": YES_NO,
    "place_secondary_rgos": YES_NO,
    "place": YES_NO,
    "place_as_secondary": YES_NO,
    "destroy_vanilla_building_levels_before_counting": YES_NO,
    "round_levels": {"kind": "choice", "choices": ["up", "down", "nearest"]},
    "river_multiplier": {"kind": "map", "names": "river"},
    "location_rank_multiplier": {"kind": "map", "names": "location_rank"},
    "topography_multiplier": {"kind": "map", "names": "topography"},
    "vegetation_multiplier": {"kind": "map", "names": "vegetation"},
    "climate_multiplier": {"kind": "map", "names": "climate"},
    "fixed_level": {"kind": "number_or_map", "names": "location_rank"},
    "distribution_group": {"kind": "list", "names": "buildings"},
}
CREDIT_FIELDS = {"buildings": {"kind": "list", "names": "buildings"}}
PROVISIONS_FIELDS = {
    "food_per_unit": {"kind": "map", "names": "goods", "new_value": "10"},
    "milk_food": {"kind": "map", "names": "goods", "new_value": "5"},
    "efficiency": {"kind": "number"},
    "min_profit": {"kind": "profit"},
    "max_profit": {"kind": "profit"},
    "round_food_inputs": {"kind": "choice", "choices": ["0", "1", "2", "3", "4", "5"]},
    "round_percent_inputs": {"kind": "choice", "choices": ["0", "1", "2", "3", "4", "5"]},
    "fixed": {"kind": "choice", "choices": ["output", "inputs"]},
    "food_out": {"kind": "number"},
    "recipe": {"kind": "map", "names": "recipe", "new_value": "rest", "total": True},
    "recipe_fixed": {"kind": "map", "names": "recipe", "new_value": "10"},
    "other": {"kind": "map", "names": "goods", "new_value": "0.001"},
    "other_percent": {"kind": "map", "names": "goods", "new_value": "1"},
}


def mod_script_files():
    """The mod's script files, to find what else names a production method."""
    for folder in ("in_game", "main_menu"):
        yield from (MOD_ROOT / folder).rglob("*.txt")


def load_module(path, name):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def load_names(tool=None):
    """Every name the dropdowns offer, read from the game and mod files. Returns (names, problems)."""
    names, problems = {}, []

    def step(label, work):
        try:
            work()
        except BaseException as error:  # One missing source must not stop the others
            problems.append(f"Could not read {label}: {error}")

    building_setup = load_module(BUILDING_SETUP, "building_setup_for_window")
    game = []
    step("the game folder", lambda: game.append(building_setup.find_game_folder()))
    if game:
        def facts():
            for fact, folder in building_setup.FACT_FOLDERS.items():
                names[fact] = building_setup.read_definition_keys(game[0], folder)
            names["pop_types"] = ["all"] + building_setup.read_definition_keys(game[0], "pop_types")

        def buildings():
            every = sorted(building_setup.read_building_max_levels(game[0]))
            names["buildings"] = every
            names["rgo_buildings"] = [name for name in every if name.startswith(building_setup.RGO_PREFIX)]
            names["other_buildings"] = [name for name in every if not name.startswith(building_setup.RGO_PREFIX)]
        step("the location facts", facts)
        step("the building types", buildings)
        if getattr(tool, "names_from_loc", False):
            step("the English names", lambda: tool.loc.load(game[0]))
    if hasattr(tool, "load_data"):
        step("the unit data", lambda: tool.load_data(names))
    names["river"] = list(building_setup.RIVER_SIZES)

    def provisions():
        module = load_module(PROVISIONS, "provisions_methods_for_window")
        goods, _, _, _, methods = module.read_game()
        names["goods"] = sorted(goods)
        names["recipe"] = [module.MILK] + sorted(goods)
        names["methods"] = sorted(methods)
        names["owners_of"] = {name: method["owners"] for name, method in methods.items()}
        names["method_owners"] = sorted({owner for method in methods.values() for owner in method["owners"]})
        values = module.read_script_values()
        names["profit"] = sorted(name for name in values if re.search("profit|margin", name)) or sorted(values)
        names["profit_values"] = values
    step("the provisions methods", provisions)
    return names, problems


# ------------------------------------------------------------------ settings files

NOTE = re.compile(r"(^|\s)#")  # A note starts at a # at the start of a line or after a space, as in the generators


def split_note(line):
    match = NOTE.search(line)
    if not match:
        return line, ""
    return line[:match.end() - 1], line[match.end() - 1:]


class SettingsFile:
    """A settings file as lines. Sections and settings point at line numbers, so edits keep the layout."""

    def __init__(self, path, kind):
        self.path, self.kind = path, kind
        self.load()

    def load(self):
        raw = self.path.read_bytes()
        self.bom = raw.startswith(b"\xef\xbb\xbf")
        self.lines = raw.decode("utf-8-sig").split("\n")
        self.dirty = False
        self.parse()

    def content(self):
        """The bytes save writes."""
        return (b"\xef\xbb\xbf" if self.bom else b"") + "\n".join(self.lines).encode("utf-8")

    def save(self):
        self.path.write_text("\n".join(self.lines), encoding="utf-8-sig" if self.bom else "utf-8", newline="\n")
        self.dirty = False

    def parse(self):
        self.sections, current, notes, index = [], None, [], 0
        while index < len(self.lines):
            code, note = split_note(self.lines[index])
            text = code.strip()
            if not text:
                notes = notes + [note.lstrip("#").strip()] if note.strip() else []
                index += 1
                continue
            if text.startswith("[") and text.endswith("]"):
                current = {"name": text[1:-1].strip(), "header": index, "notes": notes, "settings": []}
                self.sections.append(current)
                notes, index = [], index + 1
                continue
            key, equals, value = text.partition("=")
            if equals and current is not None:
                value, end = value.strip(), index
                closer = {"{": "}", "[": "]"}.get(split_fixed_level(value)[1][:1])
                if closer and not value.endswith(closer):
                    end = index + 1
                    while end < len(self.lines) - 1 and not split_note(self.lines[end])[0].strip().endswith(closer):
                        end += 1
                current["settings"].append({"key": key.strip().lower(), "start": index, "end": end,
                                            "note": note.lstrip("#").strip()})
                index = end + 1
            else:
                index += 1
            notes = []
        self.help = {}
        for section in self.sections:
            for setting in section["settings"]:
                if setting["note"] and setting["key"] not in self.help:
                    self.help[setting["key"]] = setting["note"]

    def names(self):
        return [section["name"] for section in self.sections]

    def section(self, name):
        return next((section for section in self.sections if section["name"] == name), None)

    def value(self, setting):
        """The value without notes. A list over several lines keeps its line breaks."""
        codes = [split_note(line)[0].rstrip() for line in self.lines[setting["start"]:setting["end"] + 1]]
        codes[0] = codes[0].partition("=")[2]
        return "\n".join(codes).strip()

    def set_value(self, setting, value):
        """Rewrites one setting. The note on its first line stays, in its column when the value fits before it."""
        first = self.lines[setting["start"]]
        code, note = split_note(first)
        prefix = re.match(r"^\s*[^=]*=\s*", first).group(0)
        new = (prefix + value.strip()).split("\n")
        if note:
            new[0] = (new[0].ljust(len(code)) if len(new[0]) < len(code) else new[0] + " ") + note
        self.lines[setting["start"]:setting["end"] + 1] = new

    def add_setting(self, section, key, value):
        settings = section["settings"]
        at = settings[-1]["end"] + 1 if settings else section["header"] + 1
        self.lines[at:at] = f"{key} = {value}".split("\n")
        self.parse()

    def remove_setting(self, setting):
        del self.lines[setting["start"]:setting["end"] + 1]
        self.parse()

    def add_section(self, name, settings):
        while self.lines and self.lines[-1] == "":
            self.lines.pop()
        self.lines += ["", "", f"[{name}]"] + [f"{key} = {value}" for key, value in settings] + [""]
        self.parse()

    def remove_section(self, section):
        start = section["header"] - len(section["notes"])
        end = section["settings"][-1]["end"] + 1 if section["settings"] else section["header"] + 1
        while end < len(self.lines) and self.lines[end].strip() == "":
            end += 1
        del self.lines[start:end]
        self.parse()


def parse_map(text):
    """{ "a": 1, "b": 2 } as [(a, 1), (b, 2)]. [] for None, and None when the text is not a map."""
    text = text.strip()
    if text.lower() in ("", "none"):
        return []
    if not (text.startswith("{") and text.endswith("}")):
        return None
    rows = []
    for part in text[1:-1].replace("\n", ",").split(","):
        if part.strip():
            name, colon, value = part.partition(":")
            if not colon:
                return None
            rows.append((name.strip().strip("\"'"), value.strip()))
    return rows


def parse_list(text):
    text = text.strip()
    if text.lower() in ("", "none"):
        return []
    if not (text.startswith("[") and text.endswith("]")):
        return None
    return [name.strip().strip("\"'") for name in text[1:-1].replace("\n", ",").split(",") if name.strip().strip("\"'")]


def map_text(rows, multiline=False):
    """One line when it is short, unless the value was written over several lines before."""
    if not rows:
        return "None"
    one_line = "{ " + ", ".join(f'"{name}": {value}' for name, value in rows) + " }"
    if len(one_line) <= 100 and not multiline:
        return one_line
    return "{\n" + "".join(f'    "{name}": {value},\n' for name, value in rows) + "}"


def list_text(names, multiline=False):
    if not names:
        return "None"
    one_line = "[ " + ", ".join(f'"{name}"' for name in names) + " ]"
    if len(one_line) <= 100 and not multiline:
        return one_line
    return "[\n" + "".join(f'    "{name}",\n' for name in names) + "]"


def short_name(name):
    """The sidebar drops the prefix every RGO building shares."""
    return name[len("RGO_building_"):] if name.startswith("RGO_building_") else name


TITLES = {"efficiency": "Food conversion efficiency", "fixed": "Fixed Inputs/Outputs", "food_per_strength": "Daily Food Consumption (per 1k)",
          "manpower_maintenance": "Manpower maintenance (per 1k)", "soldier_salary": "Soldier salary (per 1k)",
          "recruitment_per_upkeep": "Recruitment goods (x upkeep)",
          "base_regiment_price_scale": "Regiment price scale", "levy_maintenance_factor": "Levy maintenance",
          "max_food_consumption_penalty": "Food penalty cap", "mercenary_monthly_maintenance_multiplier": "Mercenary fee",
          "mercenary_prisoner_monthly_maintenance_multiplier": "Prisoner mercenary fee",
          "base_scale_ship_double_per_age": "Ship price age scale", "mothball_maintenance_factor": "Mothball maintenance",
          "mothball_percent": "Mothball crew"}


def setting_title(key):
    if key in TITLES:
        return TITLES[key]
    title = key.replace("_", " ").capitalize()
    return re.sub(r"\brgo(s?)\b", lambda match: "RGO" + match.group(1), title)


def split_fixed_level(text):
    """(use, levels) of a fixed_level value such as base { "town": 1 }. No word before the levels means final."""
    text = text.strip()
    match = re.match(r"(final|base|minimum)\s+", text, re.I)
    return (match[1].lower(), text[match.end():].strip()) if match else ("final", text)


# ------------------------------------------------------------------ numbers and names

def number_text(value):
    return f"{value:.5f}".rstrip("0").rstrip(".") if value is not None else ""


def short_number(value):
    return number_text(round(value, 3)) or "0"


def scaled_text(value, scale):
    """A number setting times scale, for a field that shows another unit than the file, such as per 1,000 men."""
    try:
        return f"{round(float(value) * scale, 9):.9f}".rstrip("0").rstrip(".")
    except ValueError:
        return value


def profit_number(text, values):
    """A profit setting as a percent: a number is a percent already, a script value name is looked up.
    Empty when it cannot be read."""
    text = (text or "").strip()
    if re.fullmatch(r"-?([0-9]+\.?[0-9]*|\.[0-9]+)%?", text):
        return f"{float(text.rstrip('%')):g}%"
    if text in values:
        return f"{values[text] * 100:g}%"
    return ""


def milk_source(good):
    """The herd behind a milk type: "camels" for "milk_camels". None for anything else."""
    return good[len("milk_"):] if good.startswith("milk_") else None


# Name lists whose keys have English names in the game files
LOC_NAMES = {"climate", "topography", "vegetation", "location_rank", "pop_types", "buildings", "rgo_buildings", "other_buildings"}
BUILDING_NAMES = {"buildings", "rgo_buildings", "other_buildings"}


def shown_name(tool, names, key):
    """The English name of a key from a name list, or the key when the game has none."""
    loc = getattr(tool, "loc", None)
    return (loc.name(key) if loc and names in LOC_NAMES else None) or key


def diff_lines(old, new, context=2):
    """Unified diff lines. Blank lines and braces repeat often, so autojunk stays off or whole blocks show as changed."""
    lines = []
    for group in difflib.SequenceMatcher(None, old, new, autojunk=False).get_grouped_opcodes(context):
        first, last = group[0], group[-1]
        lines.append(f"@@ -{first[1] + 1},{last[2] - first[1]} +{first[3] + 1},{last[4] - first[3]} @@")
        for tag, old_start, old_end, new_start, new_end in group:
            if tag == "equal":
                lines += [" " + line for line in old[old_start:old_end]]
                continue
            lines += ["-" + line for line in old[old_start:old_end]]
            lines += ["+" + line for line in new[new_start:new_end]]
    return lines


class Localization:
    """English names from the game and the mod. A name the mod defines can be edited in its own file."""

    # A name that nothing defines yet is added at the end of this file
    NEW_NAMES = HERE.parents[2] / "main_menu" / "localization" / "english" / "MnT_provisions_buildings_l_english.yml"

    def __init__(self):
        # renames: {old key: new key}. Apply writes the new key on the old key's line and its _desc line.
        self.names, self.where, self.pending, self.renames = {}, {}, {}, {}
        # A tool can set its own files. replace_names takes edits of names that only the game defines.
        self.vanilla, self.new_names, self.replace_names = set(), self.NEW_NAMES, None

    def load(self, game_folder):
        names, where, vanilla = {}, {}, set()
        roots = [(Path(game_folder) / "main_menu" / "localization" / "english", False)] if game_folder else []
        # Each DLC has its own localization folder
        roots += [(path, False) for path in sorted(Path(game_folder).glob("dlc/*/main_menu/localization/english"))] if game_folder else []
        roots.append((HERE.parents[2] / "main_menu" / "localization" / "english", True))
        for root, in_mod in roots:
            if not root.is_dir():
                continue
            # Files in replace/ win over the others
            for path in sorted(root.rglob("*.yml"), key=lambda path: ("replace" in path.relative_to(root).parts, str(path))):
                try:
                    lines = path.read_text(encoding="utf-8-sig", errors="replace").split("\n")
                except OSError:
                    continue
                for index, line in enumerate(lines):
                    match = LOC_LINE.match(line)
                    if match:
                        names[match[2]] = match[4]
                        if not in_mod:
                            vanilla.add(match[2])
                        if in_mod:
                            where[match[2]] = (path, index)
                        else:
                            where.pop(match[2], None)
        self.names, self.where, self.vanilla = names, where, vanilla

    def name(self, key):
        return self.pending.get(key, self.names.get(key))

    def editable(self, key):
        return key in self.where

    def writable(self, key):
        """True when Apply can write the name: a mod name, a new name, or a game name through replace_names."""
        return self.editable(key) or self.addable(key) or bool(self.replace_names and key in self.vanilla)

    def addable(self, key):
        """True when no file defines the name, so Apply can add it to NEW_NAMES."""
        return key not in self.names

    def set(self, key, text):
        text = text.replace("\n", " ").replace('"', "'")
        if text == self.names.get(key):
            self.pending.pop(key, None)
        else:
            self.pending[key] = text

    def new_lines(self):
        """({path: (bom, lines)}, {new key: (path, index)}) with the pending names put in. Writes nothing."""
        by_file, files, placed = {}, {}, {}
        for key, text in self.pending.items():
            new_file = self.replace_names if self.replace_names and key in self.vanilla else self.new_names
            path, index = self.where.get(key, (new_file, None))
            by_file.setdefault(path, []).append((index, key, text))
        for old in self.renames:
            for key in (old, old + "_desc"):
                if key in self.where and key not in self.pending:
                    path, index = self.where[key]
                    by_file.setdefault(path, []).append((index, key, None))
        for path, edits in by_file.items():
            raw = path.read_bytes() if path.is_file() else b"\xef\xbb\xbfl_english:\n"
            lines = raw.decode("utf-8-sig").split("\n")
            cr = "\r" if lines[0].endswith("\r") else ""
            for index, key, text in edits:
                written = self.renamed_key(key)
                if index is None:
                    if lines[-1].strip():
                        lines.append("")
                    lines[-1:-1] = [f' {written}: "{text}"{cr}']
                    placed[written] = (path, len(lines) - 2)
                    continue
                match = LOC_LINE.match(lines[index]) if index < len(lines) else None
                if match and match[2] == key:
                    text = match[4] if text is None else text
                    lines[index] = f'{match[1]}{written}{match[3]} "{text}"{match[5]}'
            files[path] = (raw.startswith(b"\xef\xbb\xbf"), lines)
        return files, placed

    def renamed_key(self, key):
        """The key Apply writes: the new key for a renamed production method or its _desc."""
        for old, new in self.renames.items():
            if key in (old, old + "_desc"):
                return new + key[len(old):]
        return key

    def save(self, write=None):
        """Writes the pending names. write takes {path: bytes} in place of a plain write, such as a write with a backup."""
        files, placed = self.new_lines()
        contents = {path: (b"\xef\xbb\xbf" if bom else b"") + "\n".join(lines).encode("utf-8") for path, (bom, lines) in files.items()}
        if write and contents:
            write(contents)
        for path, content in ({} if write else contents).items():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(content)
        self.where.update(placed)
        self.names.update(self.pending)
        for key in list(self.where) + list(self.names):
            written = self.renamed_key(key)
            if written != key:
                if key in self.where:
                    self.where[written] = self.where.pop(key)
                if key in self.names:
                    self.names[written] = self.names.pop(key)
        self.pending, self.renames = {}, {}
