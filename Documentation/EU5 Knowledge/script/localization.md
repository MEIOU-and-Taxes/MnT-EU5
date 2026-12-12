# Localization

## Texticons

Keywords: texticon, inline icons, font_icons
Related: [Localization](#localization), [More Localization Facts](#more-localization-facts), [Logging From Script](../testing-and-debugging.md#logging-from-script)

Texticons (`@name!`) are registered in `main_menu/gui/shared/font_icons.gui`. An unregistered name renders nothing with no error logged.

## Localization

Keywords: localization, packed files, vanilla loc
Related: [Texticons](#texticons), [More Localization Facts](#more-localization-facts), [Logging From Script](../testing-and-debugging.md#logging-from-script)

On-disk `localization/` is nearly empty (most content is packed). Grep vanilla localization via the tracker repo.

## More Localization Facts

Keywords: localization, BOM, hot reload, texticon, custom_description, effect localization, game concepts, concept links, location names
Related: [Setup Files Reject the UTF-8 BOM](files-and-overrides.md#setup-files-reject-the-utf-8-bom), [Encoding](files-and-overrides.md#encoding), [Encoding by File Type](files-and-overrides.md#encoding-by-file-type), [Setup Files](../systems/map-and-setup.md#setup-files), [Texticons](#texticons), [Localization](#localization), [Logging From Script](../testing-and-debugging.md#logging-from-script)

- Loc `.yml` files need a UTF-8 BOM. Without it the game skips the file with no error, so every key in it shows as its raw name in game (for example `tbf_events.1.title`).
- In debug mode, changes to an existing loc file hot reload. A brand-new loc file does not load through hot reload: its keys show raw until the game is relaunched.
- Inline icons such as `@gold!` come from `texticon` blocks. The vanilla list is `main_menu/gui/shared/font_icons.gui`, about 291 names; goods register by their own name: vanilla loc uses `@iron!` and `@cloth!`, and `font_icons.gui` has no entry for either. An unregistered `@name!` shows nothing and logs nothing, so a typo leaves a silent blank.
- To add an inline icon, put a top-level `texticon = { icon = <name> iconsize = { texture = "gfx/interface/icons/..." size = { 18 18 } offset = { 2 4 } fontsize = 16 } }` in a new mod `.gui` file. A game concept's icon can be reused this way, because concept textures live under `gfx/interface/icons/`.
- `custom_description = { text = <key> }` looks the key up in `in_game/common/effect_localization/`, not in `.yml` files. Without an entry the engine logs `custom_description effect [ No effect loc <key> ]` at load and shows nothing, even when a `.yml` key of that name exists. An entry maps grammatical persons to ordinary loc keys: `<key> = { global = MY_LOC_KEY first = ... third = ... global_past = ... }`; vanilla `iw_increase_tension_effect_tt` is a template.
- In effect localization, `_neg` variants receive the absolute value, so the sign is lost. Leave them out when the wording is sign neutral (`$VALUE|+$`), and the signed value flows through the main entry.
- Game concepts live in `main_menu/common/game_concepts/`, with display text in the loc keys `game_concept_<name>` and `game_concept_<name>_desc`. A concept's `texture = "x/y"` resolves to `gfx/interface/icons/x/y.dds`.
- `alias = { foo }` in a game concept means "foo is another name for this concept", not "this concept is a child of foo". If two concepts claim the same alias, the last one loaded wins.
- A concept link in loc needs the `|E` suffix: `[concept|E]`, which draws the concept's name as a hoverable link. A modifier's display name can itself be a link: `STATIC_MODIFIER_NAME_my_modifier:0 "[my_concept|E]"`.
- Vanilla does not localize maintenance or requirement production methods (`local_governor_maintenance`, `royal_court_maintenance`, `house_of_parliament_requirements`); they show through the `building_maintenance` category. A renamed copy of such a method needs only a name key, not a `_desc`. Production methods the player chooses get both.
- To find a modifier from its in-game name, search the vanilla loc values: "Proximity Efficiency" is `global_distance_from_capital_speed_propagation`.
- Location display names are in `main_menu/localization/english/location_names/`. A key can differ from the name, so search the display names, including other language files and historical names: Genève is `geneve`, Xàtiva is `jativa`, Dhaka is `bikrampur`, and Seki sits inside `mino`.
- Loc functions cannot follow scope links such as `owner.var:x`. Copy the value into a local variable first, then read it with the literal keyword `SCOPE`: `set_local_variable = { name = my_val value = owner.var:some_var }`, then `[SCOPE.GetLocalVariable('my_val').GetValue]`. `SCOPE.GetLocalVariable` works from any scope, because local variables belong to the effect chain, not to an object.
- `debug_log` and `error_log` strings pass through the loc parser, which treats `:` as structure. A colon in the text logs "Data error in loc string", so separate fields with `|` or spaces.
- Good names are not data system functions, so `[<good>|e]` (for example `[fiber_crops|e]`) logs `Could not find data system function '<good>'` and fails; link goods with `#TOOLTIP:GOODS,<good> $<good>$#!` (tested 1.4.10, 2026-12-09).
- Pop type keys are not game concepts either: `[peasants|e]` logs `Could not find data system function 'peasants'` and fails; use `[ShowPopTypeName('peasants')]` or real concepts such as `[pops|e]` or `[subsistence_agriculture|e]` (tested 1.4.9, 2026-12-11).
- Inside `country_name_construction` localization strings, `ROOT` evaluates to `nullptr` (`Promote 'ROOT' returned nullptr`) and only `$NAME$`, `$ADJ$`, `$RANK$`, `$PREFIX$`, and `$ARTICLE$` are bound; put dynamic `[ROOT.GetCountry...]` promotes in `country_ranks.txt` (`country_flavor`) `<key>_prefix` loc keys and interpolate them via `$PREFIX$` (tested 1.4.9, 2026-12-11).
- Localization keys share a 32-bit FNV hash namespace, so unrelated long keys can collide with vanilla keys (for example `country_name_construction_mnt_tc_portuguese` collided with vanilla `long_island_coast` at hash `698681055`); rename the colliding mod key if a random vanilla string breaks (tested 1.4.9, 2026-12-11).
- `\n` inside a `.gui` widget's `raw_text = "..."` prints literal `\n`; put multi-line tooltip strings in `.yml` localization (`text = "KEY"`) so `\n` renders real line breaks and `[Location.GetName]` renders as an interactive hoverable link (tested 1.4.9, 2026-12-11).
