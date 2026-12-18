# Map and Setup

## Setup Files

Keywords: setup, game start, bookmark, setup folder, BOM, roads, save
Related: [Setup Files Reject the UTF-8 BOM](../script/files-and-overrides.md#setup-files-reject-the-utf-8-bom), [Encoding](../script/files-and-overrides.md#encoding), [Encoding by File Type](../script/files-and-overrides.md#encoding-by-file-type), [More Localization Facts](../script/localization.md#more-localization-facts), [Map Files](#map-files), [Sea, Lakes and Ports](#sea-lakes-and-ports), [Locators, Splines and the Map Editor](#locators-splines-and-the-map-editor), [Saves](../testing-and-debugging.md#saves), [Multiplayer "Mismatching Mods"](../testing-and-debugging.md#multiplayer-mismatching-mods), [Launching](../testing-and-debugging.md#launching)

- From 1.4.7 the game reads setup files only from the bookmark's `setup_folder`, which is `main_menu/setup/1337/`. Mod files in `main_menu/setup/start/` no longer load, and the log shows nothing about them (tested 2026-11-10). Put mod setup files in `main_menu/setup/1337/`.
- Setup files must be plain UTF-8 with no BOM, unlike most other script files. Two setup files that loaded without a BOM were rejected by the game once a BOM was added (2026-11-10).
- A later setup file adds to vanilla: its positive building levels and pop sizes stack on top of vanilla's. It silently ignores negative levels, zero levels and negative pop sizes, so a setup file cannot take anything away (tested 2026-09-14). To remove a building or change a pop type, run an effect at game start. Setup fills jobs while the game loads, before `on_game_start`, so a start effect that changes pops must fill the jobs itself.
- `<user dir>/setup/start/*.txt` loads on top of vanilla and every mod in the playset. So a leftover file there acts like a mod that the playset cannot turn off. In one case a stale roads file there put railroads in Mamluk land at every game start. Disabling the mod did not remove them (2026-09-26). When a setup result matches no mod or vanilla file, check `<user dir>/setup/` first.
- Scenario setup places the lowest-level road type on each setup road *(user)*. So a mod that adds a road type at level 0 takes over every starting road. Checks for vanilla types then fail on them: `has_road_of_type_to` with `road_type:gravel_road` returns 0. Such a mod must convert the starting roads to the right types in a game start effect.
- A save stores roads as `road_network={ roads={ {from=<id> to=<id> type=<key>} } }`. Each id is a 1-based index into the save's `locations` list. The save is the ground truth for which road type sits on each link.

## Map Files

Keywords: map, definitions, province owner, split province, locations.png, rivers, ports, adjacencies, projection, coordinates, topography
Related: [Setup Files](#setup-files), [Sea, Lakes and Ports](#sea-lakes-and-ports), [Locators, Splines and the Map Editor](#locators-splines-and-the-map-editor)

- `definitions.txt` holds the hierarchy continent > region > area > province > location, and it takes a UTF-8 BOM. A location's numeric id is its 1-based position in this file, so inserting or moving a location shifts the id of every location after it. `named_locations/00_default.txt` maps each location name to its hex color in `locations.png`.
- A province has one owner. Provinces are always split by owner, so each owner holds its own part *(user)*. A country's `every_province`, then `every_location_in_province`, reaches each owned location exactly once: 20,374 of 20,374 owned locations on a 1739 save, and none of another owner (2026-12-15).
- An area cannot hold a variable: `set_variable` and `has_variable` in area scope log "This scope doesn't support variables". An area can go in a global variable list (tested 2026-12-16).
- The other map data files take no BOM: `default.map`, `location_templates.txt`, `ports.csv`, `adjacencies.csv` and `named_locations/00_default.txt`. A working map mod ships `named_locations/00_default.txt` without a BOM even though the game warns about it.
- `locations.png` must be saved as 8-bit RGB with no transparency, at compression level 7. With other export settings the game sticks in a loading loop that uses up all system memory.
- The game warns at `map.cpp:446`, once per region, about each location smaller than 100 pixels (`MIN_LOCATION_PIXELS`). To fix one, grow it into neighbors on its own side of any river, and do not let those neighbors drop below 100 pixels.
- `rivers.png` is an indexed (palette) image. Index 0 marks a river source, 1 a junction where rivers merge, and 2 a split (drawn yellow). Indexes 3 to 15 are river widths, and vanilla uses 4, 5, 11 and 15. Index 254 is sea and 255 is land.
- `ports.csv` holds one row per port, and a land location has at most one port. The port point must be on a sea pixel next to the land location. Its Y counts from the bottom of the image (8192 - image y). A row whose land no longer touches its sea zone logs `map.cpp:1979 Port ... non-adjacent`.
- `adjacencies.csv` is only for true crossings: two locations that face each other across water, not two on the same bank. A road may run over such a crossing *(user)*.
- The map is 16384 x 8192 pixels in the Gall stereographic projection (`+proj=gall +lon_0=0 +datum=WGS84`). Its bounds in meters are x from -14168660 to 14168660 and y from -5789985 to 8379263.5. A `locations.png` column c maps to the georeferenced column (c + 500) % 16384; rows do not change, and row 0 is north. To convert projected x and y back: lon = x·√2/R and lat = 2·atan(y / (R·(1+√2/2))), with R = 6378137. This matched 12 real cities to within about 0.3 degrees (2026-09-27).
- A map needs at least 256 land locations, 5 provinces, 1 sea location and 1 port.
- Topography types are defined in `in_game/common/topography/00_default.txt`. They are flatland, mountains, hills, plateau, wetlands, ocean, deep_ocean, coastal_ocean, inland_sea, narrows, lakes, high_lakes, salt_pans and atoll. There are also wasteland types for flatland, hills, plateau, wetlands, dune, mesa, mountain and ocean (for example `ocean_wasteland`). Mods can change topography types with `INJECT:`, `TRY_INJECT:` and `REPLACE:`.

## Sea, Lakes and Ports

Keywords: sea zones, lakes, ports, coast, impassable, wasteland
Related: [Setup Files](#setup-files), [Map Files](#map-files), [Locators, Splines and the Map Editor](#locators-splines-and-the-map-editor)

- An area may not mix sea zones and land. The game then logs `area.cpp:635: Area contains both coastal sea and land areas!`. This is a UI bug, not a crash: every location in that area reads as a sea zone on hover. Do not fix it by moving locations to another area in `definitions.txt`. That shifts location ids and breaks road splines (see the spline bullet below).
- An area may mix lakes and land; 237 vanilla areas do. A lake may also share an area with sea zones, as `alaska_sea_zones_area` does.
- Every coastal sea zone needs a port, and a land location has at most one port. A coastal land location without a port logs `map.cpp:790 coastal but has no port setup`. Vanilla still has 2,473 sea zones without a port.
- Sea coastal locations must be noticeably bigger on average than land coastal ones, because the game must fit a dock into the sea tile. When a sea tile is too narrow, `MapObjects.GenerateGameLocators dock` logs `game_object_locators.cpp:993 Unable to generate dock position for location <id>` for each one and then crashes.
- An impassable sea zone does not count as sea for ports. A port into one logs `map.cpp:1993 Location has a port to but target is not sea!`. A land location whose only water neighbor is impassable is not coastal either, so `natural_harbor_suitability` on it logs `location_template.cpp:130`. Vanilla marks unreachable seas (`barents_sea`, `kara_sea`, `norwegian_sea`) by listing them in both `sea_zones` and `impassable_mountains`, with `topography = ocean_wasteland` and no port. Use the same pattern for water that no port can reach.
- A lake needs no port (none of vanilla's 918 lakes has one) and forms no sea mass. A lake shore is not a coast, so `natural_harbor_suitability` on land that touches only a lake logs `location_template.cpp:130`.
- A lake that borders a sea zone logs `map.cpp:727: Location X is a lake but borders sea!`. To fix it, promote the lake to a sea zone: move it from the `lakes` block to `sea_zones`, and give it `topography = narrows climate = oceanic`. Keep it in its vanilla province in `definitions.txt`, so no location id shifts.
- Sea tiles that touch by pixels form one sea mass, so water the ocean cannot reach forms a mass of its own. Landlocked sea masses are legal: vanilla has 7 (the world ocean, the Caspian, four Great Lakes groups and `lake_st_clair`). One map mod with 369 sea masses failed the assertion `SeaMassIndex != UNSET_SEA_MASS_INDEX` at map load. Turning its landlocked water into lakes cut the count to 6 and removed the assertion (2026-09-06).
- A land location that becomes coastal because a sea zone now borders it needs `natural_harbor_suitability` in its location template.

## Locators, Splines and the Map Editor

Keywords: locators, map objects, splines, map editor, console commands
Related: [Setup Files](#setup-files), [Map Files](#map-files), [Sea, Lakes and Ports](#sea-lakes-and-ports)

- Map object locators are in `gfx/map/map_objects/generated_map_object_locators_{city,combat,dock,unit_stack,vfx}.txt`, keyed by location name. Each position is `{ x + 0.5, height, 8192 - y - 0.5 }`, with x and y in `locations.png` pixels. Sea zones get no city locator. The city locator is where the game draws the location's city, so use it as the location's position. A new location or port with no entry logs "The locator for docks must be regenerated" or "combat/unit_stack/vfx is incomplete!". A small map change still runs with those errors.
- Regenerate locators in the console with `MapObjects.GenerateGameLocators <type>`, where the type is city, vfx, combat, unit_stack or dock. The command name is plural, although the game's own error message quotes a singular form that does not exist. Enter one command per line: a pasted block is read as one command and silently does nothing. Then rename each `generated_locators_<type>.txt` to `generated_map_object_locators_<type>.txt`, and also copy vanilla's volcano eruption locator file and `dynamic_game_objects.txt`.
- The spline network (the `.splnet` file that holds road geometry) regenerates from the console: run `SplineNetwork.ClearAssets`, then `SplineNetwork.AppendAssets` (about a minute). The game writes it to `<user dir>/gfx/map/spline_network/`. Move the file out of there, never copy it, because anything left in the user dir loads as if it were a mod. A mod can ship the file at `in_game/gfx/map/spline_network/`.
- The spline network is tied to the map it was made from. The log names its anchors by location name. Yet moving locations in `definitions.txt` made 1,345 of 1,642 vanilla roads log `Could not find spline network strip`. Some others drew the wrong geometry. Regenerate the spline network after every change that moves a location.
- The map editor is needed only for the heightmap and terrain, not for locations, rivers, splines or locators. It needs 32 GB of RAM. The game's own message names the launch option `-mapeditor`; the wiki writes `-map_editor`, and the binary token is `mapeditor`. It does not skip the game load, so it cannot reach the console before a crash during loading. Its console commands include `MapEditor.Menu`, `MapEditor.Tools`, `MapEditor.SplineStrip`, `MapEditor.SplineAdjustment` and `MapEditor.ExportTool`.

## Proximity and Roads

Keywords: proximity, roads, rivers, distance to capital, control, movement cost
Related: [Token Notes](../script/language.md#token-notes), [When Modifiers Take Effect](../script/modifiers.md#when-modifiers-take-effect), [Buildings](economy.md#buildings), [Moving Pops Between Countries: add_pop Merges, Destroy Before Copy](pops.md#moving-pops-between-countries-add_pop-merges-destroy-before-copy), [Cabinet Actions](government-and-estates.md#cabinet-actions)

- Each step between neighboring locations has a base cost, set by country modifiers. A land step costs 40 (`land_cost_on_distance_from_capital`). A land step along a river costs 40 - 28 = 12 in both directions (`land_cost_going_upstream`, `land_cost_going_downstream`). Open sea costs 30 at no maritime presence and 5 at full presence (`sea_cost_on_distance_from_capital`, `sea_cost_on_distance_from_capital_when_maritime`), linear between. A port step costs 40 (`port_cost_distance_from_capital`), less 28 for a river and up to 50% for full harbor capacity. Lakes and straits count as sea, and lakes always have full maritime presence. Frozen water costs 20 (`land_cost_on_frozen_water`).
- A road lowers the land cost in two parts. Every road takes off the country value `road_cost_on_distance_from_capital` (vanilla 20). The road type's `proximity` field takes off more; vanilla uses positive 5, 10 and 15 for the higher tiers. So vanilla gravel, paved, modern and railroad steps cost 20, 15, 10 and 5.
- Negative road `proximity` crashes the proximity map mode. The step cost depends only on `road_cost_on_distance_from_capital` minus the road's `proximity`, and it does not drop below 0. So to make a road cost more than the base, raise `road_cost_on_distance_from_capital` and every road's `proximity` by the same amount. Keep every `proximity` at 0 or above.
- Road and river do not stack: a step along a river with a road uses whichever is cheaper.
- Proximity speed divides the base cost: final cost = base cost / (1 + speed). Positive speed has diminishing returns: +100% halves the cost and +200% cuts it to a third. Negative speed grows fast: -50% doubles the cost and -75% makes it four times as high. Location speed (`local_distance_from_capital_speed_propagation`) and country speed (`global_distance_from_capital_speed_propagation`) add together.
- Terrain applies only to land-to-land steps, not to land-to-sea steps through a harbor. Vegetation proximity speed is ignored on a step along a road or river.
- The capital emits 100 proximity. Each point of proximity at a location gives it +0.75% max control.
- The engine has trouble when proximity sources are created and destroyed over and over, so keep each source in place. To make a source vary, for example with development, give it a fixed base through its rank's `rank_modifier`. Then lower it with a scaled negative location modifier.

## Ranks

Keywords: location rank, rural, city, town
Related: [More AI Building Facts](../ai/building-choice.md#more-ai-building-facts), [Modifiers That Scale for Free](../script/modifiers.md#modifiers-that-scale-for-free)

- The engine tests whether a location is rural in two ways (tested 2026-09-22). The default test checks for the hardcoded rank key `rural_settlement` (GUI `LocationRank.IsDefault`). The city test checks whether the rank lacks `is_established_city = yes` (GUI `LocationRank.IsCity`).
- Almost everything uses the city test: the `*_owned_non_rural_location` and `*_owned_rural_location` iterators, `is_city` (town or higher), and `num_of_non_rural_ports`. Modifier routing uses it too, for build efficiency, migration attraction, city and rural desired pops, and max control.
- `num_of_non_rural` uses the default test. So in a mod whose rural ranks have their own keys, it counts every rural location as non-rural: 1,176 countries passed `num_of_non_rural >= 1` with no towns. Vanilla events that check it and then iterate non-rural locations find none, so their options do nothing. A script value with the same name does not replace it in triggers; the engine only warns that it will "overshadow in some places". In such a mod, count town-or-higher ranks yourself, or use the iterators or `is_city`.
