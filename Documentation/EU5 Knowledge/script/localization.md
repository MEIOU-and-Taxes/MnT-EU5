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

- Loc `.yml` files need a UTF-8 BOM, or they fail to load and keys show raw.
- A new loc file does not load through hot reload; it needs a relaunch. Changes to existing loc files hot reload in debug mode.
- Inline icons (`@gold!`) come from `texticon` blocks. The vanilla list is `main_menu/gui/shared/font_icons.gui` (about 291 names). Goods seem to register by name. An unregistered `@name!` shows nothing and logs nothing.
- `custom_description = { text = <key> }` looks the key up in `in_game/common/effect_localization/`, not in `.yml`. Without an entry the engine logs "No effect loc <key>" and shows nothing. `_neg` variants receive the absolute value; leave them out when the wording is sign neutral (`$VALUE|+$`).
- Game concepts live in `main_menu/common/game_concepts/`. `alias = { foo }` means "foo is another name for this concept", not "this is a child of foo"; if two concepts claim one alias, the last loaded wins. A concept link in loc needs the `|E` suffix: `[concept|E]`. A concept's `texture = "x/y"` resolves to `gfx/interface/icons/x/y.dds`.
- Vanilla does not localize maintenance or requirement production methods (`local_governor_maintenance` and others); they show through the `building_maintenance` category.
- To find a modifier from its in-game name, search vanilla loc ("Proximity Efficiency" is `global_distance_from_capital_speed_propagation`).
- Location display names are in `main_menu/localization/english/location_names/`. Keys can differ from names (Genève is `geneve`; Dhaka is `bikrampur`).
- Loc functions cannot follow scope links. Copy the value into a local variable first.
