# AI: How It Scores and Chooses Buildings

## AI building choice

Keywords: AI building score, utility, ai_construct_weight, production method choice, profit check, worker filter, urbanization gate, rural_settlement, margin, parallel production lines, financing slot, exe trace
Related: [Building Prices, Prices, and Goods Demands](../systems/economy.md#building-prices-prices-and-goods-demands), [Prices, Demand and Markets](../systems/economy.md#prices-demand-and-markets), [Markets and trade](../systems/economy.md#markets-and-trade), [Buildings](../systems/economy.md#buildings), [Production Methods](../systems/economy.md#production-methods), [Building obsolete](../systems/economy.md#building-obsolete), [Estate buildings](../systems/government-and-estates.md#estate-buildings), [2. When a modifier building gets built](overview.md#2-when-a-modifier-building-gets-built), [Plain answer for mod authors](build-gates.md#plain-answer-for-mod-authors), [More AI Building Facts](#more-ai-building-facts)

### How the AI scores a building (Ghidra 1.4.0 and 1.4.9, 2026-11-20)

Source: SUL `tools/ai_build_sim/README.md`. That file has the fixed-point detail, the exe map and the verification tables. The 1.4.9 scorer is `FUN_147ec6750`; a 1337 MnT capture of 53,300 building rows matches it to 4 decimals.

Score:
- The score is a running sum of terms. Each multiplier scales the sum of the terms before it, not the terms after it.
- `ai_construct_weight` is one more term ("Scripted utility"). It adds to the engine terms and does not replace them.
- The profit check (below) can set the score to 0 before the bonus terms run. An upgrade is never checked.

Terms, in scorer order:

| Term | What it adds |
|---|---|
| Costs | the build price as a loss of gold, valued on the gold curve, x 1.2 |
| Profit to state | the summed monthly profit of all slots as a gold income, delayed by the build time |
| Estate enrichment | like profit, x 0.15 (0 in MnT) |
| AI Bias (goods) | the country's AI bias for the output goods; minus for an input in shortage |
| Food Utility | output x the food value of the goods |
| Consuming Input Goods Shortage | minus, for inputs the market lacks; not for upgrades |
| Export profit | margin gate; after `AI_EARLY_GAME_MONTHS`; output x profit per traded unit, less as the surplus grows |
| Local oversupply | minus, when the market stockpile is near its cap |
| Producing Input Goods Shortage | margin gate; output that fills a shortage other buildings have |
| Missing pop need | margin gate; output that fills unmet pop demand |
| Producing / Consuming X used in construction | margin gate; construction goods the country needs (see The profit checks) |
| Missing military goods | margin gate; capital market only, when a top tier unit lacks the goods |
| Clergy ratio / Nobles ratio | employment for the state religion clergy or the primary culture nobles |
| Loss of satisfaction | only when the AI considers removing a building |
| Modifiers (Scaled, Unscaled, Capital, Market Center) | each modifier valued as the AI currency it changes (manpower, food, growth, ...) |
| Upgrading Building | `AI_UPGRADE_BUILDING_UTILITY` |
| Removal of obsolete upkeep | for a building that obsoletes another: the upkeep it saves |
| AI Bias (building) | the country's AI bias for the building type |
| Scripted utility | `ai_construct_weight` |

"Margin gate" means the term runs only when the last-slot margin is above `AI_PROFITABILITY_THRESHOLD_FOR_MISSING_GOODS_UTIL`.

Multipliers:
- Too low profit/profit margin: x0 (see The profit checks).
- Peasants in city: x `PEASANT_BUILDING_IN_CITY_UTILITY_MULT` for a peasant or laborer building that a rural rank allows, built in a city.
- Per capita factor: in a city with few available peasants per pop (`AI_UTILITY_PER_CAPITA_THRESHOLD`), x `AI_UTILITY_PER_CAPITA_BASE_EMPLOYMENT` / employment. It applies to every building type in that city, new buildings and new levels alike. With `employment_size` under 0.3 the factor is above 1.
- Rural building forbidden due to urbanization: x0, in rural locations only (see Urbanization gate).

### Worker filter (Ghidra 1.4.9, `0x147ec59a0`, 2026-12-05)

The candidate generator (`0x1481e77d0`) runs this check before the scorer. A blocked building is never scored or queued. The scorer runs it too, but only to write the breakdown text.
- It checks only a new building: a location that has no building of that type for this owner. New levels of an existing building skip it.
- `AI_ignore_available_worker_flag = yes` skips it (granary, university, library, governors, training fields).
- Check A, for every new building of any pop type: block when laborers + available peasants - jobs of all buildings under construction at the location < laborer cap + laborer jobs under construction + 1. The text names peasants: "Already lacking Peasants workers needed for promotion".
- Check B, for the building's own pop type: block when available pops of the type <= its jobs under construction, the type's cap is not 0, and the type's size <= 0.99 x its cap.
- The cap function (`0x1433b3d80`) does not test `has_cap`, so peasants have a cap value too: peasant jobs minus raised peasant levies. Check B therefore blocks a new peasant building only when peasants are already under 99% of that value.
- "Available" (field +0x20 of the per-type location stats) = max(0, `unemployed_pops_of_pop_type_in_location`), that is pops minus jobs, floored at 0. Field +0 = cap, +8 = jobs, +0x10 = raised levies. Frida at `0x147ec5ae6`, MnT game 1838-01, one month: 522 of 553 locations matched a script dump at month end; the 31 others differ by the month's pop growth or by one finished building (1.0). Every location with negative unemployed peasants read 0.
- Moving jobs from laborers to peasants never tightens check A. Each moved job lowers the laborer cap by 1 and lowers available peasants by at most 1; once peasants are fully employed (available 0), it lowers only the cap. Laborer jobs under construction count twice in check A, peasant jobs once.
- The profit term does not read hiring. The scorer values a building as fully staffed.

How gold is valued:
- The AI values gold on a curve per country with strong diminishing returns (relative risk aversion 5). The scale of the curve is K = min(`AI_MAX_GOLD_UTILITY_TAX_BASE_MONTHS` x tax base, loan capacity). MnT sets the define to 120.
- Each gold change is weighted by 1 + `gold_importance_modifier` (plus a field of the country economy object). The AI personality and `MnT_ai_gold_importance` act here.
- A country with a low profit margin values gold more: weight x (1 + `AI_GOLD_COST_UTIL_FROM_LOW_PROFIT_MARGIN` x (1 - margin / `AI_PROFIT_MARGIN_TARGET`)), margin = median monthly balance / income. This margin is the country's, not the building's.
- Monthly incomes count for many months. The country discount d sets how many: T = 1 / (1 - d), d between 23/24 and 1 - 1/2400. A rich country (gold large against 50 x tax base) has d near the top, so it values future income more. A country in debt has a lower d, set by the slope of its loan interest.
- Profit is delayed: it is multiplied by d to the power of the build months.
- "Profit to state" and "estate enrichment" count location control. At control 0 both are 0 (MnT save of 1437, 1.4.10, 559 scored rows of Castile). The shortage terms, "used in construction" and "Missing military goods need" do not count control, so a building that fills a shortage scores nearly the same at control 0 as in the capital.
- The gold a cost is valued from is the treasury minus the debt (591 gold with 300 debt is valued from 291).
- `gold_importance_modifier` multiplies cost and profit alike. When the gold terms of a building sum below 0, a higher value pushes the score further down and drowns the shortage terms.
- The 1.4.10 scorer is at 0x147ecf790. The `ai_debug` flag is at 0x14fc2d640 and `GameStateTick.ForceSerial` is at 0x14fb8b86e (matched by code bytes, capture works).

Queue and starts:
- The queue is the country's positive candidates, highest score first, scored at the last rebuild.
- A country iterates the queue on a fixed day in some months. The number of months between turns falls with rank: k = max(`AI_CONSTRUCTION_DAILY_RANK_BASE_DIVISION` - 1 - rank level, 1).
- A country in saving mode High starts nothing.
- A start needs gold >= `AI_BUFFER_TAX_BASE_FACTOR` (3) x tax base and gold >= the price. The iteration stops at the first entry the country cannot pay.
- It skips a type already under construction in max(`AI_ALLOWED_PARALLEL_SAME_TYPE_CONSTRUCTION_MINIMUM`, locations x `AI_ALLOWED_PARALLEL_SAME_TYPE_CONSTRUCTION_RATIO`) places.

Not scored by this scorer:
- Governors: `HandleProximityBuildings` places them, only when the country rebuilds its queue, its tax base is at least `AI_LOCAL_GOVERNOR_TAX_BASE_THRESHOLD`, and the `AI_PROXIMITY_CANDIDATE_UPDATE_CHANCE` roll passes.
- Roads: "Estimated Utility from taxbase/pop" is a monthly gold income valued like profit: proximity gain / 100 x tax base x 0.75 x 0.3 x `AI_ROAD_TAX_ESTIMATE_MULTIPLIER`.

### Urbanization gate (Ghidra 1.4.9, `0x147ebf320`, 2026-12-12)

The scorer gives x0 with the text "Rural building forbidden due to urbanization" (site `0x147ec6fbf`, again at `0x147ec7d70`). Read statically, not checked live.
- The gate runs only in a location whose rank is not an established city (rank +0x308, GUI `LocationRank.IsCity`, set by `is_established_city = yes`). In vanilla ranks that is `rural_settlement` only. Towns, cities and megalopolises never apply it.
- It blocks a building type that is on the country's forbidden list. `0x147ebf320` builds that list once per AI and keeps it (flag at AI +0x4fb0, list at AI +0x4f98).
- The list builder iterates the building types at country +0x138 and keeps only types with a method that produces a good (building type +0xd94).
- A "rural" type has `rural_settlement = yes` among its rank flags (building type +0x548 marks that rank flags exist, +0x510 holds them; the database keeps the `rural_settlement` rank at +0xf70). Every other producing type is "urban-only", including a type with no rank flags.
- A rural type goes on the list when an urban-only type has a method that produces the same good. Only methods count whose inputs are all in stock (market amount > 0) in every market where the country already owns or builds that type. A type the country does not own anywhere counts with all its methods.
- So a rural type that can stand in a rural location is never built by the AI when an urban-only type makes its good. A rural type that can stand only in towns and cities (for example `location_potential = { is_city = yes }`) is not affected.
- A method with no `produced` good counts as a shared good too. The code does not check that a method makes anything, so an urban-only producing type and a rural producing type that both hold an empty method (such as `mnt_no_credit_financing`) match, and the rural type goes on the list. Capture of 20 AI countries (1.4.10, 1837, 2026-12-21): all 482 blocked candidates had the empty method, and 0 of 133 producing rural candidates without it were blocked. With `rural_settlement = yes` and `location_potential = { is_city = yes }` on the 30 MnT urban-only types that held it, blocked RGO tiers were built in a one-year headless run.
- The fix for a mod: give the urban-only type `rural_settlement = yes` and keep it urban with `location_potential = { is_city = yes }`. It is then rural for this check but cannot be built in a rural location.
- `setup_only` rank flags live in a second map (building type +0x550, marked by +0x588), not in the +0x510 map that this check reads. So `rural_settlement = setup_only` (vanilla `cathedral`) counts as urban-only. A location pass (`0x1426a1a00`) keeps an existing building only if one of the two maps allows the location's rank.
- Game start adds estate buildings that setup does not name, and it checks only the rank flags, not `allow` (tested 2026-12-12). `cathedral` with `rural_settlement = yes` and `allow = { is_city = yes }` went from 79 to 920 rural cathedrals on day one, in places such as Delhi and Yuan. `location_potential = { is_city = yes }` does stop it: the same `cathedral` with the limit there kept 79 rural, 76 town and 62 city cathedrals at game start and after a year, as vanilla.
- Open: what country +0x138 holds (all building types, the unlocked ones, or the ones the country can build). It decides whether foreign or unique building types count as urban-only.

### Production methods in the AI score (Ghidra, 1.4.0 and 1.4.9, 2026-11-19)

- Profit: for each production method slot (`possible_production_methods` list), the AI takes the most profitable method whose inputs the market holds. The score adds these together over all slots.
- Margin checks: the building margin is never part of the score. It is used only as a pass/fail check, at two thresholds. Below `AI_BUILDING_PROFIT_MARGIN_THRESHOLD` (1.2) the whole score becomes 0. Below `AI_PROFITABILITY_THRESHOLD_FOR_MISSING_GOODS_UTIL` (MnT 1.05) some bonus terms are skipped (see The profit checks below).
- Both checks read one margin only: the margin of the method the AI picked in the last slot. Every method in the last slot is a candidate, and the AI picks by profit, not by margin. Method order in a slot decides only ties (the later method wins).
- The other slots do not affect the margin check. When no method of the last slot has its inputs in the market, the margin of the slot before it stays.
- The scorer's slot loop (`FUN_144a13150`) calls the chooser with its unlock flag (argument 6) set to 1. The chooser then skips a method that fails its advance unlock list, `potential` or `allow` for the country. A locked method is never the last slot's choice (Ghidra 1.4.9, 2026-12-07).
- Inputs check in the chooser: each input amount <= market stockpile (floored at 0) + a second market field (entry +0x80, not decoded).
- Method profit `FUN_142434200`: a method with no produced good returns profit 0 and does not write a margin. Otherwise margin = revenue / max(input cost, 0.001), profit = revenue - input cost.
- An empty method (no inputs, no output) that passes its unlock checks IS a candidate in the chooser. It has profit 0, so it wins over every loss-making method, and the chooser then writes margin 0 (its local margin starts at 0 and the profit function does not set it). Frida 1837-04 to 06, MnT 500-year game: in slots with `mnt_no_credit_financing`, the chooser picked it in 51,012 of 58,496 calls and wrote margin 0. This replaces the fruit_no_provisions reading below.
- New levels of a built building skip the chooser: the scorer passes the building's active methods, and each one writes its margin in turn. An active method with no produced good writes nothing, so the margin of the line before it stays (Ghidra 1.4.9 `f_144a13150.c`, not measured).
- Gate site 0x147ec8df8: rbp+0x7a8 margin, rbp+0x800 summed profit, rbp+0xa00 building type (+0xd94 producing flag), byte rbp+0x7cc priority skip. Frida 1837-08 to 10, financing-slot buildings: 40,257 producing scorings, margin 0 in 24,924, below 1.2 in 34,114, at or below 1.05 in 30,829; zeroed 22,747, of which 12,431 by the margin alone (summed profit passed). Other producing buildings: 9,802 scorings, margin 0 in 159, zeroed by the margin alone 105.
- Decompiled C and addresses: SUL `tools/ai_build_sim/README.md`.

### Production method lines (user, 2026-12-05)

- Each `possible_production_methods` or `unique_production_methods` block on a building is one production or maintenance line. The building runs every line in parallel.
- An `INJECT` that adds a second block adds a second parallel line. Adding a method to an existing block adds an alternative method in that line.
- `every_production_method_of_building` lists the methods of every line together, so it does not show the lines (probe 2026-12-05).

### Production method switching on built buildings (Ghidra 1.4.9, 2026-11-24, `0x147eb8d90`)

- Two callers run the switch. The AI construction dispatcher `0x147eb4230` runs it for AI countries. `0x147f05ff0` runs it for a player only when the "Production Methods" automation is on (automation category 0xc in country+0x4e28).
- AI cadence: once a month on day (country id mod days in month), the same day as the construction walk. Rank is clamped to 1-4. Below rank 4 the switch runs only every (5 - rank) months: county 4, duchy 3, kingdom 2, empire every month. Two country fields (country+0x3f64, +0x7f4) remove that limit when not zero; they are not decoded.
- The switch looks only at slots with two or more methods. For each slot it calls the chooser `FUN_142865cd0`, then the allow check `FUN_1425a92e0` (potential and allow of the method).
- The chooser picks the method with the highest profit among the methods whose inputs the market holds (each input: market stockpile >= the amount). A method with no inputs always passes. Ties go to the later method in the slot.
- When no method passes, the chooser falls back to the method with the highest value at method+0x290 (not decoded). When none has a value above 0, it falls back to the first method of the slot.
- The current method gets profit 0 when its inputs are not in the market.
- Switch rule: switch when best profit - current profit >= `PRODUCTION_METHOD_AUTO_SWITCH_MARGIN` (0.10) x the larger of |best| and |current|. The building switches without this check when it has no current method.

### Parallel production lines on built buildings (Ghidra 1.4.9, 2026-12-07)

- Each line has its own runtime object in the building's line list (building +0x18, count +0x24, one pointer per line, in line order). Line object: +0x10 the active method, +0x18 the building, +0x20 the line's input fulfillment (1e5 = 100%).
- Monthly update, per location (`FUN_143238550`): for each building it first sets +0x20 of every line to 1.0 (store at 0x1432386b3), then calls `FUN_14323e7a0` once with the commit flag set.
- `FUN_14323e7a0` iterates the lines one by one. For each line it computes that line's fulfillment from that line's inputs only, writes it to that line's +0x20 (store `mov [r14+0x20], rbx` at 0x14323ea00), and scales that line's output and input use by it. No term reads another line's fulfillment. Line position has no rule of its own: the first, middle and last line run the same code.
- Fulfillment of one line: for each input, available = market goods entry +0x80, needed = amount x building scale. Buildings with a producing method (building type +0xd94 = 1) take the lowest available/needed over the inputs (`FUN_143237fd0`). Upkeep-only buildings (+0xd94 = 0) take the average over the inputs (`FUN_14323e270`). A line with no inputs gets 1.0.
- A line whose method produces a good (method +0x2b0 valid): goods sent to the market = output x fulfillment x a location factor (market add at 0x14323f243). At fulfillment 0 the line sends nothing and buys nothing. A line without a produced good: it buys its inputs at fulfillment x scale and adds the upkeep cost x fulfillment to building +0x48. Its shortage only lowers what it buys and pays.
- `category` is not read in this update. The split is only "has a produced good or not". An MnT financing method with `produced` and `output` runs as a producing line, so its shortage cuts only its own output.
- Shared goods: each line takes its goods out of market entry +0x80 as it runs (`FUN_143237000`). A line that needs the same good as an earlier line (or an earlier building in the location) sees less of it. Where entry +0x80 is refilled each month is not decoded.
- A producing line with several inputs makes nothing when one input is missing, however small the amount. Headless saves had fully staffed buildings with `building_profit` 0 because 0.05 cloth was missing (1.4.10, 2026-12-22). So do not put a good, or the food of the workers, in the same method that makes that good: in a market without it, the method can never start. Put it in its own method without `produced`, in a slot before the last one.
- Indirect link: the whole-building profit sums all lines. A short line changes that sum and the building's profit meter (building +0x66). What +0x66 drives is not decoded.
- `is_lacking_goods` (evaluator 0x141a00100) and the GUI `LocationBuildingItem.IsLackingInput` (0x147d4f950) read the same thing: the average of +0x20 over all lines < 1.0. Any short line makes it yes, including upkeep lines and financing lines. `mnt_wealth_plan_building_lacks_inputs` uses it.
- Result: the rule "if the first method block has its inputs unmet, the entire building produces nothing" is false in 1.4.9. A method with a scarce input can go in any line. It stops only its own line's output. It does set `is_lacking_goods`. Put it after a line that needs the same scarce good, or that line loses its claim on it.
- Live check, Frida 1837-11 (MnT): hardware watchpoints on three line objects saw only two writers in one month, the reset at 0x1432386b3 and the per-line store at 0x14323ea00, once each per line. Snapshot 1837-10: `RGO_building_fish` had line 1 (`PM_RGO_fish_basic`) at 1.0, lines 2 and 3 at 0 and the financing line at 1.0. The per-line output under a short sibling line was not measured: the output probe crashed the game (hook at 0x14323ea00 covered the jump target 0x14323ea04).

### The profit checks (Ghidra 1.4.9, 2026-11-20, scorer `f_147ec6750.c`)

- Define addresses, confirmed through the define-name registration: `AI_BUILDING_PROFIT_MARGIN_THRESHOLD` 0x14fb7f418, `AI_BUILDING_PROFIT_THRESHOLD` 0x14fb7f420, `AI_PROFITABILITY_THRESHOLD_FOR_MISSING_GOODS_UTIL` 0x14fb7f430. Only the building scorer reads them.
- Profit check (line 2254): it fails when the summed profit of all slots is below `AI_BUILDING_PROFIT_THRESHOLD` or the last-slot margin is below `AI_BUILDING_PROFIT_MARGIN_THRESHOLD`. A failure gives the multiplier "Too low profit/profit margin" x0.
- Defines are fixed point x 100000 (1.2 reads 120000).
- The check applies only to buildings with at least one method that produces a good (building type +0xd94, set by the engine, not a key). Upkeep-only buildings (sawmill, windmill, granary, governors, forts) are never checked.
- The check is skipped when an output of the chosen methods has `ai_rgo_expansion_priority` above 0 (goods +0x410). In MnT: lumber, stone, clay, iron (0.025), gold, silver (0.2), masonry (0.25). The gate tests only > 0. The size matters in one other place: FUN_147ee9cb0 (monthly, per market) adds priority x (market ratio - 0.8) into a per-market goods table, and the scorer term "Producing/Consuming <good> used in construction" (FUN_147ed4a70) multiplies that table value by the building's goods amounts. A large value therefore adds a construction-goods bonus; 0.001 keeps that bonus near zero. FUN_1480b8e60 also reads the table, but only as > 0. Market ratio = (demand - a demand part at entry +0xe8, 0 for provisions) / supply of that good in the market (entry +0x30, +0x28; checked against goods_demand_in_market and goods_supply_in_market), 2.0 when supply is 0. The value is 0 once supply reaches 1.25 x demand; the 0.8 is fixed in the engine. Term per output = table value x output amount x a per-country factor (cached at AI context +0xc80, from FUN_147fa1160, which reads the treasury; 32 countries in 1337: 24 to 1282, median 337). Inputs give a penalty only when their price is above the base price. Measured at provisions = 1 (1337-09): the term was the same size as or larger than the whole utility of food buildings (wool +73 on a total of +12, livestock +33, wheat +18, fish +16, villages +2 to +12; the median positive utility of all candidates was 6.6). No MnT building takes provisions as an input. The field skips only the profit check (whole utility to 0). It does not skip `AI_PROFITABILITY_THRESHOLD_FOR_MISSING_GOODS_UTIL`, which removes the bonus itself when the last-slot margin is under 1.2. 1337-12 market state: provisions supply 36,644, demand 32,392, median demand/supply 0.88, median price 0.60 (base 1), so the provisions slots lose money (median slot margin: fruit 0.30, wild_game 0.52, wool 0.78, fish 0.87 to 0.99, wheat 1.09, livestock 2.3 to 2.6). Tools: supply 1,610, demand 2,740, median demand/supply 2.28, 12 markets with no supply, median price 2.85 (base 1.5). Tools at 0.025 (memory flip, 1338-04 to 1338-06): the profit check had set tools_guild utility to 0 in 125 of 187 scorings and market_village (iron to tools) in 299 of 300; after the flip, tools_guild 2 of 46 and market_village 176 of 300. Bonus: tools_guild +3 to +5, market_village +1 to +2, up to +184 and +398 in countries with a high treasury factor. Penalty on tools consumers: -0.1 to -0.7. FUN_1480b8e60 (an AI market function, about 37 calls a day, iterates all goods and compares prices between markets) did the same amount of work with tools at 0 and above 0 (46.3 inner passes per call both months); tools trades went 91 to 101. A/B test 2026-11-20 (provisions = 0.001, new game, 1337-07 to 1338-07): every building whose chosen methods make provisions passed the check; construction starts 469 to 1335, countries that started any 237 to 688, forest_village 0 to 598 (1-5 each in small countries, 10 gold), food RGOs took the top of major countries' queues. A second skip reads a bool from the candidate object (scorer argument 6, vtable slot 1). For AI candidates that function (0x14744dd40) returns 0, so it never skips the check for the AI (Frida: 0 of 10,889).
- `AI_PROFITABILITY_THRESHOLD_FOR_MISSING_GOODS_UTIL` reads the same last-slot margin. Below it the AI drops "Export profit", "Producing Input Goods Shortage", "Missing pop need" and "Missing military goods need". For producing buildings it also drops the clergy and nobles ratio terms, and "Producing/Consuming <good> used in construction" (FUN_147ed4a70): utility for outputs or inputs that are construction goods. "Food Utility" and "Consuming Input Goods Shortage" do not depend on it.
- Superseded 2026-12-07 (see the chooser lines above): an empty method that passes its unlock checks does become the last slot's choice and writes margin 0. The old reading came from MnT fruit RGOs, which recorded the loss-making provisions method (margin 0.31) although `fruit_no_provisions` exists. Under the chooser rules above, that means `fruit_no_provisions` failed its unlock checks for that country.
- MnT measurement (Frida, new game 1337-04-03 to 06-04, 59,256 producing candidates): 80% zeroed by the check. 72% fail the raw profit floor (summed profit under 0.25, for example villages 0.05, mason 0.02, provisions_market -0.6). 9% fail on the last-slot margin only: the food RGOs whose provisions slot loses money (fruit, wild game, wool, legumes, olives 97-100%, fish 90%, wheat 48%). 68% lose the shortage terms.
- Last-slot margin effect, measured (Frida, new game 1337-04 to 06, chooser per slot): of 558 building types, 26 have 2+ method slots. Rejected although the whole building clears profit and margin: RGO fruit 96%, wild game 96%, wool 95%, fish 84%, wheat 73%, fine_cloth_guild 12%. Shortage terms lost although the whole-building margin is above 1.2: the same, plus forest_village 100%, farming_village 65%, fishing_village 27%. Shortage terms kept although the whole building is at or under 1.2: fishing_village 22%, jewelry_guild 3%. RGO livestock is not affected (its milking slot has margin above 3).

## More AI Building Facts

Keywords: AI building score, scripted utility, ai_construct_weight, shortage, governor, roads, bridges, build queue, candidates, defines, AI levers
Related: [Ranks](../systems/map-and-setup.md#ranks), [Modifiers That Scale for Free](../script/modifiers.md#modifiers-that-scale-for-free), [2. When a modifier building gets built](overview.md#2-when-a-modifier-building-gets-built), [Plain answer for mod authors](build-gates.md#plain-answer-for-mod-authors), [AI building choice](#ai-building-choice)

The pages `build-gates.md`, `modifier-valuation.md` and `economy-sliders.md` hold the full exe traces. The facts below are shorter findings from other mods.

- `ai_construct_weight` is the "Scripted utility" term of the AI building score (measured 2026-10-09). The engine adds it to its own terms: cost, profit to state, estate enrichment, modifiers and shortages. It does not replace them; an earlier reading that it did was wrong. In candidates with a positive score, the terms split about: profit 26%, cost 21%, scripted weight 16%, modifiers 15%, estate 11%. Road types and the city upgrade scorer also add it.
- Road types take `ai_construct_weight` (1.4). Its root is the "from" location, `scope:to` is the "to" location, and `scope:builder` is the country that builds (vanilla `road_types/readme.txt`). Road types also take `on_construction_started`, `on_construction_ended` and `on_built`, with root = country, `scope:from`, `scope:to` and `scope:road_type`.
- A country's margin is its median monthly balance / income. When it is below `AI_PROFIT_MARGIN_TARGET`, gold terms get x(1 + w), with w = 3 x (1 - margin / target), so w is at most 3. So in thin-margin countries a scripted weight counts up to 4 times less against gold.
- The gold utility is u(g) = (1 - (1 + g/K)^-4) / 4, with K = min(12 x tax base, loan capacity). A time multiplier from treasury and tax base runs from 24 to 2400. A cost near the size of the treasury makes the score plunge. A 125-gold bridge scored -657 with 100 gold in the treasury and -7 with 400.
- Shortage terms ("Producing X used in construction", input shortages, pop needs, military goods) count the goods of only one method per list. That is the method the per-list chooser picks by profit, the same one the profit term uses. So a method that would fill a shortage but does not win on profit adds nothing, whatever its place in the list. The construction goods term is huge: its median is about 2000x the profit term for lumber and 440x for masonry. It is what makes the AI build against shortages. To make the AI value the other methods, `ai_construct_weight` must add the difference itself.
- The scorer gate reads only the margin of the method the AI picks in the last slot. The score becomes 0 when that margin is below 1.2. So the last slot needs a method with no inputs that still produces output. An empty method (no inputs, no output) does not help. It has profit 0, so it wins over every loss-making method, and then it writes margin 0, which zeroes the score (2026-12-07).
- The AI collects building candidates only through a building's vanilla rank flags (`rural_settlement`, `town`, `city`, `megalopolis`). The location's own rank key does not matter (measured 2026-09-28). A building with only mod-defined rank flags is never queued: in one mod, 20 countries queued 0 to 6 such buildings. Setting the matching vanilla flag to yes whenever a mod flag of that tier is yes raised this to about 275.
- Read the queue split from the console command `building_queue_stats <TAG>` (Buildings, RGO, Roads, Ranks), not only the total. Its output goes to `logs/debug.log` as `console_success` lines. In one mod, restoring vanilla RGO size filled the queue almost only with RGO expansions (245 of 248), not buildings.
- The AI builds few roads and bridges and almost no governors. One mod's 10-year run had 160 road links, 5 bridge levels and 1 governor in the world (2026-10-09). Governors are placed by `HandleProximityBuildings` and are never scored. So `ai_construct_weight` and the road and governor defines change nothing, and `local_governor` was in none of 701 candidate lists. That routine runs only in countries with a tax base of at least `AI_LOCAL_GOVERNOR_TAX_BASE_THRESHOLD` (vanilla 100). It also runs only when a country rebuilds its queue: an empty queue every 6 months, a starving market, or `AI_CONSTRUCTIONS_CLEAR_QUEUE_MONTHS` (vanilla 60). Large countries always have a queue, so they look about once a decade. `AI_PROXIMITY_SOURCE_MINIMUM_DISTANCE` is 150.
- The AI goes through its construction queue every max(`AI_CONSTRUCTION_DAILY_RANK_BASE_DIVISION` - 1 - level, 1) months, where level is the country's rank level. With the define at 6, a county does this every 5 months.
- To change AI behavior, use the levers the engine scores: `ai_weight`, `ai_will_do`, `wants_this_policy_bias`, `ai_construct_weight`, the modifiers its utility reads, and AI-only modifiers like `revoke_privileges_importance_modifier`. Script that takes the action for the AI (for example `construct_building` or `revoke_estate_privilege` behind `is_ai`) goes around the AI's judgment and its costs. If a weight change does not move the AI, compare it with the weights of competing buildings in a save, and check the engine gates.

## Building count limit: stack overflow crash

Keywords: crash, stack overflow, EXCEPTION_STACK_OVERFLOW, building count, building_manager, late game, AI building, 4 MB stack
Related: [AI building choice](#ai-building-choice), [More AI Building Facts](#more-ai-building-facts)

Decoded from three 1.4.10 crash dumps (2026-12-17). Each dump crashed in a different MnT 500-year run, between 1824 and 1831.

- An AI building function (`0x147ec97b0` in 1.4.10) puts one 8-byte slot per building in the world on the stack. It sizes the array from the building database count (`TPdxRefDatabase<CBuilding>`, game +0x108, then +0x14c68).
- The game runs it on a task thread with a 4 MB stack. All three dumps had the same 35-frame call chain, and this one frame took about 4,044,000 bytes of it.
- So the game crashes with `EXCEPTION_STACK_OVERFLOW` once the world holds about 505,000 building instances. The crash report gives no function names.
- The count is of live buildings. The database reuses the slots of destroyed buildings: an MnT 1787 save held 456,219 buildings, and its highest slot index was 456,227.
- One building instance is one building type in one location for one owner. Each company with the same foreign type in a location adds its own instance (1837 save: 330,412 instances, 301,539 location and type pairs). Levels do not add instances, so more building types and wider spread raise the count, and more levels do not.
- In that MnT run the count rose from 146,431 in 1387 to 289,286 in 1587 and 456,219 in 1787.
