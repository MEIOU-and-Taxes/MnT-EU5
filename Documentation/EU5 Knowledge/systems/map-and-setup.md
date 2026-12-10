# Map and Setup

## Setup Files

Keywords: setup, game start, bookmark, setup folder, BOM, roads, save
Related: [Setup Files Reject the UTF-8 BOM](../script/files-and-overrides.md#setup-files-reject-the-utf-8-bom), [Encoding](../script/files-and-overrides.md#encoding), [Encoding by File Type](../script/files-and-overrides.md#encoding-by-file-type), [More Localization Facts](../script/localization.md#more-localization-facts), [Map Files](#map-files), [Sea, Lakes and Ports](#sea-lakes-and-ports), [Locators, Splines and the Map Editor](#locators-splines-and-the-map-editor), [Saves](../testing-and-debugging.md#saves), [Multiplayer "Mismatching Mods"](../testing-and-debugging.md#multiplayer-mismatching-mods), [Launching](../testing-and-debugging.md#launching)

- From 1.4.7 the game reads setup only from the bookmark's `setup_folder`, `main_menu/setup/1337/`. Mod files in `main_menu/setup/start/` no longer load. Setup files take no BOM.
- A later setup file adds positive building levels and pops on top of vanilla, and ignores negative or zero levels and negative pop sizes. To take something away, use an effect at game start.
- `<user dir>/setup/start/*.txt` loads on top of vanilla and every mod. Leftover files there act like a mod.
- Scenario setup places the lowest-level road type on each setup road. A mod that adds a level-0 road type takes over all starting roads.
- In saves, roads are `road_network={ roads={ {from=<id> to=<id> type=<key>} } }`, with 1-based ids into the save's `locations` list.

## Map Files

Keywords: map, definitions, locations.png, rivers, ports, adjacencies, projection, coordinates, topography
Related: [Setup Files](#setup-files), [Sea, Lakes and Ports](#sea-lakes-and-ports), [Locators, Splines and the Map Editor](#locators-splines-and-the-map-editor)

- `definitions.txt` holds the continent > region > area > province hierarchy and takes a BOM. A location's numeric id is its 1-based position in that file. `named_locations/00_default.txt` maps names to colors.
- `locations.png` must be 8-bit RGB, no transparency, compression level 7. Wrong settings put the game in a loading loop that eats all memory. `map.cpp:446` warns about locations under 100 pixels.
- `rivers.png` is indexed: 0 source, 1 junction, 2 yellow, 4/5/11/15 river widths, 254 sea, 255 land.
- `ports.csv`: one port per land location; the point must be on a sea pixel next to land, with Y from the bottom (8192 - image y). `adjacencies.csv` is for true crossings only.
- The map is 16384 x 8192 in Gall stereographic (`+proj=gall +lon_0=0 +datum=WGS84`), bounds x ±14168660, y -5789985 to 8379263.5 m. A `locations.png` column maps to the georeferenced column (col + 500) % 16384; row 0 is north. Inverse: lon = x·√2/R, lat = 2·atan(y / (R·(1+√2/2))), R = 6378137.
- Minimum map: 256 land locations, 5 provinces, 1 sea location, 1 port.
- Topography values are in `in_game/common/topography/00_default.txt`.

## Sea, Lakes and Ports

Keywords: sea zones, lakes, ports, coast, impassable, wasteland
Related: [Setup Files](#setup-files), [Map Files](#map-files), [Locators, Splines and the Map Editor](#locators-splines-and-the-map-editor)

- Areas may not mix sea and land; they may mix lakes and land (237 vanilla areas do).
- Every coastal sea zone needs a port. A land location has at most one port. Sea coastal locations must be noticeably bigger than land ones, or docks cannot fit.
- An impassable sea zone is not sea for ports. Vanilla lists such zones in both `sea_zones` and `impassable_mountains`, typed `ocean_wasteland`, with no port.
- A lake needs no port and forms no sea mass. A lake that borders sea logs "is a lake but borders sea"; make it a sea zone (`topography = narrows`).
- Sea tiles not connected by pixels to any sea mass fail the `SeaMassIndex` assertion. Land that becomes coastal needs `natural_harbor_suitability`.

## Locators, Splines and the Map Editor

Keywords: locators, map objects, splines, map editor, console commands
Related: [Setup Files](#setup-files), [Map Files](#map-files), [Sea, Lakes and Ports](#sea-lakes-and-ports)

- Map object locators live in `gfx/map/map_objects/generated_map_object_locators_{city,combat,dock,unit_stack,vfx}.txt`, keyed by location name. Position: `{ x + 0.5, height, 8192 - y - 0.5 }`. Sea zones get no city locator. The city locator is the canonical position.
- Regenerate them in the console with `MapObjects.GenerateGameLocators city|vfx|combat|unit_stack|dock` (plural, though the error message says otherwise), then rename `generated_locators_<t>.txt` to `generated_map_object_locators_<t>.txt`.
- The spline network regenerates from the console: `SplineNetwork.ClearAssets`, then `SplineNetwork.AppendAssets` (about a minute). Move the `.splnet` out of `<user dir>/gfx/map/spline_network/`. It is tied to its map; anchors are location names.
- The map editor (`-map_editor`, binary token `mapeditor`) needs 32 GB of RAM and is needed only for heightmap and terrain. It does not skip the game load.

## Proximity and Roads

Keywords: proximity, roads, rivers, distance to capital, control, movement cost
Related: [Token Notes](../script/language.md#token-notes), [When Modifiers Take Effect](../script/modifiers.md#when-modifiers-take-effect), [Buildings](economy.md#buildings), [Moving Pops Between Countries: add_pop Merges, Destroy Before Copy](pops.md#moving-pops-between-countries-add_pop-merges-destroy-before-copy), [Cabinet Actions](government-and-estates.md#cabinet-actions)

- Road `proximity` reduces the distance-to-capital cost (vanilla roads use positive 5, 10, 15). Negative road proximity crashes the proximity map mode.
- Road and river do not stack: proximity uses the better one. Along a river land costs 12 (40 - 28) both ways. Open sea costs 30 at no maritime presence, 5 at full.
- Proximity speed divides the base cost: cost / (1 + speed). +100% halves it; -50% doubles it.
- Terrain applies only to land-to-land moves. Vegetation is ignored along a road or river.
- The capital emits 100. Each point of proximity gives +0.75% max control at the destination.
- The engine has trouble when proximity sources are created and destroyed over and over. Keep a source in place.

## Ranks

Keywords: location rank, rural, city, town
Related: [More AI Building Facts](../ai/building-choice.md#more-ai-building-facts), [Modifiers That Scale for Free](../script/modifiers.md#modifiers-that-scale-for-free)

- The engine treats a location as rural in two ways: its rank key is `rural_settlement` (GUI `LocationRank.IsDefault`), or its rank lacks `is_established_city = yes` (`LocationRank.IsCity`).
- `num_of_non_rural` uses the first test.
