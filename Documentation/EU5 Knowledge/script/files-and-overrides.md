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

- `.txt` script and `.yml` localization need a UTF-8 BOM. Without it the engine may skip the file, show raw loc keys, or misread the namespace (an event `ns.0` registered with ID 0).
- Setup files (pops, cities, development, building_manager, `default.map`, `location_templates.txt`, `named_locations`, `ports.csv`, `adjacencies.csv`) need plain UTF-8 with no BOM. `map_data/definitions.txt` does take a BOM.
- `.gui` files take no BOM (vanilla convention).
- When you join several files into one, remove the BOM from every part after the first. A BOM in the middle of a file breaks the next statement ("Unknown effect").
- Vanilla sometimes glues a comment onto a token (`religion_group:christian#miaphysite`). If that block is ever collapsed onto one line, everything after the `#`, closing braces included, becomes comment, and the parser derails for the rest of the file.

## Which Override to Use

Keywords: override, INJECT, REPLACE, file replacement, shadow vanilla file, events, situations, localization override, load order
Related: [INJECT Adds Values and Merges Only Modifier Blocks](#inject-adds-values-and-merges-only-modifier-blocks), [One Override per Block per Mod](#one-override-per-block-per-mod), [Buildings](../systems/economy.md#buildings), [Production Methods](../systems/economy.md#production-methods), [Events](events-and-on-actions.md#events), [Hooking Into On_Actions](events-and-on-actions.md#hooking-into-on_actions), [Limbo Characters and Garbage Collection](../systems/characters.md#limbo-characters-and-garbage-collection)

- A mod file at the same path and name as a vanilla file replaces that vanilla file. Use this when a prefix cannot reach nested content (for example a god's `omens`). A file that uses `INJECT:` or `REPLACE:` must have a different name from the vanilla file, or it acts as a full file replacement.
- `REPLACE:` keeps the vanilla parse. The engine still reads and checks the vanilla definition, so inline production method names collide ("duplicated production method name") and unlock errors for missing types still log. Give production methods inside a replaced building new names and their own loc. A replaced definition keeps resolving vanilla loc keys for its name and description.
- A REPLACE value is absolute; an INJECT adds to vanilla. When you port an INJECT into a REPLACE, the REPLACE value is vanilla plus the injected amount. A modifier type that only the mod defines has no vanilla base, so its value ports as is.
- `REPLACE:` and `INJECT:` fail for situations ("You are trying to inject/replace to a non-existing entry"); the situation is dropped and every reference errors.
- `REPLACE:` works for scripted relations and script values when the mod file has its own name.
- REPLACE on a road type breaks its identity for `has_road_of_type_to`. Use INJECT.
- `common/topography/` takes `INJECT:`, `TRY_INJECT:` and `REPLACE:`.
- Events take neither prefix. Put the changed events, under their own `namespace`, in a `0000_`-prefixed file that loads first. Each gives one harmless "Duplicated event ID" line. File-local scripted triggers and effects must be inlined or renamed.
- Localization has no `replace/` folder in EU5. A duplicate loc key in any mod loc file overrides vanilla.
- A database entry that has no definition (an old modifier, for example) is dropped by the engine. You do not need cleanup script for it.
- `metadata.json` `supported_game_version` takes a pattern such as `1.4.*`.
