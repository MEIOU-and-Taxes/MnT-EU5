"""Clausewitz script to a tree, and the game's vanilla-plus-mod load order.

A block is a list of (key, op, value) entries. value is a string, or a block (list).
Bare items in a list, such as `possible_production_methods = { a b }`, are (item, None, None).
"""
import os
import re

# What can stand before a top level key. A mod file uses one to change a block of another file.
PREFIXES = ("REPLACE:", "REPLACE_OR_CREATE:", "TRY_REPLACE:", "INJECT:", "INJECT_OR_CREATE:", "TRY_INJECT:")

TOKEN = re.compile(r'"(?:[^"\\]|\\.)*"|#[^\n]*|[{}]|<=|>=|!=|\?=|==|[=<>]|[^\s{}=<>"#]+')


def tokenize(text):
    for m in TOKEN.finditer(text):
        t = m.group(0)
        if t[0] != "#":
            yield t


def parse(text):
    tokens = list(tokenize(text))
    pos = 0

    def block():
        nonlocal pos
        out = []
        while pos < len(tokens):
            t = tokens[pos]
            if t == "}":
                pos += 1
                return out
            if t == "{":
                pos += 1
                out.append((None, None, block()))
                continue
            pos += 1
            if pos < len(tokens) and tokens[pos] in ("=", "<", ">", "<=", ">=", "!=", "?=", "=="):
                op = tokens[pos]
                pos += 1
                v = tokens[pos]
                pos += 1
                if v == "{":
                    out.append((t, op, block()))
                elif pos < len(tokens) and tokens[pos] == "{" and re.fullmatch(r"[a-z]+", v):
                    pos += 1                       # tagged block: color = rgb { ... }
                    out.append((t, op, block()))
                else:
                    out.append((t, op, v.strip('"')))
            else:
                out.append((t, None, None))
        return out

    return block()


def read(path):
    with open(path, encoding="utf-8-sig", errors="replace") as f:
        return f.read()


def load_folder(rel, vanilla_root, mod_root):
    """Top level entries of one database folder as the game sees them.

    A mod file with the same name as a vanilla file replaces it. Mod keys then apply in
    order: REPLACE:x and a plain duplicate replace x, INJECT:x overwrites or adds x's children.
    Returns {key: (block, file, origin)}.
    """
    files = {}
    for origin, root in (("vanilla", vanilla_root), ("mod", mod_root)):
        d = os.path.join(root, rel)
        if os.path.isdir(d):
            for f in sorted(os.listdir(d)):
                if f.endswith(".txt"):
                    files[f] = (os.path.join(d, f), origin)
    db = {}
    for name in sorted(files, key=lambda f: (files[f][1] == "mod", f)):
        path, origin = files[name]
        for key, op, val in parse(read(path)):
            if key is None or not isinstance(val, list):
                continue
            mode, _, base = key.rpartition(":")
            mode = mode.upper()
            if mode in ("INJECT", "TRY_INJECT", "INJECT_OR_CREATE") and base in db:
                old, _, _ = db[base]
                merged = list(old)
                for ck, cop, cv in val:
                    idx = next((i for i, e in enumerate(merged) if e[0] == ck and ck is not None), None)
                    if idx is None:
                        merged.append((ck, cop, cv))
                    else:
                        merged[idx] = (ck, cop, cv)
                db[base] = (merged, name, "mod(inject)")
            elif mode in ("TRY_REPLACE", "REPLACE_OR_CREATE", "REPLACE") or not mode:
                db[base or key] = (val, name, origin if not mode else "mod(replace)")
            else:
                db[base] = (val, name, origin)
    return db


def get(block, key, default=None):
    for k, _, v in block:
        if k == key:
            return v
    return default
