# EU5 Modding Knowledge

> AI agents are expected to search these notes with grep. To make each search hit complete, every paragraph and every bullet sits on one line, and every section starts with a `Keywords:` line and a `Related:` line of links to connected sections. Keep that format when you edit; see "Format" below.

Notes on how Europa Universalis V works for modders: the script language, the GUI system, game systems and the AI. Everything here was tested in game, read from vanilla files, or traced in the game executable. Most of it is from patches 1.3 to 1.4.9.

## Layout

| File | What it covers |
|---|---|
| `script/language.md` | Rules that fail silently, variables, maps, math, macros, iterators, notes on single tokens |
| `script/files-and-overrides.md` | BOM and encoding, INJECT, REPLACE, whole-file overrides |
| `script/events-and-on-actions.md` | Hooking on_actions, when engine hooks fire, event quirks |
| `script/modifiers.md` | When modifiers take effect, defining them, modifiers the engine scales for you |
| `script/localization.md` | Loc files, texticons, effect localization, game concepts |
| `gui/layout.md` | Jomini layout engine, plus EU5 layout traps |
| `gui/data-binding.md` | Data functions, variable maps in the GUI, datamodels |
| `systems/economy.md` | Markets, trade, buildings, production methods, prices, demand |
| `systems/pops.md` | Pop caps, growth, promotion, migration, demand |
| `systems/diseases.md` | Disease engine wiring, mortality/spread scopes, dead modifiers, retiring vanilla diseases |
| `systems/government-and-estates.md` | Cabinet actions, control, estates, unrest |
| `systems/countries-and-diplomacy.md` | Country formation, civil wars, hordes, international organizations |
| `systems/military.md` | Unit stats, military strength |
| `systems/characters.md` | Limbo characters, garbage collection of the dead |
| `systems/map-and-setup.md` | Setup files, map files, ports, locators, proximity, ranks |
| `ai/overview.md` | Summary: what the AI values, when it builds, how it runs its budget |
| `ai/building-choice.md` | How the AI scores buildings and production methods |
| `ai/build-gates.md` | When a scored building actually gets started |
| `ai/modifier-valuation.md` | How the AI values each modifier |
| `ai/economy-sliders.md` | When and why the AI moves its economy sliders |
| `ai/diplomacy-and-peace.md` | AI peace deals |
| `performance.md` | What runs in parallel, reading the profiler, what is expensive |
| `testing-and-debugging.md` | Logging, error.log noise, hot reload, console, launch flags, saves, multiplayer |

## Format

Every file follows these rules, so a grep hit is a complete statement and a search for a topic finds its section.

- One paragraph or one bullet per line. Do not wrap lines. Code blocks and tables are the only exceptions.
- Each `##` section starts with a `Keywords:` line under its heading: comma-separated words a reader might search for, including synonyms and system names that the text itself does not use.
- A `Related:` line follows the keywords. It links the sections on connected topics as `[Heading](path#anchor)`. The anchor is the heading in lower case, with spaces as hyphens and punctuation removed. A link with no path points into the same file.
- Write engine tokens exactly as the game spells them, in backticks: `add_to_variable_map`, `on_game_start`.
- Put the version or date a fact was tested next to it, for example "(tested 1.4.9, 2026-12-03)".
- Search with `grep -rn <token>` for a token, or `grep -rn "Keywords:.*<topic>"` to find the sections on a topic.

## How to Read the Notes

- A date or version next to a fact says when it was tested. Token names and behavior change between patches, so check older facts before you rely on them.
- *(user)* marks something the author explained from play rather than from files or tests.
- "exe" or an address such as `0x147ec6750` means the fact was traced in `eu5.exe` (usually 1.4.9). The addresses only help someone who repeats the trace.
- Mod names in examples (MnT, SUL, EPBM and others) say where a fact was found. The fact itself holds for any mod unless the text says otherwise.
- Some sections mention `pdx-*` commands (`pdx-game`, `pdx-syntax`, `pdx-nav`). Those are the author's local tools. The facts stand without them.
