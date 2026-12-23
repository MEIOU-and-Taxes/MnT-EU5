# Economy: Markets, Trade, Buildings and Prices

## Building Prices, Prices, and Goods Demands

Keywords: prices, construction cost, construction demand, goods demand, building price, PRICE_COST_GOODS_IMPACT, actual_currency_spent, construction progress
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

A price field takes only a number or the name of a constant script value, as in `gold = build_price_age_of_tradition`. A script value that reads the game, such as `value = 100 add = total_building_levels`, fails at load with "Malformed token" and "Matching scriptvalue, but of wrong type", and the price charges 0 gold. So a price cannot change per location (tested 1.4.10, 2026-12-17).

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

### Construction goods: money and time (exe 1.4.9 and save, 2026-12-10)

- A price object's gold cost is multiplied by (1 + the market price impact of a goods demand) in the market of the paying location. The tooltip shows it as "<goods> cost at <market>" (decoded 0x14257e260, loc `PRICE_COST_GOODS_IMPACT`). The goods demand price impact is the weighted average described in "Market price of a good".
- For a building, that goods demand is its `construction_demand`. Save check (MnT 1537): `actual_currency_spent` gold divided by the base price follows 1 + the saved impact of the construction demand. In one country, impact 1.72 gave 2.08 to 2.35 x base, and impact 0.18 gave 0.98 to 1.11 x base. The rest comes from cost modifiers and price changes since the start.
- The builder pays the whole gold when the construction starts. Constructions at 1.5% progress had already spent the same gold as ones at 94% (save read).
- Vanilla also uses goods demands only as price modifiers. `special_construction_demands.txt` has the comment "these dont put demands out, they are just price modifiers" above `embrace_institution`, `grant_privilege`, `create_supply_depot` and others, which share their key with a price in `prices/00_hardcoded.txt`. How the engine links such a price to its goods demand was not decoded.
- Time: a construction stores `progress` and `total` in days (save). It needs its goods each month, and a missing good stops progress (see "Prices, Demand and Markets"). The save also lists the `missing` goods and an `input` fill per construction.

### Not verified

- Whether the country pays gold each month for the goods a construction takes from the market, or only the price at the start.
- The order in which demand sources take goods from a market, other than temporary demand last and building access priority.
- The profit formula of one merchant trade, and how merchant power orders exports when supply is short.

## Markets and trade

Keywords: markets, trade, trade capacity, burghers, transport cost, tax base, merchant power, trade advantage, merchant capacity, local_merchant_power, global_merchant_power, local_merchant_capacity, local_trade_center_power, tariff, max_tariff, max_trade_subventions, subvention, trade order, merchant AI, trade AI, ADJUST_TRADE_ROUTE_CHANCE, AI_STEAL_MERCHANT_CAPACITY_PROFIT_MARGIN, exportable amount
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
- A country's trade range = `trade_range` x (1 + `trade_range_modifier`), with no clamp or define. It refreshes with the country's modifiers (decoded 0x143adf480; save check: Castile 1000 x 1.10 from the maritime law `protect_trade_routes`, Genoa 1000 x 1.25, both exact).
- The route cost of a trade = `MERCHANT_ROUTE_COST_MULTIPLIER` x (port cost + sea cost / (1 + sea eff) + land cost / (1 + land eff) + mixed cost / (1 + (sea eff + land eff) / 2)). Sea eff and land eff are the owner's `trade_sea_efficiency` and `trade_land_efficiency`, each floored at -0.95. Port cost is not scaled. The four costs are the save's `market_pair_costs` between the trade's from and to markets (decoded 0x143250430; save check: 730 of 795 countries fit one range).
- The societal value `land_vs_naval` is the main source of those efficiencies: at the left end sea -0.66 and land +0.20, at the right end sea +0.20 and land -0.40, in proportion to the slider (decoded; Genoa at +65 fits sea +0.130 and land -0.260).
- Script can measure it per trade: trade_capacity / (trade_volume x Goods.GetTransportWeight) gives the distance multiplier.
- The route cost depends on the owner country (its trade efficiency modifiers), not only on the two markets.
- Each change between land and boat adds TRADE_PORT_COST x 5 to the route cost. Harbors lower it.
- TRADE_SEA_MULTIPLIER scales the sea part of every path in a new game (0.1 against vanilla 0.3 gives exactly one third). An earlier test showed no effect because Happy's Bugfixes `hb_defines.txt` sets it to 0.2 and loads after `01_dws_defines.txt`. Define files load in name order, so the last file wins. The trade_sea_efficiency modifier also divides the sea part of the route by (1 + value).
- At game start about 75% of trades already pay distance cost (base trade_range 300, divisor 800). About 8% of sea trades change between land and boat more than twice.
- Midgame (user's 1573 Byzantium save, vanilla values): trade range advances raise range to about 1050, so only about 20% of goods move past range. The world uses 76% to 89% of its merchant capacity. Early game and midgame need separate tests for any trade capacity change.
- The save stores the path and cost of every market pair (trade_path_manager, market_pair_costs: path, trade_port_cost, trade_sea_cost, trade_land_cost, cost). The game builds this table at game start. Loading a save keeps the old table, so TRADE_PORT_COST and the TRADE_PATH_* defines change nothing in an existing save (tested: port cost 30, 60, 100 and 150 gave identical route costs on a 1573 save). create_market does not rebuild the old pairs. Test path defines only in a new game, or run the save for at least 12 months (see the next line).
- The monthly tick of the trade path manager refreshes the pair table in parts (decoded, 1.4.10 0x1434f4870; not checked in game). While the set of markets stays the same, it takes the next N / 12 markets (rounded up) each month and searches the path from each of them to every other market again, so every pair refreshes once a year. When the set of markets changes, it builds the pairs of the new markets at once instead. The earlier save tests above did not see this refresh. The rebuild is 0x1434fc420 and the search per source market is 0x1434ffa50. The task is `941_TradePathMonthlyUpdate`: about 48 ms a month at about 130 markets (1787 save).
- Each source market keeps one search for all its destinations (decoded 0x1434ffa50, 0x1432fbd50, 0x1432fc190, 1.4.10; not checked in game). It sorts the other markets by straight-line distance, nearest first. A destination that the search has already reached returns at once, and any other destination continues from the locations already searched. The search is A*: its distance estimate points at the current destination, and the engine recomputes the estimates when the destination changes. The estimate probably explains why the paths are not exact shortest paths.
- More markets cost less than the pair count suggests (headless, MnT 1837 save, 1.4.10, 2026-12-21, one run, no profiler, 2 to 4 months per stage after settling). Markets 134, 265 and 530: time per month 3,970, 4,250 and 4,900 ms, first day of the month 970, 1,090 and 1,190 ms, route search 57, 95 and 237 ms. So the route search grows with the number of markets, not with the number of pairs.
- `create_market` with `instant = yes` is slow: 136 in one effect took 16 s and 272 more took 45 s, about 0.12 to 0.16 s for each market (same run).
- Route cost = (trade_port_cost + trade_sea_cost / (1 + trade_sea_efficiency) + trade_land_cost) x MERCHANT_ROUTE_COST_MULTIPLIER (5). trade_port_cost is TRADE_PORT_COST per change between land and boat. The pair "cost" field is the same sum x TRADE_PATH_TRAVEL_COST_MULT (10), without sea efficiency.
- The trade path search is not an exact shortest-path search, and it is not symmetric. In an MnT 1337 save, 203 of 939 land-only market pairs had a different path back than out, at a different cost (save, 1.4.10). Land step costs are the same in both directions; sea step costs are not.
- New game path tables (15006 pairs): at TRADE_PORT_COST 5, 17% of pairs have 3+ sea legs and 54% cross land between two sea legs. At 30: 0% and 35%, route cost x1.20. At 60: 28%, x1.45. At 100: 17%, x1.75. Suez is about two thirds of the crossings left at 30; Tehuantepec stays even at 100.
- The flat trade_range of advances uses INJECT add semantics: INJECT trade_range = -125 on a 250 advance gives 125 (measured: BYZ 1050 vanilla, 525 with all three age advances halved).

### Who may trade in a market (exe 1.4.10, 2026-12-19)

- A country may trade in a market when its capital is in that market, when it owns the market center, or when the gate 0x1434eb5b0 passes for the owner of the market center (decoded). The gate fails when the two countries are enemies, when an embargo stands between them, or when the market owner has `trade_isolation` and gives the trader no exemption.
- A scripted relation with `is_exempt_from_isolation = yes` gives the exemption, from the giver (the market owner) to the receiver. Vanilla has one: `exclusive_trade_rights_with_isolated`. Script can make and remove relations with `create_relation` and `remove_relation`. So `trade_isolation` on every market owner plus such a relation closes all foreign markets by default and opens them one country at a time (decoded, not tested in game).
- The gate looks only at the two end markets, not at the countries along the route. The AI applies it when it collects candidate markets, and the monthly trade update (0x1440a2250) applies it to the source and the target of every trade and cancels the trade when it fails (decoded).
- The AI candidate filter (0x1432597b0) also drops a market whose center the country has not discovered (decoded).
- Nothing in the route search (0x1432fbd50) reads a country or a modifier: it uses only the map and the state of canals. So script cannot close the route between two given markets (decoded).
- `in_trade_range_of` compares the route cost with the country's trade range (0x1434ebcf0). Trades past the range are still possible; they use more capacity (decoded).

### Burgher trade, transport cost and tax base (exe 1.4.9 and game, 2026-12-02)

Each fact names how it was confirmed.

**Burgher trades**
- Burgher trades are not trade objects. The 1737 save holds 6,522 trades in `trade_manager`, all with an owner. Burgher flows exist only as `BurgherTrades` lines in market `supplied`, `demanded` and `taken` (save read). `every_export`, `every_import` and `every_trade` cannot reach them.
- Capacity per location = base x (1 + `local_trades_per_burgher` + owner `global_trades_per_burgher`). The engine drops a location at 0 or less (decoded, 0x143241a70). `global_trades_per_burgher = -100` turns burgher trade off for a country (decoded; the modifier read -100 in game).
- Burgher profit = `TRADE_BURGHER_PROFIT_SCALE` (0.1) x (price gap x volume - export and import tariffs), when positive (decoded; not checked against one trade in game).
- Burgher trades pay no transport cost. Frida, 2 months in 1345: 0 of 144,809 transport cost calls ran during the burgher trade function, on any thread. Control: 2,936 burgher payouts counted in the same window.
- The payout goes to the location whose burghers supplied the capacity (decoded).
- Burgher capacity base per location = the burgher pop size there (decoded, 1.4.9 0x143241a70).
- Burgher trade runs once per importing market, in PostTrades after all merchant trades. A market imports only goods in deficit: demand - (supply + merchant exports) above 0.01 (decoded).
- Burgher trade sources only neighbor markets of the importing market. A source offers min(its unused supply this month, its stockpile). Bans on exports or imports of the good stop it. A food good needs the source's food stockpile ratio at or above `MARKET_MIN_FOOD_STOCKPILE_RATIO_FOR_BURGHER_TRADE` (0.25) (decoded).
- Deficit goods are served in order of the number of demand events in the importing market, highest first. Each location spends its capacity on them in that order. An embargo or isolation between the location owner and the source market owner blocks the source (decoded, 0x1434e8770).
- Merchants cannot export burgher imports in the next month: burgher imports do not count toward the next month's export limit (decoded).
- In MnT the food rule blocks burgher trade in provisions everywhere: no source market holds 24 months of food consumption. In a 1338 save, provisions was short in 62 markets and imported by burghers in none (save, 1.4.10).

**Merchant trade transport cost**
- Transport cost = `MERCHANT_MAINTENANCE_COST` x the capacity the trade used / (1 + owner `merchant_maintenance_efficiency`, floored at -0.95) (decoded, 0x1434e6550). This function is the only reader of the define.
- Merchant trade profit = sell value - buy cost - transport + `selling_efficiency` x the margin when the margin is positive - sound toll + tariffs. A foreign trader buys at price / (1 + market owner `foreign_export_from_market_efficiency`, floored at -0.5). The buy cost is reduced by `export_efficiency` when the source market is the capacity market, else by `import_efficiency` (decoded, 1.4.9 0x14286d9e0).
- Sound toll = `SOUND_TOLL_FACTOR` (0.1) x the profit before toll, when the path passes a toll location of another country. The toll location's controller receives it (decoded, 0x1434de610).
- A foreign trader pays the import tariff of the target market owner and the export tariff of the source market owner, each on volume x the local price. A tariff exemption from a relation or subject type skips a positive rate. A negative rate (a subvention) adds to profit (decoded, 0x1434e7c50). The market center owner pays a subvention each month as volume x local price x rate, with no exemption check (decoded).
- No tariff applies when the source and target markets have the same owner. The source market owner's own exporters do not pay its export tariff, against the vanilla text (decoded, 0x143248900).
- The trade owner keeps profit x `trade_income`; the rest goes to estate 3, probably the burghers (decoded, 0x14274d1e0; estate not checked). A loss stays with the owner in full.
- The market owner keeps tariff income x `tariff_income`; the rest goes to estates (decoded, 0x14275f7b0).
- `trade_profit` is profit, so it is already net of transport cost *(user)*.
- Per market in script: `every_market_in_world` > `every_export`, keyed by `capacity_market`. Each trade is exactly one market's export.

**Tax base**
- `location_potential_tax_base` reads location field +0x11d0, and `location_tax_base` reads +0x11d8 (decoded trigger evaluators). The payout routine adds the full amount to +0x11d0 and amount x control to +0x11d8.
- Potential tax base stays the same all month and changes only on the 1st (daily game samples, 1345).
- Potential tax base at a month tick = last month's sum of `building_profit` over `every_buildings_in_location` + burgher trade profit (1487 save, 3,926 locations). With burgher trade off, the two sides match to 0.001. `building_profit` already includes building levels.
- `building_profit` and `building_potential_profit` leave out the cost of maintenance goods, so both read about 0 for a building that only has upkeep (1787 save, 2026-12-18). They cannot replace a script that prices building maintenance.
- `location_net_building_profit` = the tax the location pays to the treasury (each estate's tax base here x its `estate_tax_percentage`) - the sum of `Building.GetUpkeep` over all buildings here, estate and foreign buildings included (decoded 0x141dc5490, 0x1430cf860; game test on 411 locations, 1638: largest error 0.00003, exe 1.4.9).
- `Building.GetUpkeep` = `building_goods_input` x price, summed over the maintenance inputs, / min(1, location `market_access`) x `Building.GetInputGoodsAccess` (the share of the inputs that arrived) x the owner's `building_upkeep_multiplier` (game test, five months of 1638, about 1,200 buildings a month: 92% to 96% within 2%). It changes only on the 1st.
- The country value `last_months_building_maintenance` leaves out estate buildings and includes buildings abroad (1637 save: median 0.996 of the summed `upkeep`, 0.80 with estate buildings added).
- Script cannot read an estate's tax base in one location. It can rebuild the split from pops x `tax_per_pop`: laborers, soldiers and peasants count for the peasants, and (1 - `peasant_enfranchisment`) of that weight goes to the nobles. The rebuilt tax is within 0.1% in 75% of locations and within 0.9% in 95% (game test 1638, 261 locations).
- Burgher trade was about 1% of potential tax base in the 1487 save (countries with 150+ locations). 425 of 3,926 locations earned more than 0.05. It reached 60% to 74% of potential tax base in small trade posts (Manigango, Onyuu, Batang).
- Burgher trade per location in script = potential tax base - last month's cached `building_profit` sum. Not tested: whether a monthly on_action reads `building_profit` before or after the engine update.

### Merchant power, merchant capacity and tariffs (exe 1.4.9 and save, 2026-12-10)

Each fact names how it was confirmed. The localization calls merchant power "Trade Advantage" and merchant capacity "Trade Capacity".

- Each month the market adds, for each of its locations, power and capacity to the location owner's entry in that market (decoded, MarketMonthly 0x1425d8750).
- Power from a location = `local_merchant_power` x (1 + owner `global_merchant_power`) (decoded).
- Capacity from a location = `local_merchant_capacity` x (1 + `local_merchant_capacity_modifier` + owner `global_merchant_capacity_modifier`), to the location owner, not the controller. Sea locations give none (decoded).
- A building's capacity scales with level x mean input fill of its production lines x employment share (employed / (level x `employment_size`)). One more per-country value of the owner multiplies it; it is not identified, and buildings have no maintenance slider (user). This holds for `merchant_capacity_from_building` and for the building's `local_merchant_capacity`, since the location modifier refresh applies the building's `modifier` block with the same scale. Only open buildings count, and only when the owner is not at war with the location's controller (decoded 0x14243ed40, 0x1431b07c0; save check: saved over predicted median 1.05 in 1338, 1.13 in 1637, the rest is capacity modifiers).
- `merchant_capacity_from_building` x (1 + building owner `global_merchant_capacity_modifier`) goes to the building owner, with no local modifier (decoded).
- Save `original_capacity` is the country's own sources. `capacity` is that x (1 - `merchants_to_overlord_fraction`) plus the shares received from subjects. Colonial subjects in the 1637 save keep exactly 0.670 (decoded, save).
- Buildings add `merchant_power_from_building` and `merchant_capacity_from_building`, also in foreign locations. Maritime presence, temporary entries such as a trade focus, other countries and an overlord share also appear in the power tooltip (decoded tooltip 0x1432127b0, keys `MERCHANT_*_ENTRY`). Their formulas were not decoded.
- No split happens between countries. Each country keeps the capacity its own sources give. The market `capacity` is the sum of the country entries (save, MnT 1537: 5 of 6 markets matched exactly, the sixth within 1.4%).
- Capacity is not proportional to power. In one market, the capacity to power ratio ranged from 0.007 to 2.05 between countries (save).
- The save stores per country and market: `power`, `original_power`, `capacity`, `original_capacity`, `used`, and `add` for temporary power. A trade focus gave `add` 25 for 45 months.
- `local_trade_center_power` does not give merchant power. It scales the market attraction of the market center (decoded 0x143176c10, `MARKET_ATTRACTION_*`; matches the modifier description).
- Execution order: each market sorts its exports by the owner's power + temporary power, highest first. Each trade moves min(stockpile, remaining export limit, planned volume) in that order. No sharing in proportion happens (decoded 0x1425ddfd0; save, 1.4.10: 638 of 647 source groups fit).
- A country's merchant capacity in a market serves trades that import into that market or export from it. An import does not need the trader to have any merchant presence in the source market: 743 of 1,106 import trades came from markets where the trader had no merchant entry (save, 1.4.10) *(user)*.
- Planned volume = size / capacity per unit x min(1, the owner's capacity / used capacity in the capacity market). So a country over its capacity scales all its trades there by the same factor (decoded 0x14286e3b0, 0x1434df260).
- The export limit of a good in a month = last month's net surplus (supply - demand, without burgher imports) + the stockpile release. It can be negative; merchants then export nothing (decoded; save, 1.4.10: 4,107 of 4,478 entries). The save key is `allowed_export_amount`.
- Subject relations pass power and capacity to the overlord: the fraction `merchants_to_overlord_fraction` of each source goes to the overlord's entry (decoded, MarketMonthly).
- Maritime presence gives power in the market of each sea location: presence x min(1, a size value / `MARITIME_PRESENCE_POWER_ON_POP_SCALE`) x `merchant_power_from_maritime` x (1 + `global_merchant_power` + `merchant_power_from_maritime_modifier`) (decoded structure; the size value is not named).
- Merchant power decides whose exports are filled first when supply is short. For one country, the exportable amount of a good in a market = possible supply + stockpile release - the volume of every trade there with more power, and of equal-power trades of higher rank (decoded 0x14324a460).
- The AI sets only export tariffs. Target = (base + 12 x domestic demand / lowest stockpile in the country's own markets) x strategy factor (Mercantilist 1.25, Balanced 1.0, FreeTrade 0.5), floored at 0 and capped by `max_tariff`. The base is +0.40 for food at war, -0.10 for goods the country exports a lot of, else 0. The AI changes a rate only when it is 0.05 or more off target (decoded, 0x147f0df70; save: 7,287 of 7,700 rates exact).
- In an MnT 1337 save nearly every AI export tariff sits at the `max_tariff` cap of 0.20, and no country sets import tariffs. So almost every foreign export pays 20% of its value, and tariffs do not move prices (save, 1.4.10).
- The `TRADE_POLICY_TARIFF_*` presets and the import-side auto defines are never read by game code (decoded).
- A tariff rate above 0 is capped at min(owner `max_tariff`, 1). A rate below 0 (a subvention) is capped at -min(owner `max_trade_subventions`, 1) (decoded 0x14275a1a0). The owner is the country of the market center.
- Vanilla text: the market owner charges tariffs on foreign merchants and receives the gold each month. An import tariff raises the trade expense of foreign importers. An export tariff raises the expense of the owner's own exporters. A subvention costs the owner gold. The payment code was not decoded.
- The import tariff also raises the market price (see "Market price of a good").
- The `TRADE_ORDER_*` defines and `AI_TRADE_ORDER_MAX_MONTHLY_CAPACITY_INCREASE` are read only in the trade order code (0x1480a7420), which the AI economy monthly runs. In an MnT observer game, 0 of 32,035 trades over 14 monthly saves came from a trade order (save, 1.4.10). So these defines do not change AI trade.

### Merchant trade AI (exe 1.4.9 and save, 2026-12-11)

Facts are decoded from the 1.4.9 exe. Save checks ran on 1.4.10.

- Each month the parallel trade update (0x14409e580) cancels a trade when its goods are blocked at the source or target, the owner cannot reach either market, no path exists, or the trade is a food good and a source market field (+0x60, meaning not decoded) is under 1.0 (decoded).
- Then the monthly trade update (0x1434d78e0) cuts trades when a country has assigned more than its capacity in a market, in list order, and removes trades of size 0 (decoded).
- The AI visits each market where it has capacity about once a month, spread over the days by `TRADE_MARKETS_PER_DAY` (decoded, 0x144100470).
- Countries start their monthly visits in order of a size score (country +0x3060, meaning not decoded), largest first, about 1/30 of the list a day. Each visits one market a day. At each month start the list is rebuilt, and a country drops the markets it did not reach (decoded; save-checked).
- When a country has under 1.0 free capacity and under 0.1 spare in a market, its visit there goes ahead only with a chance about equal to the free capacity (decoded, 0x147f14aa0).
- At a visit, the AI first cuts its least profitable trades per unit of capacity until it is under capacity. Then it cancels trades that moved nothing or lost money last month, and shrinks trades to the capacity they really used (decoded, 0x147f14aa0 and 0x1480bc150).
- The AI keeps at most one candidate route per good: the best export from the market and the best import into it. It ranks them by score per unit of capacity (decoded, 0x1480b8e60).
- The pop need in the score counts only the unmet needs of the country's own pops in its own locations. The input goods bonus counts the input shortfall of the country's own open buildings: what each building lacked against the market stockpile at its turn last month. The needs map that saves a trade from cancel holds only goods still missing for the country's own building constructions (decoded, 7.1 of the sim spec).
- Score = profit + pop need bonus + input goods bonus - export pop shortage penalty, plus `AI_COLONIAL_EXPORT_SCORE_BONUS`, `AI_IMPORT_INSTITUTION_SCORE_BONUS` and a surplus cushion term; the `AI_*_PROFIT_CUTOFF` defines reject weak routes (decoded in structure, 0x1480b6ba0).
- Each candidate passes only with chance `ADJUST_TRADE_ROUTE_CHANCE`. The AI creates a new trade at 1.0 capacity at most, and grows a trade by 1.0 at most per visit (save: 6,280 of 6,280 new trades and 1,469 of 1,469 increases, from the second month on).
- When capacity is short, the AI takes capacity from its weakest own trade if the candidate beats it by `AI_STEAL_MERCHANT_CAPACITY_PROFIT_MARGIN` (decoded).
- Player automation runs the same code without the random gates, with growth steps of max(5.0, spare capacity / 10), and with no 1.0 cap on new trades (decoded).
- Because of the random gates, a simulator can match the AI trade list only in totals and distributions, not trade by trade.
- In an MnT observer game (1337 to 1338, 1.4.10), the AI created about 500 trades and removed about 470 each month, and grew about 120 and shrank about 210. About 64% of losing or empty trades survived the next month. The small-capacity visit gate explains it: when a visit clearly happened, 0 of 856 such trades survived (save, 2,583 trades).

## Building obsolete

Keywords: obsolete, building upgrade, replacement, on_built, upgrade path, chain, tier
Related: [Building Prices, Prices, and Goods Demands](#building-prices-prices-and-goods-demands), [Prices, Demand and Markets](#prices-demand-and-markets), [Markets and trade](#markets-and-trade), [Buildings](#buildings), [Production Methods](#production-methods), [AI building choice](../ai/building-choice.md#ai-building-choice), [Estate buildings](government-and-estates.md#estate-buildings), [Building establishment](#building-establishment)

- A building with `obsolete = X` replaces one level of X when one of its levels is built. Do not add script that removes the X level again. (The user, 2026-11-25. A test with `construct_building = { instant = yes }` gave misleading results.)
- The engine applies the obsolete replacement after `on_built`, and it reads the new building. If `on_built` destroys the building (`destroy_building = root`), the replacement does nothing. All construction paths go through it: player, AI, `construct_estate_building` and script `construct_building` (tested 2026-11-29 with `mnt_wealth_clear_rubble`). A building that must remove itself after it is built uses `remove_if = { building_level > 0 building_levels_under_construction = 0 }`. `remove_if = { always = yes }` also removes a level under construction, so that level never finishes.
- A building in a chain names only the building directly below it. Two `obsolete` lines merge two chains into one, as vanilla `armory` does for `provincial_garrison` and `korean_barracks`; they do not skip a tier. The Upgrade Path panel draws one path for each `obsolete` line, so a tier 3 that also names tier 1 shows twice. A level added by `change_building_level_in_location` does not replace the building below; only construction does. (The user and a test, 2026-12-12.)
- Two building type triggers read the chain: `is_upgradeable = yes` when another building names this one in `obsolete`, and `is_upgraded_level = yes` when this building has an `obsolete` line. Neither names the other building. Examples: `RGO_building_iron` upgradeable yes, upgraded no; `mnt_iron_works` yes, yes; `mnt_iron_industrial_works` no, yes; `rural_clothmaker` no, no. Script has no token that names the building an `obsolete` line points to. (Tested 2026-12-16.)

## Building establishment

Keywords: establishment, ESTABLISHMENT_SYSTEM_ENABLED, startup_ramp_target, startup ramp, throughput, production efficiency bonus, STARTUP_MAX_PE_BONUS, STARTUP_DECAY_RATE, local_building_establishment_speed, global_building_establishment_speed, local_building_establishment_reduction, Crowded Establishment, unestablished_buildings, disabled system, building experience, skill over time
Related: [Buildings](#buildings), [Building obsolete](#building-obsolete), [Production Methods](#production-methods), [Markets and trade](#markets-and-trade), [AI building choice](../ai/building-choice.md#ai-building-choice)

Exe 1.4.9, vanilla files and a save, 2026-12-10. Each fact names how it was confirmed. Nothing here was run in a game with the system on.

- Vanilla ships the system off: `NEconomy` `ESTABLISHMENT_SYSTEM_ENABLED = no`. The define comment says that with `no`, buildings open at 100% throughput, with no production efficiency bonus, no Crowded Establishment penalty and no AI cap per location.
- Each building stores one establishment progress value (building +0x50). It runs from 0 to the `startup_ramp_target` of its building type (type +0x1b8). The building level scales neither number (decoded).
- Vanilla sets the targets as script values in `default_values.txt`: guild 240, workshop 240, manufactory 120, mills 60, rural 100. 110 vanilla building types set `startup_ramp_target`. A type with no target has no ramp (GUI `Building.GetHasEstablishmentRamp`).
- Establishment fraction = progress / target, capped at 1.
- Throughput = fraction / `ESTABLISHMENT_THROUGHPUT_THRESHOLD` (0.5) below the threshold, and 1 at or above it (decoded 0x142427f40). The vanilla concept text says throughput scales both the inputs and the output. A new building at progress 0 has throughput 0.
- Production efficiency bonus = (fraction - threshold) x `STARTUP_MAX_PE_BONUS` (0.30), and 0 below the threshold. The vanilla maximum is +15% (decoded 0x142427b40).
- Each month the location update changes the progress of each building with a level above 0 (decoded 0x143238550). An open building adds the monthly gain. A closed building loses `STARTUP_DECAY_RATE` (1.0) plus the location's `local_building_establishment_reduction`. The result is clamped to 0..target.
- Monthly gain = (max(0.01, A x (1 + `local_building_establishment_speed` + `global_building_establishment_speed`)) - `local_building_establishment_reduction`) x (1 + `local_<good>_establishment_speed` + `global_<good>_establishment_speed`) x (1 + P x `ESTABLISHMENT_MAX_PROFIT_BONUS` (1.0)) (decoded 0x142442850).
- A is the market access of the location, clamped to 0.01..1. So the base gain is at most 1 per month.
- P = building profit / (`ESTABLISHMENT_PROFIT_CAP_PER_LEVEL` (3.0) x level), clamped to 0..1. A building that earns 3 gold per level each month gains at double speed.
- `<good>` is the good that the building produces. Every good has a local and a global establishment speed modifier.
- Time to full establishment with no modifiers at full market access: guild and workshop 20 years, manufactory 10 years, rural 100 months, mills 5 years. Full profit halves each time. A reduction above the gain makes the progress fall (gain below 0).
- A finished construction sets progress only for a new building. If the new building type makes a building in the location obsolete, it starts at the old building's fraction x `ESTABLISHMENT_UPGRADE_TRANSFER_FRACTION` (0.5) x its own target. Any other new building starts at 0 (decoded 0x1425c90d0).
- A level added to a building that exists does not change its progress. No write was found in the construction code (decoded, not tested). So a fully established level 1 building stays fully established at any later level.
- A building read from the setup files (`building_manager` in `main_menu/setup/1337/`) starts at its full target. The setup reader copies `startup_ramp_target` into the progress of each building it creates, and it does not test the define (decoded 0x142414810).
- The save stores the value per building as `establishment_progress`, also with the system off. Save check (MnT, 1437, system off, 164,363 buildings): every value was 0, 100 or 240. 23,225 buildings held their full target and 25,405 buildings of the same 37 types held 0. No manufactory or mill held a value, because none exists in 1337.
- So with the system off, the value never changes after the start: a setup building keeps its full target and a building built in play keeps 0. A save that gets the define turned on later starts from those values.
- A location counts its open buildings whose progress is below the target (decoded 0x1431b07c0). This count is the likely input of Crowded Establishment and of `Location.GetBuildingsLackingEstablishmentCount`.
- The static modifier `unestablished_buildings` ("Crowded Establishment") gives `local_building_establishment_speed = -0.3`. The construction warning text says only one building at a time gains establishment at full speed. When the engine applies the modifier was not decoded.
- Vanilla script already sets the speed in a few places: burghers pop type +0.25 local, `negative_stability_impact` -0.25, `capital_economy_vs_traditional_economy` +0.2 and -0.25, and the burgher privileges `formal_guilds` -0.33, `trade_monopolies` -0.1, `market_fairs` -0.1.
- With the system on, `production_method_profit(prev)` depends on how established the reference building is, not the type that the method belongs to. The throughput of the reference scales only the input cost, not the output. So a new building as the reference leaves the input cost out and gives too much profit. A reference whose type has no `startup_ramp_target` gives the profit with full input cost, and an established guild gives the same number, with no extra production efficiency bonus (headless run with the define on, 1837 save, 1.4.10, 2026-12-21: a new textile mill left out all inputs in 398 of 494 locations, a marketplace matched the temple in 50 of 57, a guild in 43 of 55).
- `building_efficiency(building_type:X)` on a location reads 1 where the owner has X, 0 where X does not exist, and rarely a value between. It is not a production efficiency, and it cannot price an unbuilt type (same run).
- Script cannot read or set establishment: 1.4.9 has no effect, trigger or link for it. The GUI can read it: `Building.GetEstablishmentProgressFraction`, `GetEstablishmentPEBonus`, `GetEstablishmentThroughput`, `GetMonthlyEstablishmentGainValue`, `GetMonthsToFullEstablishment`, `GetIsFullyEstablished`, and `BuildingType.IsEstablishmentSystemEnabled`. `building_view.gui` already shows a piechart and tooltip for a building with a ramp.

### Not verified

- Whether a building that a script creates starts at 0. The setup reader and the construction code are the only places found that set the progress.
- How the AI cap per location works.
- The modifier descriptions say that higher literacy of the employed pops speeds establishment up. The gain function has no literacy term. The term may arrive through `local_building_establishment_speed` on the pop type.

## Buildings

Keywords: buildings, levels, building modifier, raw_modifier, max_levels, employment, allow, location_potential, construction cost, construct_building, estate buildings, setup buildings, is_profitable, building_profit, is_opened, is_subsidized
Related: [Token Notes](../script/language.md#token-notes), [When Modifiers Take Effect](../script/modifiers.md#when-modifiers-take-effect), [Proximity and Roads](map-and-setup.md#proximity-and-roads), [Moving Pops Between Countries: add_pop Merges, Destroy Before Copy](pops.md#moving-pops-between-countries-add_pop-merges-destroy-before-copy), [INJECT Adds Values and Merges Only Modifier Blocks](../script/files-and-overrides.md#inject-adds-values-and-merges-only-modifier-blocks), [One Override per Block per Mod](../script/files-and-overrides.md#one-override-per-block-per-mod), [Which Override to Use](../script/files-and-overrides.md#which-override-to-use), [Production Methods](#production-methods), [Building Prices, Prices, and Goods Demands](#building-prices-prices-and-goods-demands), [Prices, Demand and Markets](#prices-demand-and-markets), [Markets and trade](#markets-and-trade), [Building obsolete](#building-obsolete), [AI building choice](../ai/building-choice.md#ai-building-choice), [Estate buildings](government-and-estates.md#estate-buildings), [Building establishment](#building-establishment)

- A building's `modifier` block applies once per built level *(user)*. Levels still under construction do not apply it yet *(user)*.
- `raw_modifier` is not a plain level count: it scales with staffing or input access (see the INJECT notes on the script language page). A one-level production building gave 0.85 or 0 of its `raw_modifier` line (tested 2026-10-03). For an exact level count, read `"location_building_level(building_type:X)"` in a script value.
- `"location_building_level(building_type:X)"` as a value, and the trigger without `owner`, count only the location owner's buildings. A foreign building type returns 0. A second argument (`|scope:owner`) is ignored and also returns 0. Iterate `every_foreign_buildings_in_location` with a `building_type` limit and `add = building_level` instead; `is_building_owned_by = scope:owner` picks one owner. This works in a `max_levels` value (tested 1.4.10, 2026-12-19).
- Supported building levels: the levels that count toward a location's limit (`Location.GetNumBuildingLevelsTowardLimit`) are the levels of every building there except `is_foreign` types, plus a per-building extra that is probably its levels under construction (UNVERIFIED). No other building type field exempts a building. (decoded, 1.4.10 0x1430d9800, type +0xd8d)
- `free_building_levels` in a building's `modifier` block gives level x input fulfillment x employment share, so an empty building uses a level and gives none back (decoded, 1.4.9 0x1431b07c0; not checked in game).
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
- `is_profitable = no` matches every building whose `building_profit` is 0 or less, so it also matches the many buildings that earn nothing, such as buildings that produce no goods. In a 1737 save it matched 214,132 of 410,414 buildings: 208,839 with a profit of 0 and 5,293 with a negative profit. `building_profit < 0` alone matched the 5,293. In a building loop, `is_profitable` cost about 1.4 us per building and `building_profit < 0` about 0.7 us; `is_opened`, `is_subsidized` and `has_tag` cost about 0.25 us (1.4.10, 2026-12-16).

## Production Methods

Keywords: production methods, slots, input fill, profit check, debug_max_profit, setup
Related: [INJECT Adds Values and Merges Only Modifier Blocks](../script/files-and-overrides.md#inject-adds-values-and-merges-only-modifier-blocks), [One Override per Block per Mod](../script/files-and-overrides.md#one-override-per-block-per-mod), [Which Override to Use](../script/files-and-overrides.md#which-override-to-use), [Buildings](#buildings), [Building Prices, Prices, and Goods Demands](#building-prices-prices-and-goods-demands), [Prices, Demand and Markets](#prices-demand-and-markets), [Markets and trade](#markets-and-trade), [Building obsolete](#building-obsolete), [AI building choice](../ai/building-choice.md#ai-building-choice), [Estate buildings](government-and-estates.md#estate-buildings)

- A building lists its methods in `possible_production_methods` blocks. Each block is one slot, and a building may repeat the block. This works the same as `unique_production_methods`; only the place where the methods are defined differs *(user)*. All slots run, and one slot cannot depend on another slot's choice *(user)*.
- `REPLACE:` on a building does not remove the vanilla building's inline methods from the global method table. So a mod method that reuses one of those names logs "duplicated production method name". Give mod methods their own names.
- A building can list another building's inline method by name in `possible_production_methods`, as vanilla `grain_house` lists `granary_maintenance`. This fails when the owner is a `REPLACE:` block: the listing building logs "unknown production method" (tested 1.4.9). Move such methods to a `production_methods` file and list them in both buildings.
- The game checks each production method's profit at base prices when it loads (decoded 1.4.10). A method without inputs skips the check. If `debug_max_profit` is 0 or below, it warns when the profit is below 0% or above 1000%. If `debug_max_profit` is above 0, it warns when the profit is more than 1% away from that value. No field turns the check off.
- A save lists each building's active methods by name in `building_manager`, not by slot number (1837 save, 1.4.10, 2026-12-22). A new method slot that a mod update adds to a building type does not reach buildings that already stand in a save, and `set_production_method` cannot fill it. Only buildings built later get it. A changed input of an existing method does reach them (tested in game, 1.4.10, 2026-12-22).
- Setup files cannot name a method, so setup buildings start on the first method of each list. To start a building on another method, switch it after the game starts with `set_production_method`.
- `every_production_method_of_building` and `ordered_production_method_of_building` visit only the active methods, not the candidates. `set_production_method = production_method:X` works on a building scope, for example inside `every_buildings_in_location`. To price a method the building does not run, use `production_method:X = { value = "production_method_profit(prev)" }` with `prev` set to a building. It returns the monthly profit per level of X at that building's market.
- A building's input fill is the lowest fill among its inputs, so one missing input stops it. A mill that lacks only its 0.025 lumber has fill 0 and makes nothing. A construction that lacks one good also gets input 0 and makes no progress. With parallel lines, each line has its own fill (see "Parallel production lines").
- Input amounts below 0.01 count as absent in the engine's profit check. Methods with 0.006 to 0.009 logistics reported the markup they would have without logistics, for example 23.64% instead of 19.9%. An amount of 0.0108 counted normally (2026-09-28). Do not add an input below 0.01.
- `debug_max_profit` is an equality check, not a cap. The engine compares it with the method's markup at base prices. When they differ by more than one point, it logs "Production method profit out of range" ("has too small a profit at X%, should be Y% +-1%"). So set it to the intended markup. A method with a negative markup always logs "too small a profit at X%, should be at least 0.00%" (`production_methods.cpp:540`), even with a negative `debug_max_profit`. A method with no input goods is not checked.
- A method's `potential` and `allow` run with the country as root and no saved scopes, so `scope:target` is unset there. A method has a third, undocumented trigger key, `location_allow`: it runs with the building's location as root and the owner country saved as `scope:owner`. The method parser (exe 1.4.9 `0x142dbf060`) reads `allow`, `potential` and `location_allow` into the method's three trigger fields, and the method check `0x142865cd0` runs `location_allow` only when it is not empty. Methods do not log unknown keys, so a misspelled key fails silently.
- `location_allow` on a method is enforced and runs per building: its root is the building's own location (exe 1.4.10 `0x14286781f`, root type 7 with the location id, checked live with Frida), with `scope:owner` set and `scope:target` unset. Test 2026-12-13: with the steppe and savanna climates in `location_allow`, all 1,667 ranches there chose open grazing at game start and none elsewhere did. The AI, automation and new buildings all pick a method allowed by it. Write `climate = oceanic_climate`; `climate = climate:oceanic_climate` fails PostValidate. The player's method picker also obeys it: its button uses `CanChangeToProductionMethod(building, method, slot)`, which was false for open grazing on all 106 Castile ranches outside the steppe and true on all 109 inside it (1337 played game). `ProductionMethod.IsAvailable(Building.Self)` is a different check: it drives the goods warning icon, not the trigger. To call these from `debug_log`, pass the method through a local variable (`SCOPE.GetLocalVariable('x').GetProductionMethod.Self`), because `SCOPE.sProductionMethod('x')` prints empty.
- `allow = { scope:target ?= { ... } }` no longer limits a method by location: use `location_allow`. MnT's old `PM_RGO_salt_tool_coastal` used the `scope:target` form, but on 1.4.10 players cannot select a method with it anywhere (user, 2026-12-13). `set_production_method` does not check `allow`: a method set by script stays, and automation does not switch away from it (tested 2026-12-13).

## Prices, Demand and Markets

Keywords: prices, construction price, price object, demand, temporary demand, negative demand, add_goods_supply, STOCKPILE_TRADE_IMPACT_ON_SUPPLY_SCALE, stockpile, goods prices, markets, regional demand, artists, minting, inflation, market price formula, target price, price_stability, min_price, max_price, MONTHLY_PRICE_CHANGE, relative_raw_material_price, stockpile cap, maximum_stockpile_capacity, tariff_impact_on_price, export_impact_on_demand, price impact
Related: [Markets Cannot Hold Variables](../script/language.md#markets-cannot-hold-variables), [Variables and Scopes](../script/language.md#variables-and-scopes), [Building Prices, Prices, and Goods Demands](#building-prices-prices-and-goods-demands), [Markets and trade](#markets-and-trade), [Buildings](#buildings), [Production Methods](#production-methods), [Building obsolete](#building-obsolete), [AI building choice](../ai/building-choice.md#ai-building-choice), [Estate buildings](government-and-estates.md#estate-buildings), [More Pop Facts](pops.md#more-pop-facts)

- A building's construction price comes only from its `price` object. Without one, it is the price of the age that unlocks the building (`p_building_age_N`, with gold from `build_price_age_of_<age>`). That price is fixed *(user)*: a later age does not raise it. `construction_demand` is a separate goods demand during construction and does not change the price.
- A price object's `gold` takes only a constant or a named constant. A script value with conditions logs "Matching scriptvalue [...], but of wrong type", and the price reads 0.
- A price takes any currency, written like gold (vanilla uses `political_influence = 20`); the list in `common/prices/readme.txt` is not complete. A price reads the modifier `<price_key>_cost_modifier`, but the mod must define that modifier type, or the game logs "Missing modifier type for price". `pay_scaled_price = { price = price:x scale = N }` charges a price scaled by N.
- The engine weights each construction good by its amount in the construction demand. A plain average of the goods' price ratios is exact only for one-good demands or equal amounts. For five multi-good demands, such as `manufactory_construction` and `mill_construction`, the plain average came out 25% to 59% too high. Script cannot read the amounts of a construction demand, so an exact estimate needs the amounts copied into one script value per demand.
- Construction demands its whole goods basket every month. The market stockpile lets parallel constructions use more than the market makes. In a shortfall the stockpile cannot refill, so once it runs dry, construction gets only the surplus of those goods counted before temporary demand *(user)*. To explain slow construction in a shortage, check the production surplus and the stockpile of the construction goods.
- Temporary demand is filled last, after building inputs, pop needs and every other demand (developer statement) *(user)*. Do not infer the fill order from the taken and demanded ratios in a save. Buildings buy through their location's market access, so a building can be short while temporary demand in the same market is full. A save lists each market's demanded and taken goods by source (Pops, Temporary, Building, Trade) under `market_manager`.
- A market's goods demand and prices change only in the monthly market update on the 1st of the month *(user)*. So a temporary demand that script adds later in the month moves the price only at the next month's update. Waiting a day after the write does not let script read its effect.
- A good's demand never goes below zero *(user)*. A price falls below its base only when supply is higher than demand. So negative demand, such as a goods demand with a negative amount, can cancel other demand but cannot lower a price below base without supply. A test confirmed it (2026-12-11): a large negative demand took markets without supply to exactly the base price, and markets with supply well below it. The negative demand added nothing to the stockpile.
- `add_goods_supply` puts goods into a market's stockpile at once, and the market panel shows them as supply *(user)*. Whether a stockpile lowers the price depends on the define `STOCKPILE_TRADE_IMPACT_ON_SUPPLY_SCALE`: the share of the stockpile's extra-trade supply (above `MARKET_MIN_STOCKPILE_TO_ALLOW_EXTRA_TRADE`) that counts toward the price. Vanilla sets it to 0, so a stockpile does not lower the price while that holds *(user)*. In a test with the define at 0 (2026-12-11), a market without supply used its demand from 100 added goods each month, and its target price stayed above base.
- Vanilla goods `default_market_price` values are round steps of 0.25, such as 0.75, 1.0, 1.25 and 3.25; 0.25 is the smallest step *(user)*.
- Vanilla keeps ore and refined metal as separate goods with separate icons: `iron` is ore in host rock, and `refined_iron` is a bar. So a raw metal's icon shows only the ore, never an ingot.
- `destroy_market` must run inside `market = { }`, for example `location:X.market = { destroy_market = {} }`. Called from location scope, it logs "Wrong scope". It acts at once: 162 market centers were gone within the same effect. In 1.4 it takes no `price` or `instant`; both log "Unknown effect" (tested 2026-10-06).
- `create_market` runs with no scope and takes `builder`, `location`, `price`, `price_modifier` and `instant = yes`. Its `price` must name a price object, `price = price:<key>`; without a valid one, `create_market` fails silently. `price = scope:price` works only inside a generic action's effect, where the action fills that scope.
- For regional demand, cultures, culture groups and religions take a `goods_demand_modifier = { <good> = <factor> }` block, and religions also take `clergy_goods_demand_modifier`. This block is neither a modifier nor a script value. Goods themselves take continent, sub_continent, region and climate demand modifiers.
- Each artist earns 0.025 (`ARTIST_SALARY_BASE_FACTOR`) x country tax base / possible artists x (1 + `artist_salary_modifier` + `artist_salary_modifier_on_character`) per month (verified 2026-07-24). The divisor is the artist limit, not the number employed, so the total grows linearly with employed artists. Script reads the limit as `modifier:num_possible_artists`. The two salary modifiers add, not multiply. The value is monthly, although the loc calls it a yearly salary, and no breakdown tooltip shows in game.
- `minting_income_factor`, `minting_inflation_threshold` and `monthly_inflation` exist and did not change between 1.2.5 and 1.3.2.

### Monthly supply and demand build (exe 1.4.9, 2026-12-11)

Facts are decoded from the 1.4.9 exe. Save checks ran on 1.4.10 MnT saves.

- One function per market (MarketMonthly, 0x1425d8750) builds all supply and demand except trade. MarketMonthlyPreProcess reassigns locations to markets and runs market withering; MarketMonthlyRecalcRGO writes no supply or demand (decoded).
- Order: reset the goods entries, then Base production, then each location in descending market access. Per location: minting, buildings (produce, then take inputs), units, constructions, roads, other consumption, pops. Temporary demand of the market runs last (decoded).
- The stockpile is not reset each month. Every consumer takes min(need, stockpile) at its turn, and demand records the full need. Production goes into the stockpile at once, so a later consumer can use it. No proportional rationing happens (decoded).
- Base production of a good = its `base_production` x the unemployed peasants of the market (decoded; save: 118 of 121 markets within 2%).
- A building's input need and output scale with market access (clamped 0 to 1) x employed / `employment_size`. A building type with `always_add_demands` scales with level x access instead (decoded).
- A producing building fills every input at its lowest input fill. An upkeep-only building fills at the mean of its input fills (decoded).
- Building output = `output` x level x employment share x (1 + production efficiency) x fill x access. Production efficiency = local + owner global production efficiency + raw material in province share + `PRODUCTION_EFFIENCY_BONUS_PER_LEVEL` x (level - 1) (decoded; save: building demand within 1% in 93% of 2,499 pairs with stable employment).
- Each month the profit check moves a building's hiring target by `UNPROFITABLE_BUILDING_WORKERS_LAID_OFF_PERCENTAGE` or `PROFITABLE_BUILDING_WORKERS_REHIRED_PERCENTAGE` (decoded). The daily hiring step is not decoded.
- Temporary demand: each market entry is a goods demand x scale, with a month counter. In MnT it was 44% of all demand in 1338, mostly provisions (save).
- Units, constructions, roads and consumption (minting, slave demand) were 3.6% of demand in 1338 (save).

### Market price of a good (exe 1.4.9, 2026-12-10)

Each fact names how it was confirmed. "Emulated" means the engine function ran on test inputs and matched a written port.

- Each month a market moves the price of each good part of the way to a target price: new price = price + `MONTHLY_PRICE_CHANGE` (0.05) x (target - price) (decoded, 0x14324b110).
- The price step runs in the monthly PostTrades task. It comes after merchant trades, burgher trades and the stockpile cap, so the step uses this month's trade flows (decoded, task body 0x1432646c0).
- Target price = `default_market_price` x ratio. Ratio = (D + k x S) / (S + k x D). S is supply, D is demand, k is the current age's `price_stability`, capped at 1 (decoded 0x14325cb60; emulated, 11 cases matched).
- Save check (1.4.9, MnT 1537 save, age 4: k 0.06, `max_price` 5): last month's price from the price history plus one step with this formula gave the saved price in 950 of 972 non-food goods entries, within 0.01%. The misses were mod goods (credit), slaves with no supply or demand, and one masonry entry.
- The engine adds `SUPPLY_AND_DEMAND_STABILITY_OFFSET_CONSTANT` (1) to S and to D before the ratio. S or D below 0 counts as 0. When S and D are both 0 or less, the target is the default price (emulated).
- The ratio is clamped to the current age's `min_price` and `max_price` (decoded; emulated). The game shows this range in the tooltip key `PRICE_RANGE_IN_AGE` (vanilla loc).
- Vanilla ages set `price_stability` 0.1, 0.1, 0.08, 0.06, 0.04, 0.02 and `max_price` 3, 3, 4, 5, 5, 5. No vanilla age sets `min_price` (read from `in_game/common/age/00_default.txt`).
- So the ratio runs from about k (supply far above demand) to 1/k (demand far above supply), cut at `max_price`. A lower `price_stability` widens both ends. Example (emulated, k 0.1): S 100 and D 50 give 0.58; S 50 and D 100 give 1.74; S 100 and D 0 give 0.11.
- Goods with a `food` value above 0 get their demand multiplied by 1 + `FOOD_PRICE_IMPACT_ON_PRICES` (0.25) when the market food price (market +0x88) is above `FOOD_PRICE` (0.05). The test reads goods field +0x3f0 > 0 (decoded; emulated). The `food_value` trigger reads the same field, so it is `food` (decoded 1.4.10, trigger value function 0x141da64d0). A 1537 MnT save showed no boost because MnT sets `FOOD_PRICE_IMPACT_ON_PRICES` to 0.
- Tariffs add to the ratio after the clamp: ratio + tariff x `TARIFF_PRICE_IMPACT` (0.25) x (1 + `tariff_impact_on_price`). A tariff of 0.4 gave ratio 1.1, and 1.15 with `tariff_impact_on_price` 0.5 (emulated). Because the term comes after the clamp, a tariff can push the price above `max_price`.
- The country for the tariff and for `tariff_impact_on_price` is the owner of the market center location (decoded). The engine caps that country's import tariff rate with `max_tariff` and `max_trade_subventions` (see "Merchant power, merchant capacity and tariffs"). Where the raw rate is stored was not decoded.
- The supply S in the formula is not the plain market supply. S = supply - burgher imports - merchant imports + `BURGHER_TRADE_IMPACT_ON_SUPPLY_SCALE` (0.25) x max(0, burgher imports - burgher exports) + `TRADE_IMPACT_ON_SUPPLY_SCALE` (0.75) x max(0, merchant imports - merchant exports), floored at 0 (decoded 0x14324ac30; emulated).
- The demand D works the same way with exports. D = demand - burgher exports - merchant exports + 0.25 x max(0, burgher exports - burgher imports) + 0.75 x max(0, merchant exports - merchant imports), floored at 0 (decoded 0x1432570d0; emulated). The two scales are `BURGHER_TRADE_IMPACT_ON_DEMAND_SCALE` and `TRADE_IMPACT_ON_DEMAND_SCALE`.
- So only the net trade flow of a good moves its price, and burgher trade moves it a third as much as merchant trade.
- The country modifier `export_impact_on_demand` multiplies both demand scales by (1 + value), each clamped to 0..1. The engine reads it from the owner of the market center location (decoded, not checked).
- S also gets `STOCKPILE_TRADE_IMPACT_ON_SUPPLY_SCALE` x the stockpile release (see "Market stockpile"). Vanilla sets that scale to 0, so a full stockpile does not lower the price (emulated with 0.5: a release of 10 added 5 to S).
- A merchant trade adds its planned volume to the exporting market's demand, but moves only the amount the stockpile can give. The importing market gets the moved amount as supply and stockpile (decoded 0x1425ddfd0). With `TRADE_IMPACT_ON_SUPPLY_AND_DEMAND = no`, trades do not add to supply or demand.
- After the step, each market goods entry stores a price impact = (price - default price) / default price, clamped to `MIN_PRICE_IMPACT` (-0.33) and `MAX_PRICE_IMPACT` (3.0). The market also keeps the last 120 monthly prices of each good (decoded 0x143249bd0). Goods demand impacts read it (next lines).
- The save stores this value per goods entry as `impact`. Example: clay at price 0.58179 and base 0.25 has `impact=1.32716` (save read, 1537).
- A goods demand (a `goods_demand` block) has a price impact in each market: the sum over its goods of (amount / total amount) x that good's clamped price impact. The save lists these per market under `impacts` (decoded 0x14315cbb0 and 0x1428a37d0; save read: `mill_construction` = (0.5 tools at 0.92514 + 4 masonry at 0.22173) / 4.5 = 0.29989, saved 0.29988).
- So no goods demand impact can go below -0.33 or above 3.0. Single-good demands such as gold sit at exactly 3 when the good is very expensive (save read).
- `relative_raw_material_price` = (price of the location's raw material in its market - `default_market_price`) / `default_market_price`. It is a fraction, not a percent: -0.5 means half the base price. It has no clamp, and it returns 0 when the location has no market or no raw material (decoded, trigger value function 0x14317c2e0).
- The script docs list the market links `target_price` (the target) and `market_price` (the current price).

### Market food price (exe 1.4.10, 2026-12-15)

- Each month a market moves its food price part of the way to a target: new price = price + `MONTHLY_PRICE_CHANGE` (0.05) x (target - price). It uses the same define as goods prices (decoded 0x14321c500; the caller 0x143255640 adds the step to market +0x88).
- Target = max(0.01, ratio x `FOOD_PRICE`). The ratio comes from the market food stockpile, its maximum and the monthly food balance, the values the GUI shows as `GetFoodStockpile`, `GetMaxFoodStockpile` and `GetMonthlyFoodBalance` (decoded; emulated, 3,000 random cases matched a port).
- Food deficit (monthly balance below 0): months of food = stockpile / deficit, and ratio = 5 / months. So 5 months of stores give the base `FOOD_PRICE`, 1 month gives 5 times it. An empty stockpile gives the age `max_price`. The 5 is fixed in the engine.
- No deficit (balance 0 or more): ratio = `min_price` + (1 - `min_price`) x (1 - fill), with fill = stockpile / maximum stockpile, clamped 0 to 1. So an empty store gives the base price and a full store gives `min_price` (0 in vanilla ages). The price never goes above `FOOD_PRICE` while the balance is positive.
- The ratio is clamped to the current age's `min_price` and `max_price`. A market with a maximum stockpile below 0.00001 uses ratio 1 with no clamp.
- The food price does not read the prices or supply of food goods. Goods prices read the food price only through `FOOD_PRICE_IMPACT_ON_PRICES` (see "Market price of a good").
- Each location gets `expensive_food_in_location` or `cheap_food_in_location` from its market's food price: scale = (food price - `FOOD_PRICE`) / `FOOD_PRICE`, clamped to -0.5..0.5. Above 0 applies the expensive modifier at that scale; below 0 applies the cheap modifier at minus that scale. With `FOOD_PRICE` 0, every location gets the expensive modifier at 0.5 (decoded 0x1431b3fd0, location update).

Keywords: food price, FOOD_PRICE, food stockpile, food balance, months of food, expensive_food_in_location, cheap_food_in_location, FOOD_PRICE_IMPACT_ON_PRICES
Related: Market price of a good; Market stockpile; pops.md engine-applied static modifiers

### Market food capacity (exe 1.4.10, 2026-12-19)

- Market food maximum = the sum over its provinces of `FOOD_CAPACITY_FACTOR` (1.0) x the province's food capacity. A province counts in the market of its capital location, even when its other locations belong to another market. Market access does not matter (decoded 0x14324cb30, 0x14335e5f0; market +0x68, province +0x5c0).
- Province food capacity = the sum over its locations of `local_food_capacity` x max(0, 1 + owner `global_food_capacity_modifier` + the location's `local_food_capacity_modifier`). The owner's `global_food_capacity` is added once per province, not once per location, and is scaled by the global modifier in the same way (decoded 0x143356580, 0x144007500).
- The market store and the province stores are separate. So a province's capacity counts twice in the world's food storage: once for its own store and once for its market's store.
- Once a month, after the food purchases, the engine clamps the market food to 0..maximum. Food above the maximum is deleted (decoded 0x143255640).
- Population, market center, roads and `maximum_stockpile_capacity` play no part. `maximum_stockpile_capacity` caps goods, not food. No engine code reads the define `REGIONAL_FOOD_BASE_CAPACITY`.
- Save check of the market sum only: the stored province capacities add up to the stored maximum of every market in two MnT saves, 1437 (121 markets) and 1787 (136 markets). The province formula is from the code alone. The save leaves out a province capacity of exactly 100, the default.

Keywords: market food stockpile, maximum food stockpile, food capacity, market_max_food, GetMaxFoodStockpile, local_food_capacity, global_food_capacity, local_food_capacity_modifier, global_food_capacity_modifier, FOOD_CAPACITY_FACTOR, province_max_food, granary
Related: Market food price; Food sales and purchases between provinces; Market stockpile

### Food sales and purchases between provinces (exe 1.4.10, 2026-12-19)

- Each month a province with access to its market sells all stored food above `FOOD_PROVINCE_LOCAL_RESERVE_RATIO` (0.75) x its capacity. The sale is also the only way its food reaches the market store (decoded 0x14335e5f0, province +0x5d8 negative). A province below that level with a food deficit buys from the market store (decoded 0x143255640, province +0x5d8 positive).
- Sale income = food sold x market food price, shared between the crown (by crown power) and the estates. No modifier and no define of its own enters the crown's share (decoded 0x1427613d0). `food_purchase_efficiency` acts on purchases only (decoded 0x142780d30).
- The sale income cannot be switched off alone. The price target has a fixed floor of 0.01, so `FOOD_PRICE` 0 still settles near 0.01. `MONTHLY_PRICE_CHANGE` 0 would freeze the price, but goods prices use the same define (decoded 0x14324e450). A reserve ratio of 1 or more stops the sale, and with it the supply of the market store.
- New markets start at a food price of `FOOD_PRICE` (decoded 0x1425d5e30).
- `market_monthly_food_balance` (market scope) reads market +0x30: food sold to the market minus food bought from it, plus the store's own decay (decoded 0x141de71b0). `market_food_traded` reads +0x78, a different field. In a 1437 MnT save the balances summed to 181,054, equal to province sales (209,754) minus province purchases (28,700).
- So `market_monthly_food_balance` x `food_price` is the net gold the food trade adds to the world in that market, as long as `food_purchase_efficiency` is 0.
- The market sells food to its provinces in three passes (exe 1.4.10, decoded 0x143255640, 2026-12-21). Pass 1 tops a province up to `FOOD_PROVINCE_LOCAL_RESERVE_RATIO` x its capacity. Pass 2 shares only the market food above `FOOD_PROPORTION_TO_PRESERVE_IN_MARKET_IF_POSSIBLE` (0.25) x the market maximum, in proportion to each request. A province with a deficit asks in pass 2 for at most `FOOD_PASS2_MAX_MONTHS_OF_DEFICIT` (3) months of its deficit. A province with no deficit asks for its whole free capacity.
- So a market above 25% full refills its surplus provinces to 100%, and the next month they sell everything above 75% back. Market food and province food then swap about 25% of the provinces' capacity every month (tested in game, Castile 1586: +10,500 and -7,600 in turn). Setting `FOOD_PROPORTION_TO_PRESERVE_IN_MARKET_IF_POSSIBLE` to 1 switches pass 2 off.
- The monthly province food update (exe 1.4.10, decoded 0x14335d460, 2026-12-21) adds the month's food change to the stockpile with a cap of 2 x capacity (0x143357050). The sale then sells all of it above `FOOD_PROVINCE_LOCAL_RESERVE_RATIO` x capacity, and only after the sale is the stockpile capped at its capacity. So a province sells its whole monthly surplus, up to 2 - the reserve ratio times its capacity in one month; any surplus past that is lost.

Keywords: food sale, food income, food expense, food_purchase_efficiency, FOOD_PROVINCE_LOCAL_RESERVE_RATIO, market_monthly_food_balance, market_food_traded, FOOD_INCOME, crown power, FOOD_PROPORTION_TO_PRESERVE_IN_MARKET_IF_POSSIBLE, FOOD_PASS2_MAX_MONTHS_OF_DEFICIT, food oscillation
Related: Market food price; Province food balance

### Province food balance (tested in game, 2026-12-16)

- `province_monthly_food_production` (province scope) is the province's net food change per month, not its production. It equals the GUI value `Province.GetMonthlyFoodChange` and the headline of the province food tooltip.
- Value = the sum over the province's locations of `food_production` + `food_consumption` (the trigger returns consumption as a negative number), minus the stockpile decay. Market purchases and sales and food eaten by armies are not in it. 5,011 of 5,011 provinces matched within 0.01.
- Decay = max(0, owner `global_food_decay` + capital `local_food_decay`) / (1 + max(0, sum of `local_food_preservation_efficiency_modifier` over the province's locations)) x `province_food`. The province food tooltip lists the decay in the province capital's line, so the capital shows less than its production minus consumption.
- A location's `GetFoodsOutput` equals its `food_production` + `food_consumption` at every location except the province capital, which also carries the decay.
- `Province.GetMonthlyFood` is last month's realized value, and `GetMonthlyFoodChange` minus food used by armies gives this trigger. `GetMonthlyFoodIncludingMarket` and `GetLastMonthFoodChange` include market trade.
- Cost: one `province_monthly_food_production` read costs about as much as reading `food_production` at every location of the province (14 us against 13 us per province, profiler). The engine computes the sum on each read.

Keywords: province_monthly_food_production, food_production, food_consumption, food decay, local_food_decay, global_food_decay, local_food_preservation_efficiency_modifier, province_food, GetMonthlyFoodChange, GetFoodsOutput
Related: Market food price; Market stockpile

### Market stockpile (exe 1.4.9, 2026-12-10)

- Each good in a market has its own stockpile. The cap is the same for every good: the `maximum_stockpile_capacity` modifier of the market center location (decoded 0x1425dec40). Vanilla GUI reads the same value (`Market.GetCenterLocation.GetModifierValueFixed('maximum_stockpile_capacity')`).
- Vanilla sources of the cap: the static modifier `market_center` gives 25, `development` gives 5 (scaled by development), and market buildings give 20 to 100 (entrepot 20, market_warehouse 25, trading_hub 30, customs_house 50, funduq 50, stock_exchange 75, clearing_house 100) (read from vanilla files).
- Once a month, in PostTrades after burgher trade, the engine clamps each stockpile to 0..cap. Goods above the cap are deleted, with no payment (decoded 0x1425dec40). Within the month a stockpile can go above the cap.
- Merchant trades take goods out of the exporting stockpile and put them into the importing stockpile in the same pass (decoded 0x1425ddfd0). A merchant trade moves at most the exporting stockpile, at most a per-good export amount (entry +0x70, not decoded) and at most its planned volume.
- Stockpile release ("extra trade" supply): when a stockpile is at least `MARKET_MIN_STOCKPILE_TO_ALLOW_EXTRA_TRADE` (0.5) of the cap, the market offers stockpile x `MARKET_STOCKPILE_PERCENTAGE_FOR_EXTRA_TRADE` (0.05) x ramp as extra supply for trade. The ramp rises from 0 at fill 0.5 to 1 at `MARKET_STOCKPILE_FULL_EXTRA_TRADE_THRESHOLD` (0.75) (decoded 0x14325d690; emulated).
- A release that ran last month continues below 0.5. Then the ramp goes from 0 at fill 0.4 to 1 at fill 0.5. The 0.1 band is fixed in the engine (emulated: fill 0.45 gives 1.125 of a 100 cap with last month's release, 0 without).
- Re-read on 1.4.10 (0x1432609d0): above the 0.5 threshold, release = stockpile x 0.05 x (fill - 0.5) / (0.75 - 0.5), capped at a ramp of 1. The continuing release below 0.5 uses (fill - 0.4) / 0.1. So a stockpile that falls just below 0.5 releases almost the full 5%, and one just above 0.5 releases almost nothing. A market with a cap of 0 releases nothing. The save stores the release as `extra_supply_from_stockpile`; in two MnT saves no provisions release was above 5% of its stockpile.
- No define ties demand to a good's own stockpile. The three release defines have one reader (0x1432609d0), and `STOCKPILE_TRADE_IMPACT_ON_SUPPLY_SCALE` has one reader, the supply used for the price (0x14324df80). All four are global: they act on every good in every market.
- Save check with the scale at 1 (MnT 1387, 1.4.10, start 0, full 1.0, share 0.01): the release followed stockpile x 0.01 x fill, and it lowers prices in step with release / supply. Against a run with the scale at 0, the median price fell 6% where the release was near 0, 16% where it was 10% to 30% of supply, and 46% where it was above supply. One capacity serves every good, so a good with a small monthly supply is affected most.
- The release only feeds trade routing. It changes the price only through `STOCKPILE_TRADE_IMPACT_ON_SUPPLY_SCALE`, which is 0 in vanilla.
