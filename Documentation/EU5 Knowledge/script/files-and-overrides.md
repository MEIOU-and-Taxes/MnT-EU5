# Files, Encoding and Overrides

## Setup Files Reject the UTF-8 BOM

Keywords: BOM, encoding, setup files, UTF-8
Related: [Encoding](#encoding), [Encoding by File Type](#encoding-by-file-type), [Setup Files](../systems/map-and-setup.md#setup-files), [More Localization Facts](localization.md#more-localization-facts)

Start setup files (`main_menu/setup/start/*.txt` in 1.3, `main_menu/setup/<setup_folder>/*.txt` such as `setup/1337` in 1.4) must not have a UTF-8 BOM. The setup reader logs `Unexpected token: ﻿` and skips the file, so every timed modifier in it silently does not apply. Vanilla setup files have no BOM. This is the one exception to the BOM rule for `.txt` files: write setup files with plain `utf-8` and do not run `pdx-format` on them. Seen 2026-10-01 on 1.3.11 with `99_epbm_starting_maintenance.txt`.

## INJECT Adds Values and Merges Only Modifier Blocks

Keywords: INJECT, REPLACE, override, merge, modifier block, trigger section, production methods, custom_tags, stacking mods
Related: [One Override per Block per Mod](#one-override-per-block-per-mod), [Which Override to Use](#which-override-to-use), [Buildings](../systems/economy.md#buildings), [Production Methods](../systems/economy.md#production-methods)

- INJECT adds to a numeric value that vanilla already has. It does not replace it. `INJECT:market_center = { maximum_stockpile_capacity = 25 }` on a vanilla 25 gives 50.
- This depends on the field. INJECT replaces an estate's `tax_per_pop`: `INJECT:clergy_estate = { tax_per_pop = -17.5 }` on a vanilla 25 removed all clergy tax in a save (tested 1.4.9, 2026-12-03).
- INJECT merges into a sub-block only if the sub-block is a modifier block, for example a building's `market_center_modifier`. Any other sub-block fails: an INJECT into a god's `omens` gives "Already exists: golden_wand_omen". Use REPLACE for those.
- An INJECT into an estate privilege's `country_modifier` adds a second modifier block. The net value is correct, but the tooltip shows two lines for the privilege (for example +5.00% and -2.50%). Use REPLACE to keep one line.
- Two mods that INJECT the same value both apply, so their changes stack. A REPLACE sets the block outright.
- INJECT merges a building's `custom_tags` list. `INJECT:brewery = { custom_tags = { mnt_urban_only } }` keeps the vanilla `guild` tag (tested 1.4.7). Write only the new tags.
- An INJECT cannot override a trigger section (`location_potential`, `allow`) that the vanilla building already has. The engine logs "Trigger section already read earlier" and keeps the vanilla section (tested 1.4.9). Use REPLACE. An INJECT can add a trigger section that vanilla does not have.
- INJECT merges a building's `possible_production_methods` list (tested 1.4.9). A REPLACE must list the vanilla PMs too.
- An INJECT on a script value replaces its whole body. `INJECT:japanese_clan_building_cap = { if = { ... } }` left only the `if`, and the vanilla adds were gone (tested 2026-12-14). Use REPLACE and copy the vanilla body.
- A building's `raw_modifier` scales with building level and input goods access (a building that hires nobody reads access 0, so its raw block gives nothing; see systems/pops.md, "Building `modifier` and `raw_modifier` scaling"). Level scaling alone (tested 1.4.9, 2026-11-28: market_village from level 4 to 5 raised `local_burghers_desired_pop` by its raw 0.01 and `local_laborers_desired_pop` by its raw 0.1). Script reads of `modifier:X` update only on the next game tick.
- The bookmark checks each setup building against `location_potential` before `on_game_start`. A failed check removes the building ("Location X has an invalid building Y"). A trigger that reads game-start script state must pass while that state is not set.
- A location owner change checks each building against `location_potential` again. A failed check removes the building with no log line (tested 1.4.9, 2026-11-28: a noble building with a failing income gate went from level 1 to 0; with a passing gate it kept level 6). Do not put a condition that can turn false in play into `location_potential` of a building that must survive conquest.
- A REPLACE building that keeps vanilla `unique_production_methods` names gives "Unexpected token: =" at the second PM. The engine drops the rest of the block. Give the PMs new names (tested 1.4.7, `glass_guild`).

## One Override per Block per Mod

Keywords: INJECT, TRY_INJECT, REPLACE, duplicate override, crash
Related: [INJECT Adds Values and Merges Only Modifier Blocks](#inject-adds-values-and-merges-only-modifier-blocks), [Which Override to Use](#which-override-to-use), [Buildings](../systems/economy.md#buildings), [Production Methods](../systems/economy.md#production-methods)

All `INJECT:`, `TRY_INJECT:` and `REPLACE:` directives that target the same vanilla block must be one directive in one file. Two files in the same mod that both target a block (for example two `TRY_INJECT:location_base_values`) cause a critical engine failure. Before you add a directive, search the mod for an existing one on that block and add the new values to it.

## Encoding

Keywords: BOM, encoding, UTF-8
Related: [Setup Files Reject the UTF-8 BOM](#setup-files-reject-the-utf-8-bom), [Encoding by File Type](#encoding-by-file-type), [Setup Files](../systems/map-and-setup.md#setup-files), [More Localization Facts](localization.md#more-localization-facts)

All `.txt` and `.yml` files need UTF-8 BOM. `pdx-format` adds it automatically, except in MnT-EU5 where the formatter is banned; there, write files with `utf-8-sig` from a script.

The mod directories sit on a case-insensitive drive. Renaming a file by case only is a write followed by a delete of the same file, which leaves nothing. Go through a temporary name.

## Encoding by File Type

Keywords: BOM, encoding, UTF-8, setup files, map files, gui files, comments
Related: [Setup Files Reject the UTF-8 BOM](#setup-files-reject-the-utf-8-bom), [Encoding](#encoding), [Setup Files](../systems/map-and-setup.md#setup-files), [More Localization Facts](localization.md#more-localization-facts)

- `.txt` script and `.yml` localization files need a UTF-8 BOM. A `.yml` file with no BOM silently fails to load, so the game shows raw loc keys. A script file with no BOM can lose its namespace: in one mod, event `ns.0` registered with ID 0 and then collided with another mod's event as "Duplicated event ID".
- Setup files (pops, cities, development, building_manager, `default.map`, `location_templates.txt`, `named_locations`, `ports.csv`, `adjacencies.csv`) need plain UTF-8 with no BOM. `map_data/definitions.txt` does take a BOM. See "Setup Files Reject the UTF-8 BOM" for what a BOM does to a setup file.
- `.gui` files take no BOM, following the vanilla convention.
- When you join several files into one, remove the BOM from every part after the first. A BOM in the middle of a file breaks the statement after it, which logs "Unknown effect" at that line.
- Vanilla sometimes glues a comment onto a token, as in `religion_group:christian#miaphysite`. A comment starts at any `#` outside a string, so this is harmless while the block spans several lines. If the block is ever collapsed onto one line, everything after the `#`, closing braces included, becomes comment. The parser then derails for the rest of the file: in one mod's copy of a vanilla events file, every event after the collapse stopped registering. The first error, `Unknown trigger type: X near line N`, appears a line or two below the glued `#`. Before you reformat a file, find glued comments (a `#` right after a letter or underscore) and detach them as `token # comment`.

## Which Override to Use

Keywords: override, INJECT, REPLACE, file replacement, shadow vanilla file, events, situations, localization override, load order
Related: [INJECT Adds Values and Merges Only Modifier Blocks](#inject-adds-values-and-merges-only-modifier-blocks), [One Override per Block per Mod](#one-override-per-block-per-mod), [Buildings](../systems/economy.md#buildings), [Production Methods](../systems/economy.md#production-methods), [Events](events-and-on-actions.md#events), [Hooking Into On_Actions](events-and-on-actions.md#hooking-into-on_actions), [Limbo Characters and Garbage Collection](../systems/characters.md#limbo-characters-and-garbage-collection)

- A mod file at the same path and name as a vanilla file replaces that whole vanilla file. Use this when a prefix cannot reach nested content. For example, `REPLACE:` and `INJECT:` on a god log "Already exists: <omen>" and leave the vanilla omen in force. Copying the vanilla gods file to the same mod path and editing it works (tested 2026-09-26). For the same reason, a file that uses `INJECT:` or `REPLACE:` needs a name that differs from the vanilla file. Otherwise it acts as a full file replacement.
- `REPLACE:` does not stop the engine from parsing and checking the vanilla definition. So inline production method names in a replaced building collide with the vanilla ones ("duplicated production method name"). Vanilla errors also still log, such as "Unexpected token: steel" for a removed good, or "Unknown building-type 'steel_mill' to unlock" (2026-09-27). Give production methods inside a replaced building new, mod-prefixed names and their own loc; a maintenance method needs only a name key, because vanilla does not localize those. To remove a vanilla key completely, shadow every vanilla file that names it with a mod file at the same path. A replaced definition keeps using the vanilla loc keys for its name and description, so do not copy them.
- A `REPLACE:` on an advance removes a building unlock in gameplay, but the engine caches `BuildingType.GetAge` while parsing the vanilla advance file first and never clears it; moving a building to an earlier age via `REPLACE:` leaves its UI age badge on the vanilla age (tested 1.4.10, 2026-12-10: `improved_charcoal_maker` moved from Age V `coal_improvements_absolutism` to Age III `blast_furnace` unlocked in Age III in play while displaying Age V). Fixing the UI age badge requires shadowing the vanilla advance file directly.
- A `REPLACE:` value is absolute, while an `INJECT:` adds to the vanilla value. So when you port an INJECT into a REPLACE, the REPLACE value is the vanilla value plus the injected amount. A modifier type that only the mod defines has no vanilla base, so its value ports unchanged.
- `REPLACE:` and `INJECT:` do not work on situations. The game logs "You are trying to inject/replace to a non-existing entry" and drops the situation. Then every file that references it logs "Invalid Situation key". Use a full file override instead: a mod file at the same path and name, with no prefix.
- `REPLACE:` works for scripted relations and script values, as long as the mod file has its own name, such as `mymod_filename.txt`.
- A `REPLACE:` on a road type breaks its identity for `has_road_of_type_to`. Use `INJECT:` to change a vanilla road type.
- Target missing (tested 1.4.10): `REPLACE:` and `INJECT:` log "You are trying to inject/replace to a non-existing entry". `TRY_INJECT:` and `REPLACE_OR_CREATE:` log nothing, and `REPLACE_OR_CREATE:` adds the entry. Use these two for DLC content. A DLC that is installed but turned off still loads its files, so only a missing install shows the error.
- `common/topography/` takes `INJECT:`, `TRY_INJECT:` and `REPLACE:` (2026-09-06).
- A normal top-level database block, such as a calling, privilege or modifier, takes `REPLACE:` and `INJECT:`. Events take neither prefix. To change vanilla events, put the changed events, under their own `namespace`, in a `0000_`-prefixed file so that it loads first. Each changed event logs one harmless "Duplicated event ID" line. The line names the `0000_` file as "New Location", and the game uses that copy (tested 1.4.10, also with the vanilla namespace). To avoid that line, copy the whole vanilla event file to the same mod path and edit the copy. Scripted triggers and effects local to the vanilla file must be inlined or renamed.
- A loc key defined again in any mod loc file overrides the vanilla key; no special folder is needed. Inside one mod, a key in `localization/<language>/replace/` overrides the same key in the mod's other loc files. That is intended, not a duplicate *(user, 2026-09-13)*.
- The engine drops a database entry that has no definition, such as an old modifier, so it needs no cleanup script.
- `supported_game_version` in `metadata.json` takes a pattern such as `1.4.*`.
