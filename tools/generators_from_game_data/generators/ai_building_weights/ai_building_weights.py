"""
AI BUILDING WEIGHTS GENERATOR

Writes the ai_construct_weight of the buildings that AI countries build. Run it after you add a building,
or after you change the production methods or the obsolete line of one.

    python3 ai_building_weights.py           write the weights
    python3 ai_building_weights.py --check   list what is missing or out of date, and write nothing

A building that makes goods gets a weight from the profit that one new level earns in the location. The AI's own
score counts only the taxes that the country gets from that profit. Any other building gets a weight from its base cost,
with the shares in ai_building_weights_settings.txt.

Every weight is a script value in WEIGHTS_FILE, named mnt_ai_weight_ and the building's name. The building itself holds
one line that names it. A building that only vanilla defines gets that line from INJECTS_FILE.
"""

import re
import sys
import tomllib
from pathlib import Path

SCRIPT_FOLDER = Path(__file__).resolve().parent
MOD_ROOT = SCRIPT_FOLDER.parents[3]
SETTINGS_FILE = SCRIPT_FOLDER / "ai_building_weights_settings.txt"
BUILDINGS = "in_game/common/building_types"
METHODS = "in_game/common/production_methods"
ADVANCES = "in_game/common/advances"
WEIGHTS_FILE = "in_game/common/script_values/MnT_ai_building_weights.txt"
INJECTS_FILE = BUILDINGS + "/zz_MnT_ai_building_weights.txt"
PREFIX = "mnt_ai_weight_"
HEADER = "# Written by tools/generators_from_game_data/generators/ai_building_weights. Do not edit by hand.\n"

BLOCK = re.compile(r"(?m)^[ \t]*(?:([A-Z_]+):)?(\w+)\s*=\s*\{")
WEIGHT_LINE = re.compile(r"(?m)^[ \t]*ai_construct_weight\s*=\s*(\w+)[ \t]*(?:\r?\n|$)")


class Problem(Exception):
    """A message for the person who runs the generator."""


def block_end(text, start):
    """The position after the brace that closes the block whose contents begin at start. Comments do not count."""
    depth = 1
    for token in re.compile(r"#[^\n]*|[{}]").finditer(text, start):
        depth += {"{": 1, "}": -1}.get(token.group(), 0)
        if depth == 0:
            return token.end()
    raise Problem("a block has no closing brace")


def blocks(text):
    """Every top-level block of a text without comments, as (prefix, name, body)."""
    end = 0
    for match in BLOCK.finditer(text):
        if match.start() >= end:
            end = block_end(text, match.end())
            yield match.group(1) or "", match.group(2), text[match.end():end - 1]


def load(mod_root, game, folder):
    """{name: (body, file name)}. A mod file replaces the vanilla file of the same name, and INJECT blocks come last."""
    paths = {}
    for root in (game, mod_root):
        paths.update({path.name: path for path in (root / folder).glob("*.txt") if "readme" not in path.name.lower()})
    found, replaced, injected = {}, {}, []
    for name in sorted(paths):
        text = re.sub(r"#[^\n]*", "", paths[name].read_text(encoding="utf-8-sig", errors="replace"))
        for prefix, key, body in blocks(text):
            if "INJECT" in prefix:
                injected.append((key, body))
            else:
                (replaced if "REPLACE" in prefix else found)[key] = (body, name)
    found.update(replaced)
    for key, body in injected:
        if key in found:
            found[key] = (found[key][0] + "\n" + body, found[key][1])
    return found


def game_folder(mod_root):
    sys.path.insert(0, str(mod_root))
    from tools.shared.fetch_logs import get_from_config
    folder = Path(get_from_config("Paths", "game_directory"))
    for game in (folder, folder / "game"):
        if (game / BUILDINGS).is_dir():
            return game
    raise Problem("Set game_directory in tools/shared/config.ini to the game's folder.")


def method_slots(body, producing):
    """The production methods that make a good, one list for each slot of the building."""
    slots = []
    for match in re.finditer(r"(possible|unique)_production_methods\s*=\s*\{", body):
        inside = body[match.end():block_end(body, match.end()) - 1]
        if match.group(1) == "unique":
            names = [name for _, name, method in blocks(inside) if re.search(r"\bproduced\s*=", method)]
        else:
            # The slave labor slot of an RGO is an extra that a country without slavery cannot use, so no weight counts it.
            names = [name for name in re.findall(r"\w+", inside)
                     if name in producing and not name.startswith("mnt_slave_labor_")]
        if names:
            slots.append(names)
    return slots


def profit_weight(name, slots, obsolete, advances, base):
    """The weight of a building that makes goods."""
    own = f'"building(building_type:{name}|owner)"'
    lines = [f"{PREFIX}{name} = {{", f"\tvalue = {base or 0}",
             "\tif = {", "\t\tlimit = { has_owner = yes owner = { has_variable = mnt_ai_monthly_gold_value } }", "\t\tadd = {",
             "\t\t\tvalue = 0", "\t\t\tif = {", f"\t\t\t\tlimit = {{ exists = {own} {own} = {{ building_level >= 1 }} }}",
             f"\t\t\t\t{own} = {{ add = {{ value = building_potential_profit divide = building_level }} }}",
             f'\t\t\t\tmultiply = "building_efficiency(building_type:{name})"', "\t\t\t}",
             "\t\t\telse = {", "\t\t\t\tordered_buildings_in_location = {",
             "\t\t\t\t\tlimit = { building_level >= 1 is_building_owned_by = location.owner building_employment_size_amount > 0 }",
             "\t\t\t\t\torder_by = { value = building_employed_amount divide = building_employment_size_amount }",
             "\t\t\t\t\tmax = 1"]
    for slot in slots:
        lines += ["\t\t\t\t\tadd = {", "\t\t\t\t\t\tvalue = 0"]
        for method in slot:
            line = f'min = {{ value = 0 production_method:{method} = {{ add = "production_method_profit(prev)" }} }}'
            if method in advances:
                unlocked = " ".join(f"has_advance = {advance}" for advance in sorted(advances[method]))
                line = f"if = {{ limit = {{ location.owner = {{ OR = {{ {unlocked} }} }} }} {line} }}"
            lines.append("\t\t\t\t\t\t" + line)
        lines.append("\t\t\t\t\t}")
    lines += ["\t\t\t\t}", "\t\t\t}"]
    for old_name in obsolete:
        old = f'"building(building_type:{old_name}|owner)"'
        lines += ["\t\t\tif = {", f"\t\t\t\tlimit = {{ exists = {old} {old} = {{ building_level >= 1 }} }}",
                  f"\t\t\t\t{old} = {{ subtract = {{ value = building_potential_profit divide = building_level }} }}", "\t\t\t}"]
    return "\n".join(lines + ["\t\t\tmin = 0", "\t\t\tmultiply = mnt_ai_profit_weight_scale", "\t\t}", "\t}", "}"])


def cost_weight(name, share, base, settings):
    """The weight of a building that makes no goods."""
    country = "scope:builder" if name in settings["foreign_builder"]["buildings"] else "owner"
    return "\n".join([
        f"{PREFIX}{name} = {{", f"\tvalue = {base or 0}", "\tif = {",
        f"\t\tlimit = {{ exists = {country} {country} = {{ has_variable = mnt_ai_typical_gold_value }} }}", "\t\tadd = {",
        f"\t\t\tvalue = building_type:{name}.building_base_cost_in_gold", f"\t\t\tmultiply = {share}",
        f"\t\t\tmultiply = {country}.var:mnt_ai_typical_gold_value", "\t\t}", "\t}", "}"])


def scale_value(settings):
    general = settings["general"]
    return "\n".join([
        "# Changes a monthly profit into AI building score. Low control lowers it, and high control raises it.",
        "mnt_ai_profit_weight_scale = {", "\tvalue = local_control", f"\tdivide = {general['normal_control']}",
        f"\tmultiply = {general['profit_share']}", "\tmultiply = owner.var:mnt_ai_monthly_gold_value", "}"])


def build(mod_root=MOD_ROOT, game=None):
    """({building: weight script value}, {building: file that defines it}, [buildings that need a decision],
    the scale script value, {building: the weight it had before})."""
    mod_root = Path(mod_root)
    game = game or game_folder(mod_root)
    settings = tomllib.loads(SETTINGS_FILE.read_text(encoding="utf-8-sig"))
    producing = {name for name, (body, _) in load(mod_root, game, METHODS).items() if re.search(r"\bproduced\s*=", body)}
    advances = {}
    for advance, (body, _) in load(mod_root, game, ADVANCES).items():
        for method in re.findall(r"\bunlock_production_method\s*=\s*(\w+)", body):
            advances.setdefault(method, set()).add(advance)
    bases = {name: base for base, names in settings["base_weight"].items() for name in names}
    shares = {name: group["share"] for group in settings["cost_share"].values() for name in group["buildings"]}
    without = {name for names in settings["no_weight"].values() for name in names}
    buildings = load(mod_root, game, BUILDINGS)
    weights, undecided = {}, []
    for name, (body, file_name) in sorted(buildings.items()):
        slots = method_slots(body, producing)
        in_mod = (mod_root / BUILDINGS / file_name).is_file()
        if name in shares:
            weights[name] = cost_weight(name, shares[name], bases.get(name), settings)
        elif name in without or re.search(r"\bis_foreign\s*=\s*yes", body):
            continue
        elif slots and in_mod:
            obsolete = re.findall(r"\bobsolete\s*=\s*(\w+)", body)
            weights[name] = profit_weight(name, slots, obsolete, advances, bases.get(name))
        elif slots or in_mod:
            undecided.append(name)
    unknown = sorted((set(shares) | set(bases) | without) - set(buildings))
    if unknown:
        raise Problem("The settings name building types that do not exist: " + ", ".join(unknown))
    return weights, {name: buildings[name][1] for name in weights}, undecided, scale_value(settings), bases


def with_weight_line(text, name, bases):
    """The text of a building file, with the weight line in the building. None when the file does not define it."""
    found = [match for match in re.finditer(rf"(?m)^(?:([A-Z_]+):)?{name}\s*=\s*\{{", text) if "INJECT" not in (match.group(1) or "")]
    if not found:
        return None
    start = found[-1].end()
    end = block_end(text, start)
    body = text[start:end]
    newline = "\r\n" if "\r\n" in text else "\n"
    line = f"\tai_construct_weight = {PREFIX}{name}{newline}"
    old = WEIGHT_LINE.search(body)
    if old:
        if old.group(1) not in (PREFIX + name, bases.get(name)):
            raise Problem(f"{name} has its own weight {old.group(1)}. Add it to [base_weight] in the settings, "
                          "or name the building in [no_weight].")
        body = body[:old.start()] + line + body[old.end():]
    elif re.search(r"(?m)^[^#\n]*\bai_construct_weight\b", body):
        raise Problem(f"{name} has a weight written inside the building. Move it to a script value first.")
    else:
        first_line = body.index("\n") + 1
        body = body[:first_line] + line + body[first_line:]
    return text[:start] + body + text[end:]


def outputs(mod_root=MOD_ROOT, built=None):
    """({file: new text} for the files that must change, [buildings that need a decision])."""
    mod_root = Path(mod_root)
    weights, files, undecided, scale, bases = built or build(mod_root)
    texts, injects = {}, []
    for name, file_name in files.items():
        path = f"{BUILDINGS}/{file_name}"
        if not (mod_root / path).is_file():
            injects.append(f"INJECT:{name} = {{ ai_construct_weight = {PREFIX}{name} }}")
            continue
        if path not in texts:
            texts[path] = read(mod_root / path)
        texts[path] = with_weight_line(texts[path], name, bases)
    texts[INJECTS_FILE] = HEADER + "# Buildings that only vanilla defines.\n" + "\n".join(injects) + "\n"
    texts[WEIGHTS_FILE] = (HEADER + "# The AI adds a building's weight to its score for that building in a location.\n"
                           + scale + "\n\n" + "\n\n".join(weights.values()) + "\n")
    return {path: text for path, text in texts.items() if read(mod_root / path) != text}, undecided


def read(path):
    if not path.is_file():
        return None
    with open(path, encoding="utf-8-sig", newline="") as file:
        return file.read()


def main():
    try:
        changed, undecided = outputs()
    except Problem as problem:
        sys.exit(str(problem))
    check = "--check" in sys.argv[1:]
    for path, text in changed.items():
        print(("out of date: " if check else "wrote ") + path)
        if not check:
            with open(MOD_ROOT / path, "w", encoding="utf-8-sig", newline="") as file:
                file.write(text)
    for name in undecided:
        print(f"no weight: {name}. Give it a share of its cost in the settings, or name it in [no_weight].")
    if not changed and not undecided:
        print("Every weight is up to date.")
    return 1 if undecided or (check and changed) else 0


if __name__ == "__main__":
    sys.exit(main())
