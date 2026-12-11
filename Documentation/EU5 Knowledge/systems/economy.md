# Economy: Markets, Trade, Buildings and Prices

## Building Prices, Prices, and Goods Demands

Keywords: prices, construction cost, construction demand, goods demand, building price
Related: [Prices, Demand and Markets](#prices-demand-and-markets), [Markets and trade](#markets-and-trade), [Buildings](#buildings), [Production Methods](#production-methods), [Building obsolete](#building-obsolete), [AI building choice](../ai/building-choice.md#ai-building-choice), [Estate buildings](government-and-estates.md#estate-buildings)

These are separate systems. They do not replace each other. A building type can use all of them at once.

| Thing | Where | What it is |
|-------|-------|-----------|
| Price | `in_game/common/prices/` | A named one-time payment for an action: gold, manpower, stability and others |
| Building price | `price = <price>` in a building type | The price the builder pays to build the building |
| Construction demand | `construction_demand = <goods demand>` in a building type | The goods the construction needs. It is not the price |
| Goods demand | `in_game/common/goods_demand/` | A named bundle of goods with a demand category |
| Production method inputs | inside `possible_production_methods` or `unique_production_methods` | The goods a working building uses. The method has its own `category` |
| Market price of a goods | the market | The price of one good in a market. It is not a price object |

Sources: `in_game/common/prices/readme.txt`, `in_game/common/building_types/readme.txt`, vanilla 1.4.9.

### Price objects

A price is a block in `in_game/common/prices/`. The readme lists the fields: `gold`, `scaled_gold`, `gold_per_pop`, `manpower`, `sailors`, `stability`, `prestige`, `government_power` and others, plus `min`, `min_scale` and `max_scale`.

Many systems use prices: buildings, roads (`build_paved_road`), RGO expansion (`expand_rgo_farming`), privileges, and diplomacy.

Every price has these parts. Vanilla and the mod both follow this pattern (example: `build_price_farming_village` in MnT):

1. The block: `my_price = { gold = 100 }`.
2. A modifier type `my_price_cost_modifier` with `color = bad`, `percent = yes`, `category = country`.
3. An icon for that modifier in `modifier_icons`.
4. Localization: `my_price: "..."` and `MODIFIER_TYPE_NAME_my_price_cost_modifier: "$my_price$"`.

### Building price

A building type sets its price with `price = <price>`. The readme says "cost of creating the building". Other price fields:

- `destroy_price = <price>`: the price to destroy the building.
- `increase_per_level_cost = <fraction>`: each new level costs this much more. 0.5 = 50% more.

Most vanilla buildings (474 of 491) have no `price` field. The engine then uses an age price:

| Age | `p_building_age_*` | `p_expensive_building_age_*` |
|-----|------|------|
| Traditions | 50 | 200 |
| Renaissance | 100 | 400 |
| Discovery | 200 | 800 |
| Reformation | 400 | 1600 |
| Absolutism | 800 | 3200 |
| Revolutions | 1200 | 5000 |

The gold comes from the script values `build_price_age_of_*` and `expensive_build_price_age_of_*` (`main_menu/common/script_values/default_values.txt`). The building field `expensive = yes` selects the expensive column. The age of the advance that unlocks the building selects the row.

Values measured with `building_type.building_base_cost_in_gold` (1337, MnT):

| Building | Facts | Price |
|----------|-------|-------|
| castle, royal_court | `expensive = yes`, age 1 advance | 200 |
| dock | age 2 advance | 100 |
| marketplace, mnt_wealth_rubble | no advance, not expensive | 50 |
| mnt_wealth_clear_rubble | `price = mnt_wealth_clear_rubble_price` (gold 100) | 100 |
| cathedral | `price = expensive_estate_building` (gold 400) | 400 |
| RGO_building_wheat (MnT) | `price = expand_rgo_farming` (gold 100), `increase_per_level_cost = 0.1` | 100 at level 3 |

A `price` field overrides the age table, also on a building with `expensive = yes` (cathedral). Always read the building's own `price` field first.

`building_base_cost_in_gold` (link, building_type to value) returns the gold of the base price. It does not include `increase_per_level_cost`: the level 3 wheat field still reads 100.

### Construction demand

`construction_demand = <goods demand>` names a goods demand block with `category = building_construction`. The readme says "what goods are required during construction". It is not the price of the building.

Vanilla has reusable blocks in `in_game/common/goods_demand/building_construction_costs.txt`, for example `farm_constructions = { lumber = 0.2 }`. Use one of them before you write a new block.

### Goods demand categories

`in_game/common/goods_demand_category/00_default.txt` lists the categories: `ship_maintenance`, `ship_construction`, `ship_repair`, `regiment_maintenance`, `regiment_construction`, `building_maintenance`, `guild_input`, `workshop_input`, `manufactory_input`, `mills_input`, `building_construction`, `government_activities`, `pop_needs`, `special_demands`.

### Not verified

- How the goods of a construction demand turn into money or time.

## Markets and trade

Keywords: markets, trade, trade capacity, burghers, transport cost, tax base
Related: [Building Prices, Prices, and Goods Demands](#building-prices-prices-and-goods-demands), [Prices, Demand and Markets](#prices-demand-and-markets), [Buildings](#buildings), [Production Methods](#production-methods), [Building obsolete](#building-obsolete), [AI building choice](../ai/building-choice.md#ai-building-choice), [Estate buildings](government-and-estates.md#estate-buildings)

User explanation, 2026-10-28. Exact formulas are not relevant for design work.

- Each location belongs to one market. A location puts its produced goods into the market stockpile.
- Goods in the market go to one of three uses: they stay in the stockpile, production methods in the market consume them as inputs, or merchants trade them to other markets.
- Merchant capacity limits trade between markets. The localization calls it "trade capacity".
- Market access is a throughput multiplier on building production methods: (inputs a + b = output c) x market_access. It does not apply to vanilla RGOs.
- Market access also sets priority. Locations with higher market access pick from the available goods first for their production methods.
- A location joins the market with the highest score: potential market access to that market + that market's attraction - protection. Protection applies only when the market is foreign.
- Attraction has no other effect. The economy and the player do not use it. Its only function is to move locations between markets. Because it adds to access in the score, each point of attraction lets a market take a location that has that much less access to it.
- The market buys all goods produced in it, at the current price (user explanation, 2026-10-29). Oversupply lowers the price, but the price has a floor well above zero, and all of the output is still paid for. An RGO has no inputs, so it always earns money, even with no demand. relative_raw_material_price below 0 means supply exceeds demand. Most RGOs are below 0 most of the time (82% of owned producers in a 1337 game). DMSD's RGO productivity penalty removes that excess share of output, as if the workers leave.

### Trade capacity cost (measured in game, 1.4.5, 2026-10-28)

- Capacity used by a trade = amount x goods transport weight x (1 + max(0, route cost - trade_range) / MERCHANT_DISTANCE_COST_DIVISOR). 654 of 665 trades matched the tooltip route cost within 3%.
- Script can measure it per trade: trade_capacity / (trade_volume x Goods.GetTransportWeight) gives the distance multiplier.
- The route cost depends on the owner country (its trade efficiency modifiers), not only on the two markets.
- Each change between land and boat adds TRADE_PORT_COST x 5 to the route cost. Harbors lower it.
- TRADE_SEA_MULTIPLIER scales the sea part of every path in a new game (0.1 against vanilla 0.3 gives exactly one third). An earlier test showed no effect because Happy's Bugfixes `hb_defines.txt` sets it to 0.2 and loads after `01_dws_defines.txt`. Define files load in name order, so the last file wins. The trade_sea_efficiency modifier also divides the sea part of the route by (1 + value).
- At game start about 75% of trades already pay distance cost (base trade_range 300, divisor 800). About 8% of sea trades change between land and boat more than twice.
- Midgame (user's 1573 Byzantium save, vanilla values): trade range advances raise range to about 1050, so only about 20% of goods move past range. The world uses 76% to 89% of its merchant capacity. Early game and midgame need separate tests for any trade capacity change.
- The save stores the path and cost of every market pair (trade_path_manager, market_pair_costs: path, trade_port_cost, trade_sea_cost, trade_land_cost, cost). The game builds this table at game start. Loading a save keeps the old table, so TRADE_PORT_COST and the TRADE_PATH_* defines change nothing in an existing save (tested: port cost 30, 60, 100 and 150 gave identical route costs on a 1573 save). create_market does not rebuild the old pairs. Test path defines only in a new game.
- Route cost = (trade_port_cost + trade_sea_cost / (1 + trade_sea_efficiency) + trade_land_cost) x MERCHANT_ROUTE_COST_MULTIPLIER (5). trade_port_cost is TRADE_PORT_COST per change between land and boat. The pair "cost" field is the same sum x TRADE_PATH_TRAVEL_COST_MULT (10), without sea efficiency.
- New game path tables (15006 pairs): at TRADE_PORT_COST 5, 17% of pairs have 3+ sea legs and 54% cross land between two sea legs. At 30: 0% and 35%, route cost x1.20. At 60: 28%, x1.45. At 100: 17%, x1.75. Suez is about two thirds of the crossings left at 30; Tehuantepec stays even at 100.
- The flat trade_range of advances uses INJECT add semantics: INJECT trade_range = -125 on a 250 advance gives 125 (measured: BYZ 1050 vanilla, 525 with all three age advances halved).

### Burgher trade, transport cost and tax base (exe 1.4.9 and game, 2026-12-02)

Each fact names how it was confirmed.

**Burgher trades**
- Burgher trades are not trade objects. The 1737 save holds 6,522 trades in `trade_manager`, all with an owner. Burgher flows exist only as `BurgherTrades` lines in market `supplied`, `demanded` and `taken` (save read). `every_export`, `every_import` and `every_trade` cannot reach them.
- Capacity per location = base x (1 + `local_trades_per_burgher` + owner `global_trades_per_burgher`). The engine drops a location at 0 or less (decoded, 0x143241a70). `global_trades_per_burgher = -100` turns burgher trade off for a country (decoded; the modifier read -100 in game).
- Burgher profit = `TRADE_BURGHER_PROFIT_SCALE` (0.1) x (price gap x volume - export and import tariffs), when positive (decoded; not checked against one trade in game).
- Burgher trades pay no transport cost. Frida, 2 months in 1345: 0 of 144,809 transport cost calls ran during the burgher trade function, on any thread. Control: 2,936 burgher payouts counted in the same window.
- The payout goes to the location whose burghers supplied the capacity (decoded).

**Merchant trade transport cost**
- Transport cost = `MERCHANT_MAINTENANCE_COST` x the trade's capacity / (1 + an owner modifier clamped at -95%) (decoded, 0x1434e6550). The modifier ID is not decoded. This function is the only reader of the define.
- `trade_profit` is profit, so it is already net of transport cost *(user)*.
- Per market in script: `every_market_in_world` > `every_export`, keyed by `capacity_market`. Each trade is exactly one market's export.

**Tax base**
- `location_potential_tax_base` reads location field +0x11d0, and `location_tax_base` reads +0x11d8 (decoded trigger evaluators). The payout routine adds the full amount to +0x11d0 and amount x control to +0x11d8.
- Potential tax base stays the same all month and changes only on the 1st (daily game samples, 1345).
- Potential tax base at a month tick = last month's sum of `building_profit` over `every_buildings_in_location` + burgher trade profit (1487 save, 3,926 locations). With burgher trade off, the two sides match to 0.001. `building_profit` already includes building levels.
- Burgher trade was about 1% of potential tax base in the 1487 save (countries with 150+ locations). 425 of 3,926 locations earned more than 0.05. It reached 60% to 74% of potential tax base in small trade posts (Manigango, Onyuu, Batang).
- Burgher trade per location in script = potential tax base - last month's cached `building_profit` sum. Not tested: whether a monthly on_action reads `building_profit` before or after the engine update.

## Building obsolete

Keywords: obsolete, building upgrade, replacement, on_built
Related: [Building Prices, Prices, and Goods Demands](#building-prices-prices-and-goods-demands), [Prices, Demand and Markets](#prices-demand-and-markets), [Markets and trade](#markets-and-trade), [Buildings](#buildings), [Production Methods](#production-methods), [AI building choice](../ai/building-choice.md#ai-building-choice), [Estate buildings](government-and-estates.md#estate-buildings)

- A building with `obsolete = X` replaces one level of X when one of its levels is built. Do not add script that removes the X level again. (The user, 2026-11-25. A test with `construct_building = { instant = yes }` gave misleading results.)
- The engine applies the obsolete replacement after `on_built`, and it reads the new building. If `on_built` destroys the building (`destroy_building = root`), the replacement does nothing. All construction paths go through it: player, AI, `construct_estate_building` and script `construct_building` (tested 2026-11-29 with `mnt_wealth_clear_rubble`). A building that must remove itself after it is built uses `remove_if = { building_level > 0 building_levels_under_construction = 0 }`. `remove_if = { always = yes }` also removes a level under construction, so that level never finishes.

## Buildings

Keywords: buildings, levels, building modifier, raw_modifier, max_levels, employment, allow, location_potential, construction cost, construct_building, estate buildings, setup buildings
Related: [Token Notes](../script/language.md#token-notes), [When Modifiers Take Effect](../script/modifiers.md#when-modifiers-take-effect), [Proximity and Roads](map-and-setup.md#proximity-and-roads), [Moving Pops Between Countries: add_pop Merges, Destroy Before Copy](pops.md#moving-pops-between-countries-add_pop-merges-destroy-before-copy), [INJECT Adds Values and Merges Only Modifier Blocks](../script/files-and-overrides.md#inject-adds-values-and-merges-only-modifier-blocks), [One Override per Block per Mod](../script/files-and-overrides.md#one-override-per-block-per-mod), [Which Override to Use](../script/files-and-overrides.md#which-override-to-use), [Production Methods](#production-methods), [Building Prices, Prices, and Goods Demands](#building-prices-prices-and-goods-demands), [Prices, Demand and Markets](#prices-demand-and-markets), [Markets and trade](#markets-and-trade), [Building obsolete](#building-obsolete), [AI building choice](../ai/building-choice.md#ai-building-choice), [Estate buildings](government-and-estates.md#estate-buildings)

- A building's `modifier` block applies once per built level *(user)*. Levels still under construction do not apply it yet *(user)*.
- `raw_modifier` is not a plain level count: it scales with staffing or input access (see the INJECT notes on the script language page). A one-level production building gave 0.85 or 0 of its `raw_modifier` line (tested 2026-10-03). For an exact level count, read `"location_building_level(building_type:X)"` in a script value.
- Lowering `max_levels` below the levels already built removes nothing; the built levels stay *(user)*.
- A building's skill and expertise use always equals its employment: 1 per 1,000 workers. There is no separate use amount or conversion rate to tune. To change what a building uses, change its `employment_size`.
- `allow` is the country gate (can the country see the building), and `location_potential` is the placement gate. Both run at location scope, with `scope:actor` set to the building country when a country builds. `country_potential` is the gate at country scope.
- When script calls `can_build_building`, for example in a setup data dump, `scope:actor` is unset. So an `allow` that reads `scope:actor.modifier:X` fails: the log shows "Undefined event target 'actor'", and the building reads as not buildable (2026-09-15). Read `owner.modifier:X` instead, or save the owner as the actor first with `owner = { save_temporary_scope_as = actor }`.
- `increase_per_level_cost = <fraction>` is a building type field that makes each level cost more than the last. Vanilla uses 0.5 in town buildings and 0.2 to 1 in unique buildings. Construction through `construct_building` applies it; the `construct_estate_building` charge does not (1.4.9). A negative `local_build_buildings_efficiency` per building level is a different mechanic: it raises the cost of every building in the location.
- `construct_building` at location scope starts any building and takes `cost_multiplier` and `demand_multiplier`.
- `construct_road` (country scope) charges 100 to 200 gold for a gravel link when construction starts, not over the build. A script that checked only for gold above 50 before it built roads tripled world loans in 3 years.
- `construct_estate_building` makes the estate pay, but it does not make the building estate-owned. A building is an estate building only when its type is an estate building type. An estate-funded building of another type has no estate owner and no `estate_type`, so an `on_built` check for `estate_type` never fires. To know which builds an estate funded, record that in your own script when the build starts.
- Setup placements that fail `location_potential` at bookmark start are removed with `initialize_from_bookmark.cpp:398 "invalid building"`. The building type field `allow_wrong_startup = yes` keeps them, but it does not cover rank flags.
- A building's rank flag can be `setup_only` as well as yes or no (vanilla cathedral: `town = setup_only`). The building may exist at that rank from setup, but nobody can build a new one there. This also silences `building_manager.cpp:66 "cannot be built in X but one exists"`, which `allow_wrong_startup` does not.
- `can_build_building = building_type:X` evaluates `country_potential` first, so pre-checking buildability before setting a country variable gated in `country_potential` always returns false (tested 1.4.10, 2026-12-11).
- Foreign buildings (`is_foreign = yes`) gated via `allow = { owner ?= { ... } }` instead of `stronger_power_projection = yes` emit a benign startup warning at `building_type.cpp:2677`; construction still works normally (tested 1.4.10, 2026-12-10).

## Production Methods

Keywords: production methods, slots, input fill, profit check, debug_max_profit, setup
Related: [INJECT Adds Values and Merges Only Modifier Blocks](../script/files-and-overrides.md#inject-adds-values-and-merges-only-modifier-blocks), [One Override per Block per Mod](../script/files-and-overrides.md#one-override-per-block-per-mod), [Which Override to Use](../script/files-and-overrides.md#which-override-to-use), [Buildings](#buildings), [Building Prices, Prices, and Goods Demands](#building-prices-prices-and-goods-demands), [Prices, Demand and Markets](#prices-demand-and-markets), [Markets and trade](#markets-and-trade), [Building obsolete](#building-obsolete), [AI building choice](../ai/building-choice.md#ai-building-choice), [Estate buildings](government-and-estates.md#estate-buildings)

- A building lists its methods in `possible_production_methods` blocks. Each block is one slot, and a building may repeat the block. This works the same as `unique_production_methods`; only the place where the methods are defined differs *(user)*. All slots run, and one slot cannot depend on another slot's choice *(user)*.
- `REPLACE:` on a building does not remove the vanilla building's inline methods from the global method table. So a mod method that reuses one of those names logs "duplicated production method name". Give mod methods their own names.
- Setup files cannot name a method, so setup buildings start on the first method of each list. To start a building on another method, switch it after the game starts with `set_production_method`.
- `every_production_method_of_building` and `ordered_production_method_of_building` visit only the active methods, not the candidates. `set_production_method = production_method:X` works on a building scope, for example inside `every_buildings_in_location`. To price a method the building does not run, use `production_method:X = { value = "production_method_profit(prev)" }` with `prev` set to a building. It returns the monthly profit per level of X at that building's market.
- A building's input fill is the lowest fill among its inputs, so one missing input stops it. A mill that lacks only its 0.025 lumber has fill 0 and makes nothing. A construction that lacks one good also gets input 0 and makes no progress. With parallel lines, each line has its own fill (see "Parallel production lines").
- Input amounts below 0.01 count as absent in the engine's profit check. Methods with 0.006 to 0.009 logistics reported the markup they would have without logistics, for example 23.64% instead of 19.9%. An amount of 0.0108 counted normally (2026-09-28). Do not add an input below 0.01.
- `debug_max_profit` is an equality check, not a cap. The engine compares it with the method's markup at base prices. When they differ by more than one point, it logs "Production method profit out of range" ("has too small a profit at X%, should be Y% +-1%"). So set it to the intended markup. A method with a negative markup always logs "too small a profit at X%, should be at least 0.00%" (`production_methods.cpp:540`), even with a negative `debug_max_profit`. A method with no input goods is not checked.

## Prices, Demand and Markets

Keywords: prices, construction price, price object, demand, temporary demand, stockpile, goods prices, markets, regional demand, artists, minting, inflation
Related: [Markets Cannot Hold Variables](../script/language.md#markets-cannot-hold-variables), [Variables and Scopes](../script/language.md#variables-and-scopes), [Building Prices, Prices, and Goods Demands](#building-prices-prices-and-goods-demands), [Markets and trade](#markets-and-trade), [Buildings](#buildings), [Production Methods](#production-methods), [Building obsolete](#building-obsolete), [AI building choice](../ai/building-choice.md#ai-building-choice), [Estate buildings](government-and-estates.md#estate-buildings), [More Pop Facts](pops.md#more-pop-facts)

- A building's construction price comes only from its `price` object. Without one, it is the price of the age that unlocks the building (`p_building_age_N`, with gold from `build_price_age_of_<age>`). That price is fixed *(user)*: a later age does not raise it. `construction_demand` is a separate goods demand during construction and does not change the price.
- A price object's `gold` takes only a constant or a named constant. A script value with conditions logs "Matching scriptvalue [...], but of wrong type", and the price reads 0.
- A price takes any currency, written like gold (vanilla uses `political_influence = 20`); the list in `common/prices/readme.txt` is not complete. A price reads the modifier `<price_key>_cost_modifier`, but the mod must define that modifier type, or the game logs "Missing modifier type for price". `pay_scaled_price = { price = price:x scale = N }` charges a price scaled by N.
- The engine weights each construction good by its amount in the construction demand. A plain average of the goods' price ratios is exact only for one-good demands or equal amounts. For five multi-good demands, such as `manufactory_construction` and `mill_construction`, the plain average came out 25% to 59% too high. Script cannot read the amounts of a construction demand, so an exact estimate needs the amounts copied into one script value per demand.
- Construction demands its whole goods basket every month. The market stockpile lets parallel constructions use more than the market makes. In a shortfall the stockpile cannot refill, so once it runs dry, construction gets only the surplus of those goods counted before temporary demand *(user)*. To explain slow construction in a shortage, check the production surplus and the stockpile of the construction goods.
- Temporary demand is filled last, after building inputs, pop needs and every other demand (developer statement) *(user)*. Do not infer the fill order from the taken and demanded ratios in a save. Buildings buy through their location's market access, so a building can be short while temporary demand in the same market is full. A save lists each market's demanded and taken goods by source (Pops, Temporary, Building, Trade) under `market_manager`.
- Vanilla goods `default_market_price` values are round steps of 0.25, such as 0.75, 1.0, 1.25 and 3.25; 0.25 is the smallest step *(user)*.
- Vanilla keeps ore and refined metal as separate goods with separate icons: `iron` is ore in host rock, and `refined_iron` is a bar. So a raw metal's icon shows only the ore, never an ingot.
- `destroy_market` must run inside `market = { }`, for example `location:X.market = { destroy_market = {} }`. Called from location scope, it logs "Wrong scope". It acts at once: 162 market centers were gone within the same effect. In 1.4 it takes no `price` or `instant`; both log "Unknown effect" (tested 2026-10-06).
- `create_market` runs with no scope and takes `builder`, `location`, `price`, `price_modifier` and `instant = yes`. Its `price` must name a price object, `price = price:<key>`; without a valid one, `create_market` fails silently. `price = scope:price` works only inside a generic action's effect, where the action fills that scope.
- For regional demand, cultures, culture groups and religions take a `goods_demand_modifier = { <good> = <factor> }` block, and religions also take `clergy_goods_demand_modifier`. This block is neither a modifier nor a script value. Goods themselves take continent, sub_continent, region and climate demand modifiers.
- Each artist earns 0.025 (`ARTIST_SALARY_BASE_FACTOR`) x country tax base / possible artists x (1 + `artist_salary_modifier` + `artist_salary_modifier_on_character`) per month (verified 2026-07-24). The divisor is the artist limit, not the number employed, so the total grows linearly with employed artists. Script reads the limit as `modifier:num_possible_artists`. The two salary modifiers add, not multiply. The value is monthly, although the loc calls it a yearly salary, and no breakdown tooltip shows in game.
- `minting_income_factor`, `minting_inflation_threshold` and `monthly_inflation` exist and did not change between 1.2.5 and 1.3.2.
