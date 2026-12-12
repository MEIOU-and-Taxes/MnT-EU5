"""Find the editable copy of a top-level block (building, production method, goods demand) and edit it.

editable(folder, name, replace_file) returns (path, start, end) of the block the game actually loads
from the mod: a mod file overriding vanilla by name, a REPLACE: block, or an INJECT: block. When only
vanilla defines it, the vanilla block is copied as REPLACE:name into replace_file first.
Scanning skips comments and quoted strings, so braces inside them never shift a block boundary.
"""
import configparser, glob, os, re

HERE = os.path.dirname(os.path.abspath(__file__))
MOD = os.path.abspath(os.path.join(HERE, "..", ".."))
cfg = configparser.ConfigParser()
cfg.read(os.path.join(HERE, "..", "shared", "config.ini"))
GAME = cfg.get("Paths", "game_directory")


def read(p):
    return open(p, encoding="utf-8-sig").read()


def write(p, s):
    open(p, "w", encoding="utf-8-sig", newline="\n").write(s)


def _close(s, i):
    """i is the index of an opening brace; return the index after its matching close."""
    depth, n = 0, len(s)
    while i < n:
        c = s[i]
        if c == "#":
            i = s.find("\n", i)
            if i < 0: return n
        elif c == '"':
            i = s.find('"', i + 1)
        elif c == "{":
            depth += 1
        elif c == "}":
            depth -= 1
            if depth == 0: return i + 1
        i += 1
    raise ValueError("unbalanced")


def top_blocks(s):
    """[(prefix, name, start, end)] for every top-level `name = {`."""
    out, i, n = [], 0, len(s)
    pat = re.compile(r"(?:(REPLACE|INJECT|TRY_INJECT|REPLACE_OR_CREATE):)?([A-Za-z0-9_.\-]+)\s*=\s*\{")
    while i < n:
        c = s[i]
        if c in " \t\r\n":
            i += 1; continue
        if c == "#":
            j = s.find("\n", i); i = n if j < 0 else j + 1; continue
        m = pat.match(s, i)
        if not m:
            j = s.find("\n", i); i = n if j < 0 else j + 1; continue
        b = s.index("{", m.start())
        e = _close(s, b)
        out.append((m.group(1) or "", m.group(2), m.start(), e))
        i = e
    return out


def sub_block(s, name, start=0, end=None):
    """(start, end) of the first `name = {` inside s[start:end] at any depth, comment-aware."""
    end = len(s) if end is None else end
    pat = re.compile(r"(?m)^[ \t]*" + re.escape(name) + r"\s*=\s*\{")
    for m in pat.finditer(s, start, end):
        # skip matches inside a comment line
        line_start = s.rfind("\n", 0, m.start()) + 1
        if "#" in s[line_start:m.start()]: continue
        b = s.index("{", m.start())
        return m.start(), _close(s, b)
    return None


def statements(body):
    """Top-level statements of a block body: [(key, start, end)], comment-aware."""
    out, i, n = [], 0, len(body)
    pat = re.compile(r"([A-Za-z0-9_:.\-]+)\s*(=|<=|>=|<|>)\s*")
    while i < n:
        c = body[i]
        if c in " \t\r\n":
            i += 1; continue
        if c == "#":
            j = body.find("\n", i); i = n if j < 0 else j + 1; continue
        m = pat.match(body, i)
        if not m:
            i += 1; continue
        j = m.end()
        if j < n and body[j] == "{":
            e = _close(body, j)
        elif j < n and body[j] == '"':
            e = body.index('"', j + 1) + 1
        else:
            k = re.compile(r"[^\s#]+").match(body, j); e = k.end() if k else j
        out.append((m.group(1), i, e))
        i = e
    return out


def merge_inject(block, inject):
    """Fold an INJECT block's statements into a full block copy, replacing same-named keys."""
    ib = inject[inject.index("{") + 1:inject.rindex("}")]
    head, body = block[:block.index("{") + 1], block[block.index("{") + 1:block.rindex("}")]
    for key, a, b in statements(ib):
        stmt = ib[a:b]
        for k2, c, d in reversed(statements(body)):
            if k2 == key: body = body[:c] + body[d:]
        body = body.rstrip() + "\n\t" + stmt + "\n"
    return head + body + "}"


def mod_files(folder):
    return sorted(glob.glob(os.path.join(MOD, folder, "*.txt")))


def vanilla_files(folder):
    return sorted(glob.glob(os.path.join(GAME, folder, "*.txt")))


def editable(folder, name, replace_file, header="# Redirected blocks\n"):
    mods = mod_files(folder)
    mod_names = {os.path.basename(p) for p in mods}
    hits = []
    for p in mods:
        for pre, nm, a, b in top_blocks(read(p)):
            if nm == name: hits.append((pre, p, a, b))
    for pre in ("REPLACE", "REPLACE_OR_CREATE", ""):
        for h in hits:
            if h[0] == pre: return h[1], h[2], h[3]
    injects = [read(h[1])[h[2]:h[3]] for h in hits if h[0] in ("INJECT", "TRY_INJECT")]
    for p in vanilla_files(folder):
        if os.path.basename(p) in mod_names: continue
        s = read(p)
        for pre, nm, a, b in top_blocks(s):
            if nm == name:
                path = os.path.join(MOD, folder, replace_file)
                cur = read(path) if os.path.exists(path) else header
                blk = s[a:b]
                for inj in injects: blk = merge_inject(blk, inj)
                cur = cur.rstrip("\n") + "\n\nREPLACE:" + blk + "\n"
                write(path, cur)
                blocks = [x for x in top_blocks(cur) if x[1] == name]
                return path, blocks[-1][2], blocks[-1][3]
    raise KeyError(f"{folder}: {name} not found")


def rename_goods(text, mapping):
    """Rename goods keys on `good = number` lines; mapping old -> new."""
    def f(m):
        return m.group(1) + mapping[m.group(2)] + m.group(3)
    keys = "|".join(re.escape(k) for k in mapping)
    return re.sub(r"(?m)^([ \t]*)(" + keys + r")(\s*=\s*-?[0-9.])", f, text)


def edit_block(folder, name, replace_file, fn, sub=None):
    """Apply fn(text) -> text to the editable block, or to its sub-block `sub` when given.
    With several mod blocks for one name (a REPLACE plus INJECTs), the one holding `sub` is edited."""
    mods = []
    for p in mod_files(folder):
        for pre, nm, a, b in top_blocks(read(p)):
            if nm == name: mods.append((p, a, b))
    full = [m for m in mods if not re.match(r"(INJECT|TRY_INJECT):", read(m[0])[m[1]:m[2]])]
    targets = full if (sub and full) else []
    if sub and not full:
        # the sub-block may already live in an INJECT (e.g. an injected production method)
        targets = [m for m in mods if sub_block(read(m[0]), sub, m[1], m[2])]
    if not targets:
        targets = [editable(folder, name, replace_file)]
    for path, a, b in targets:
        s = read(path)
        if sub:
            r = sub_block(s, sub, a, b)
            if r is None: continue
            a, b = r
        write(path, s[:a] + fn(s[a:b]) + s[b:])
        return path
    raise KeyError(f"{name}: {sub} not found in {[os.path.basename(t[0]) for t in targets]}")


def fmt(v):
    return f"{v:g}"


def set_goods(text, goods, output=None):
    """Within one production method or demand block: goods maps good -> amount (None removes it).
    Existing lines keep their position and comments; new goods go above `produced`, or at the end."""
    for g, v in goods.items():
        pat = re.compile(r"(?m)^([ \t]*)" + re.escape(g) + r"(\s*=\s*)-?[0-9.]+")
        if pat.search(text):
            if v is None:
                text = re.sub(r"(?m)^[ \t]*" + re.escape(g) + r"\s*=\s*-?[0-9.]+[^\n]*\n", "", text, count=1)
            else:
                text = pat.sub(lambda m: m.group(1) + g + m.group(2) + fmt(v), text, count=1)
        elif v is not None:
            ind = re.search(r"(?m)^([ \t]+)\S", text[text.index("{") + 1:])
            ind = ind.group(1) if ind else "\t"
            p = re.search(r"(?m)^[ \t]*produced\s*=", text)
            at = p.start() if p else text.rindex("}")
            if not p:
                at = text.rfind("\n", 0, at) + 1
            text = text[:at] + f"{ind}{g} = {fmt(v)}\n" + text[at:]
    if output is not None:
        text, n = re.subn(r"(?m)^([ \t]*output\s*=\s*)[0-9.]+", lambda m: m.group(1) + fmt(output), text, count=1)
        assert n == 1, "no output line"
    return text


BT, PM, GD = "in_game/common/building_types", "in_game/common/production_methods", "in_game/common/goods_demand"


def recipe(building, pm, goods, output=None, replace_file="MnT_production_chain_consumers.txt"):
    """Set goods on one production method of a building (or a shared method when building is None)."""
    if building is None:
        return edit_block(PM, pm, "MnT_production_chain_methods.txt", lambda t: set_goods(t, goods, output))
    return edit_block(BT, building, replace_file, lambda t: set_goods(t, goods, output), sub=pm)


def drop(building, pm, replace_file="MnT_production_chain_consumers.txt"):
    """Remove one production method from a building."""
    def f(t):
        return ""
    path = edit_block(BT, building, replace_file, f, sub=pm)
    s = read(path)
    s = re.sub(r"\n[ \t]*\n[ \t]*\n", "\n\n", s)
    write(path, s)
    return path
