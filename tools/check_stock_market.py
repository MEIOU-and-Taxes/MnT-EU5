#!/usr/bin/env python3
"""Reusable static checker for MnT-EU5 stock market scripts, GUI, and localization.

Checks:
1. UTF-8 BOM + LF rules (BOM required on .txt/.yml/.md; forbidden on .gui/.py).
2. Balanced {}, [], (), and double quotes on all stock market .txt/.gui files.
3. EU5 Jomini traps: LHS inline math comparisons, floor=yes + quoted call on one line.
4. SGUI saved_scopes audit: every GetScriptedGui('X').*(...) call in MnT_stock_market_tab.gui
   supplies every scope declared in X's saved_scopes = { ... }.
5. mnt_stock_total_shares mutation audit: every add/set across in_game/common/ is inside
   an explicit allowlisted init/split/retirement effect or calls mnt_stock_apply_dilution_reprice.
6. mnt_suppress_debug_log = 1 check on effect-calling SGUIs in MnT_stock_market_guis.txt.
7. Localization key presence, valid syntax, balanced Paradox #X ... #! tags, and brackets.
8. Unknown ScriptedGui / ScriptValue references in MnT_stock_market_tab.gui.
9. Ask Qty Shift-click company scope and preset highlight IsValid guards.
"""

from __future__ import annotations

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent

CHECKED_FILES = [
    "in_game/common/scripted_triggers/MnT_stock_market_triggers.txt",
    "in_game/common/script_values/MnT_stock_market_values.txt",
    "in_game/common/scripted_effects/MnT_stock_market_orderbook.txt",
    "in_game/common/scripted_effects/MnT_stock_market_effects.txt",
    "in_game/common/scripted_effects/MnT_stock_market_estates.txt",
    "in_game/common/scripted_effects/MnT_company_ai.txt",
    "in_game/common/generic_actions/MnT_stock_ai_investing.txt",
    "in_game/common/scripted_guis/MnT_stock_market_guis.txt",
    "in_game/common/script_values/MnT_charter_monopoly_values.txt",
    "in_game/common/scripted_triggers/MnT_charter_monopoly_triggers.txt",
    "in_game/common/scripted_effects/MnT_charter_monopoly_effects.txt",
    "in_game/common/scripted_guis/MnT_charter_monopoly_guis.txt",
    "in_game/gui/shared/MnT_stock_market_tab.gui",
    "in_game/gui/shared/MnT_charter_monopoly_panel.gui",
    "in_game/events/MnT_never_trigger_me.txt",
    "in_game/events/MnT_stock_market_events.txt",
    "main_menu/localization/english/MnT_stock_market_l_english.yml",
    "main_menu/localization/english/MnT_charter_monopoly_l_english.yml",
    "Documentation/Change log.md",
    "tools/check_stock_market.py",
]

NO_BOM_EXTS = {".gui", ".py"}

# Effects allowed to mutate mnt_stock_total_shares without calling mnt_stock_apply_dilution_reprice
# (initializations, stock splits, share retirements, delisting/bankruptcy cleanup, and merger consolidation).
TOTAL_SHARES_ALLOWLIST = {
    "mnt_stock_initialize_company",
    "mnt_stock_init_company",
    "mnt_stock_setup_company",
    "mnt_company_spawn_international_at_location",
    "mnt_company_incorporate_from_province",
    "mnt_company_execute_merger_absorption",
    "mnt_stock_recalculate_company_valuation",
    "mnt_stock_world_monthly_valuation_phase",
    "mnt_stock_handle_company_collapse",
    "mnt_stock_execute_stock_split",
    "mnt_stock_execute_sell_shares",
    "mnt_stock_match_order_book",
    "mnt_stock_market_buy_instant",
    "mnt_stock_market_sell_instant",
    "mnt_stock_execute_delist_company",
    "mnt_stock_execute_bankruptcy_wipe",
    "mnt_stock_retire_shares",
    "mnt_company_execute_merger",
    "mnt_company_absorb_target",
    "mnt_stock_create_company",
    "mnt_stock_reset_company",
    "mnt_charter_burgher_monopoly_at_location",
}

# SGUIs whose saved_scopes entry is genuinely optional (they fall back to `this` when omitted).
OPTIONAL_SGUI_SCOPES = {
    "mnt_stock_refresh_financials_if_stale": {"company"},
    "mnt_stock_refresh_revenue_breakdown": {"company"},
}

VALID_PDX_TAG_RE = re.compile(
    r"#(?:[A-Z]|bold|italic|weak|low|high|default|color_[a-z0-9_]+|TOOLTIP:[A-Za-z0-9_]+|clickable)\b"
)

errors: list[str] = []
warnings: list[str] = []


def strip_comments(text: str) -> tuple[str, bool]:
    out = []
    in_q = False
    for line in text.splitlines():
        buf = []
        i = 0
        while i < len(line):
            ch = line[i]
            if ch == '"' and (i == 0 or line[i - 1] != "\\"):
                in_q = not in_q
                buf.append(ch)
            elif ch == "#" and not in_q:
                break
            else:
                buf.append(ch)
            i += 1
        out.append("".join(buf))
    return "\n".join(out), in_q


def check_balance(text: str, rel: str) -> None:
    clean, in_q = strip_comments(text)
    if in_q:
        errors.append(f"{rel}: unbalanced double quotes")
    for op, cl in (("{", "}"), ("[", "]"), ("(", ")")):
        depth = 0
        in_str = False
        for idx, ch in enumerate(clean):
            if ch == '"' and (idx == 0 or clean[idx - 1] != "\\"):
                in_str = not in_str
            elif not in_str:
                if ch == op:
                    depth += 1
                elif ch == cl:
                    depth -= 1
                    if depth < 0:
                        errors.append(f"{rel}: unmatched {cl}")
                        break
        if depth != 0:
            errors.append(f"{rel}: unbalanced {op}{cl} depth={depth}")


def iter_top_level_blocks(text: str) -> list[tuple[str, int, str]]:
    """Parse top-level `name = { ... }` blocks, ignoring comments and strings."""
    blocks = []
    lines = text.splitlines()
    name_re = re.compile(r"^([A-Za-z0-9_]+)\s*=\s*\{")
    i = 0
    while i < len(lines):
        m = name_re.match(lines[i])
        if not m:
            i += 1
            continue
        name = m.group(1)
        start = i
        depth = 0
        in_q = False
        while i < len(lines):
            line = lines[i]
            j = 0
            while j < len(line):
                ch = line[j]
                if ch == '"' and (j == 0 or line[j - 1] != "\\"):
                    in_q = not in_q
                elif not in_q:
                    if ch == "#":
                        break
                    if ch == "{":
                        depth += 1
                    elif ch == "}":
                        depth -= 1
                j += 1
            i += 1
            if depth == 0:
                break
        blocks.append((name, start + 1, "\n".join(lines[start:i])))
    return blocks


def extract_balanced_call_args(text: str, start_idx: int) -> str:
    """Given index right after '(', return argument substring up to matching ')'."""
    depth = 1
    i = start_idx
    while i < len(text) and depth > 0:
        ch = text[i]
        if ch == "(":
            depth += 1
        elif ch == ")":
            depth -= 1
        i += 1
    return text[start_idx : i - 1]


def main() -> int:
    # 1-3: Encoding, line endings, balance, Jomini traps
    for rel in CHECKED_FILES:
        p = ROOT / rel
        if not p.exists():
            errors.append(f"{rel}: file missing")
            continue
        raw = p.read_bytes()
        has_bom = raw.startswith(b"\xef\xbb\xbf")
        if p.suffix in NO_BOM_EXTS:
            if has_bom:
                errors.append(f"{rel}: unexpected UTF-8 BOM")
        else:
            if not has_bom:
                errors.append(f"{rel}: missing UTF-8 BOM")
        if b"\r" in raw:
            errors.append(f"{rel}: contains CR/CRLF")
        text = raw.decode("utf-8-sig")
        if p.suffix in {".txt", ".gui"}:
            check_balance(text, rel)
        if p.suffix == ".txt":
            clean, _ = strip_comments(text)
            for m in re.finditer(r"\{[^{}]*\bvalue\s*=[^{}]*\}\s*[<>]=?", clean):
                ln = clean[: m.start()].count("\n") + 1
                errors.append(f"{rel}:{ln}: LHS inline math comparison: {m.group(0)}")
            for idx, line in enumerate(clean.splitlines(), 1):
                if re.search(r"\bfloor\s*=\s*yes\b", line) and '"' in line:
                    errors.append(f"{rel}:{idx}: floor=yes with quoted call on same line")

    # 4 & 6 & 8: Scripted GUI saved_scopes, mnt_suppress_debug_log, GUI references
    gui_files = [
        ("tab.gui", ROOT / "in_game/gui/shared/MnT_stock_market_tab.gui"),
        ("charter.gui", ROOT / "in_game/gui/shared/MnT_charter_monopoly_panel.gui"),
    ]
    sgui_files = [
        ("guis.txt", ROOT / "in_game/common/scripted_guis/MnT_stock_market_guis.txt"),
        ("charter_guis.txt", ROOT / "in_game/common/scripted_guis/MnT_charter_monopoly_guis.txt"),
    ]
    gui_text = gui_files[0][1].read_text(encoding="utf-8")
    guis_text = sgui_files[0][1].read_bytes().decode("utf-8-sig")

    sgui_blocks_by_file = [
        (label, iter_top_level_blocks(p.read_bytes().decode("utf-8-sig")))
        for label, p in sgui_files
    ]
    sgui_scopes: dict[str, set[str]] = {}
    sgui_defs = set()
    for _label, blocks in sgui_blocks_by_file:
        for name, _ln, body in blocks:
            sgui_defs.add(name)
            sm = re.search(r"\bsaved_scopes\s*=\s*\{([^}]*)\}", body)
            sgui_scopes[name] = set(re.findall(r"[A-Za-z0-9_]+", sm.group(1))) if sm else set()

    for glabel, gpath in gui_files:
        gtext = gpath.read_text(encoding="utf-8")
        for m in re.finditer(r"GetScriptedGui\('([^']+)'\)\.([A-Za-z]+)\(", gtext):
            name, method = m.group(1), m.group(2)
            ln = gtext[: m.start()].count("\n") + 1
            if name not in sgui_defs:
                errors.append(f"{glabel}:{ln}: unknown ScriptedGui '{name}'")
                continue
            args = extract_balanced_call_args(gtext, m.end())
            supplied = set(re.findall(r"AddScope\('([^']+)'", args))
            missing = sgui_scopes[name] - supplied - OPTIONAL_SGUI_SCOPES.get(name, set())
            if missing:
                errors.append(
                    f"{glabel}:{ln}: GetScriptedGui('{name}').{method} missing saved_scopes {sorted(missing)}"
                )

    all_effects: set[str] = set()
    for ep in (ROOT / "in_game/common/scripted_effects").rglob("*.txt"):
        ep_text = ep.read_bytes().decode("utf-8-sig", errors="ignore")
        for ename, _ln, _body in iter_top_level_blocks(ep_text):
            all_effects.add(ename)

    for slabel, blocks in sgui_blocks_by_file:
        for name, ln, body in blocks:
            em = re.search(r"\beffect\s*=\s*\{", body)
            if not em:
                continue
            eff_body = body[em.start() :]
            calls = set(re.findall(r"\b(mnt_[a-z0-9_]+)\s*=\s*yes\b", eff_body)) & all_effects
            if calls and "mnt_suppress_debug_log" not in eff_body:
                errors.append(
                    f"{slabel}:{ln}: '{name}' calls scripted effects {sorted(calls)} without mnt_suppress_debug_log"
                )

    sv_defs: set[str] = set()
    for sp in (ROOT / "in_game/common/script_values").rglob("*.txt"):
        sp_text = sp.read_bytes().decode("utf-8-sig", errors="ignore")
        for sname, _ln, _body in iter_top_level_blocks(sp_text):
            sv_defs.add(sname)
    for m in re.finditer(r"ScriptValue\('([^']+)'\)", gui_text):
        sname = m.group(1)
        if sname not in sv_defs:
            ln = gui_text[: m.start()].count("\n") + 1
            errors.append(f"tab.gui:{ln}: unknown ScriptValue '{sname}'")

    # 5: mnt_stock_total_shares mutation audit across in_game/common/
    mut_re = re.compile(
        r"\b(?:change_variable|set_variable)\s*=\s*\{[^{}]*\bname\s*=\s*mnt_stock_total_shares\b"
        r"[^{}]*\b(?:add|subtract|value)\s*="
    )
    for ep in (ROOT / "in_game/common").rglob("*.txt"):
        rel = ep.relative_to(ROOT).as_posix()
        etext = ep.read_bytes().decode("utf-8-sig", errors="ignore")
        for bname, ln, body in iter_top_level_blocks(etext):
            clean_body, _ = strip_comments(body)
            if not mut_re.search(clean_body):
                continue
            if "mnt_stock_apply_dilution_reprice = yes" in clean_body:
                continue
            if bname in TOTAL_SHARES_ALLOWLIST:
                continue
            # Also ignore pure initialization or subtraction-only retirements
            has_add_or_set = bool(
                re.search(
                    r"\b(?:change_variable|set_variable)\s*=\s*\{[^{}]*\bname\s*=\s*mnt_stock_total_shares\b"
                    r"[^{}]*\b(?:add|value)\s*=",
                    clean_body,
                )
            )
            if has_add_or_set:
                warnings.append(
                    f"{rel}:{ln}: '{bname}' mutates mnt_stock_total_shares (add/set) without calling mnt_stock_apply_dilution_reprice"
                )

    # 7: Localization checks
    yml_path = ROOT / "main_menu/localization/english/MnT_stock_market_l_english.yml"
    yml_text = yml_path.read_bytes().decode("utf-8-sig")
    loc_keys: set[str] = set()
    for idx, line in enumerate(yml_text.splitlines(), 1):
        if idx == 1:
            if line.strip() != "l_english:":
                errors.append(f"yml:1: bad header {line!r}")
            continue
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        if not line.startswith(" ") or line.startswith("  "):
            errors.append(f"yml:{idx}: expected single leading space: {line[:40]!r}")
        m = re.match(r'^ ([A-Za-z0-9_.\-]+):\s*"(.*)"\s*$', line)
        if not m:
            errors.append(f"yml:{idx}: malformed loc line: {line[:60]!r}")
            continue
        key, val = m.group(1), m.group(2)
        if key in loc_keys:
            errors.append(f"yml:{idx}: duplicate key {key}")
        loc_keys.add(key)
        opens = len(VALID_PDX_TAG_RE.findall(val))
        closes = len(re.findall(r"#!", val))
        if opens != closes:
            errors.append(f"yml:{idx}: {key} unbalanced color tags opens={opens} closes={closes}")
        if val.count("[") != val.count("]"):
            errors.append(f"yml:{idx}: {key} unbalanced brackets")

    all_loc_keys: set[str] = set()
    for lp in (ROOT / "main_menu/localization/english").rglob("*.yml"):
        for line in lp.read_bytes().decode("utf-8-sig", errors="ignore").splitlines():
            m = re.match(r"^\s+([A-Za-z0-9_.\-]+):", line)
            if m:
                all_loc_keys.add(m.group(1))

    ev_text = (ROOT / "in_game/events/MnT_stock_market_events.txt").read_bytes().decode("utf-8-sig")
    for src_name, src in (("tab.gui", gui_text), ("guis.txt", guis_text), ("events.txt", ev_text)):
        for m in re.finditer(r'"((?:MNT_STOCK_|MNT_BANK_WAR_)[A-Z0-9_]+)"|\b((?:MNT_STOCK_|MNT_BANK_WAR_)[A-Z0-9_]+)\b', src):
            k = m.group(1) or m.group(2)
            if k not in all_loc_keys:
                errors.append(f"{src_name}: missing loc key {k}")

    # 9: Ask Qty preset & shift-click regressions
    for line_no, line in enumerate(gui_text.splitlines(), 1):
        if "mnt_stock_ui_ask_qty_set_1').Execute(" in line and "AddScope('company'" not in line:
            errors.append(f"tab.gui:{line_no}: ask_qty_set_1 Execute missing company scope")
        if "mnt_stock_custom_ask_eff_qty_gui'), '(CFixedPoint)" in line and "color_mid_red_texture" in line:
            if "IsValid(" not in line:
                errors.append(f"tab.gui:{line_no}: ask preset red highlight missing IsValid guard")

    # 10: Dead / undefined local_var references across stock market scripts
    written_locals: set[str] = set()
    for ep in (ROOT / "in_game").rglob("*.txt"):
        etext = ep.read_bytes().decode("utf-8-sig", errors="ignore")
        clean_etext, _ = strip_comments(etext)
        for m in re.finditer(r"\b(?:set|change)_local_variable\s*=\s*\{\s*name\s*=\s*([A-Za-z0-9_]+)", clean_etext):
            written_locals.add(m.group(1))
    for rel in CHECKED_FILES:
        if not rel.endswith(".txt") or rel.endswith("MnT_never_trigger_me.txt"):
            continue
        text = (ROOT / rel).read_bytes().decode("utf-8-sig")
        clean, _ = strip_comments(text)
        for m in re.finditer(r"\blocal_var:([A-Za-z0-9_]+)\b", clean):
            vname = m.group(1)
            if vname not in written_locals:
                ln = clean[: m.start()].count("\n") + 1
                errors.append(f"{rel}:{ln}: undefined local_var:{vname} (never set in in_game/)")

    if warnings:
        print(f"WARNINGS ({len(warnings)}):")
        for w in warnings:
            print(" -", w)
    if errors:
        print(f"ERRORS ({len(errors)}):")
        for e in errors:
            print(" -", e)
        return 1

    print("ALL CHECKS PASSED")
    print(f"Files checked: {len(CHECKED_FILES)}")
    print(f"SGUIs audited: {len(sgui_defs)} | Loc keys verified: {len(loc_keys)} | Warnings: {len(warnings)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
