# EU5 1.4.9: how the AI values each modifier

Static decode of eu5.exe 1.4.9 (no game run). Tags: DECODED = read from the code and, where a kernel exists, proved on the exe image in an emulator; MEASURED = seen in live game data; UNVERIFIED = not proved.

## Plain answer for mod authors

Keywords: AI modifier value, which modifiers AI cares about, AI blind spots, currency, summary
Related: [1. What the AI values, and what it is blind to](overview.md#1-what-the-ai-values-and-what-it-is-blind-to), [Table summary](#table-summary), [Worked examples (10 modifiers a mod is likely to touch)](#worked-examples-10-modifiers-a-mod-is-likely-to-touch)

- The AI scores a modifier only if the modifier has an AI currency. 206 of the 730 static modifiers do (plus per-item modifiers built from game data: estate power, goods, pop types). The other 524 are ignored: the AI gives them a value of exactly 0 when it scores a building or anything else that carries them. DECODED, and checked by a code-derived set (check_valued.py, below).
- Ignored kinds, broadly (note `global_build_buildings_efficiency` itself is valued): construction speed and build cost per location type (`local_build_buildings_efficiency`, `global_construction_speed`, road and port building), most control and prosperity growth (`local_monthly_prosperity`, `global_monthly_control`), food decay and preservation, garrison, attrition, life expectancy, separatism, upkeep multipliers, and all `can_*` / `blocked_*` flags. Full list: blind_modifiers.txt (path below).
- Having a currency is not the same as having weight: a registered modifier with no lambda on its currency (now 30, for example `land_morale`) gets no value of its own.
- Valued modifiers reach a number in one of two ways:
  - Inherent utility: a define times the amount, sometimes scaled by the country. Example: `research_speed_modifier` is worth NAI.AI_RESEARCH_SPEED_UTILITY (2 in vanilla script) per 1.0 (=100%), so +10% is worth 0.2 utility.
  - Conversion: the amount turns into another currency the AI already values (often 1:1, sometimes scaled by the country). Example: `local_manpower` converts into the manpower currency at (1 + global_manpower_modifier) x (1 + local_manpower_modifier) x max(NCountry.MILITARY_CONTROL_FLOOR, control).
- How much vs gold: gold is valued on a concave curve whose first unit is worth 1/K utility, K = min(12 x monthly tax base, loan capacity). So 1 utility is about K gold for a country near an empty treasury. Gold terms are also multiplied by 1 + a gold weight (up to 4x for a country with no profit margin). Derived from the two decoded curves, not measured.
- The biggest flat weights (vanilla script values): `global_distance_from_capital_speed_propagation` 5, `research_speed_modifier` 2, `land_morale_recovery` 1.25, `global_institution_growth_modifier` 0.8, `global_build_buildings_efficiency` 0.75, `global_max_rgo_size_modifier` 0.6, `global_supply_limit_modifier` 0.6, `discipline` 0.5. The smallest: `military_tactics` 0.01, `local_trades_per_burgher` 0.001, `local_merchant_power` 0.0005.
- To make the AI care about a blind modifier, pair it with a valued one in the same effect, or give the building an `ai_construct_weight` (a separate scripted term). To change a weight, override its define in script.

## Table summary

Keywords: AI modifier weights, table, inherent weight, scaled weight, currency
Related: [1. What the AI values, and what it is blind to](overview.md#1-what-the-ai-values-and-what-it-is-blind-to), [Plain answer for mod authors](#plain-answer-for-mod-authors), [Worked examples (10 modifiers a mod is likely to touch)](#worked-examples-10-modifiers-a-mod-is-likely-to-touch)

- Registrations: 242 calls in the registry; 206 named static modifiers valued; 40 registrations carry a runtime (data-driven) modifier id or a decay entry.
- Valued modifiers with at least one inherent lambda: 66; converter lambdas only: 110; no lambda on their own currency: 30 (base currencies valued through their EC currency, decay entries, and registrations whose lambdas turned out to belong to another currency).
- Lambdas installed: 293 unique functions (179 converters, 114 inherent); 68 of the installs sit on base currencies (EC_, TT_, DB_, IN_, keyed or directly created), not on a modifier's EM_ currency. With a kernel: 115 older SUL kernels plus 138 from this work; still without a kernel: 40.
- Blind static modifiers: 524.
- Machine-readable table: modifier_valuation.json (one row per modifier: currency, every lambda with kernel, curve, defines, verdict, owner and tie method; `base_currency_lambdas` for lambdas on base currencies) and modifier_valuation.tsv (one row per modifier x lambda).

### How each lambda was tied to its currency (round 2)

- Method, all rows: retie2.py follows the descriptor pointer at each add-lambda call (0x147f63480 converter, 0x147f63640 inherent) backwards through registers and stack slots: `add rcx, [0x14fc0be88]` <- `imul idx, 0x168` <- the index, to the call that created the currency. Creators: 0x147f87860 (EM_ modifier currency, rdx = &index), 0x147f884e0 (EC base currency of a monthly modifier), 0x147f89c00 and 0x147f86fa0 (TT_ trigger currencies), 0x147f8fa40 (DB_ currency keyed by a database object), 0x147f962f0 (IN_ institution), 0x147f97050 (keyed base currency), 0x147f955d0, and 0x147f631b0 called directly (eax = index). Round 1 had only counted 0x147f87860 as a writer of the index slots, so the slot writes by the other creators were missed.
  - index slot (round 1 high confidence): 238 re-checked; 205 confirmed, 28 moved, 5 unresolved.
  - index slot, not the last registration: 23 re-checked; 13 confirmed, 10 moved, 0 unresolved.
  - last registration before it (round 1 low confidence): 25 re-checked; 0 confirmed, 22 moved, 3 unresolved.
  - no tie in round 1: 8 re-checked; 0 confirmed, 8 moved, 0 unresolved.
- The 48 rows the review flagged: 32 moved, 13 confirmed, 3 unresolved (the three bureaucracy lambdas 0x14819bbe0, 0x14819c120, 0x148252430, whose index comes from a loop record field; their round-1 tie to `global_max_bureaucracy_slots` stays and is UNVERIFIED).
- Hand check against the disassembly (rk dis span), this round: 0x14822e7d0: 0x147f884e0 is called with r8d = 0x14 (EC 20) and rdx = rbp+0x26a0 at 0x147f6ea3f; that slot is read back at 0x147f6ea6d, times 0x168, +0x140, add-inherent at 0x147f6eaa1. 0x148215ad0: 0x147f884e0 with r8d = 3 (EC 3) at 0x147f6aa59. 0x1482166e0 / 0x148216b60: 0x147f89c00 with r8d = 0x2ea0 at 0x147f6b229 (TT_ currency). 0x148210eb0: eax from 0x147f631b0 at 0x147f68f70 feeds the imul at 0x147f68fb5 and the add-converter at 0x147f68fd1. Six of six agree with retie2.py.
- All 8 unresolved rows keep their round-1 tie, marked `UNVERIFIED` in the table.
- Converter targets were re-resolved the same way (slot -> creator), so a target that round 1 named as the latest EM_ registration now names the TT_, EC or DB_ currency that actually wrote the slot.

### Constant inherent weights (curve kind 0: value = p0 x amount)

p0 is utility per 1.0 of the modifier, from the vanilla script value of the define (sign as the code applies it). Source of every number: the define's script value; the exe holds 0 there (see Defines).

| modifier | define | p0 | lambda | tie |
|---|---|---|---|---|
| `global_distance_from_capital_speed_propagation` | NAI.AI_GLOBAL_PROXIMITY_COST_UTILITY | 5 | 0x148224aa0 | data flow |
| `research_speed_modifier` | NAI.AI_RESEARCH_SPEED_UTILITY | 2 | 0x14824cfa0 | data flow |
| `land_morale_recovery` | NAI.AI_LAND_MORALE_RECOVERY_UTILITY | 1.25 | 0x14824ff10 | data flow |
| `global_institution_growth_modifier` | NAI.AI_GLOBAL_INSTITUTION_GROWTH_UTILITY | 0.8 | 0x148246ed0 | data flow |
| `global_build_buildings_efficiency` | NAI.AI_GLOBAL_BUILDING_COST_UTIL | 0.75 | 0x148214790 | data flow |
| `global_max_rgo_size_modifier` | NAI.AI_GLOBAL_RGO_SIZE_UTIL | 0.6 | 0x1482146a0 | data flow |
| `global_supply_limit_modifier` | NAI.AI_GLOBAL_SUPPLY_LIMIT_UTILITY | 0.6 | 0x1482196f0 | data flow |
| `discipline` | NAI.AI_ARMY_DISCIPLINE_UTILITY | 0.5 | 0x1482500f0 | data flow |
| `global_urban_build_buildings_efficiency` | NAI.AI_GLOBAL_URBAN_BUILDING_COST_UTIL | 0.5 | 0x1482148a0 | data flow |
| `global_max_rgo_size_modifier_in_rural` | NAI.AI_GLOBAL_RURAL_RGO_SIZE_UTIL | 0.3 | 0x1482145b0 | data flow |
| `raw_material_in_province_impact` | NAI.AI_RGO_PRODUCTION_BONUS_MODIFIER_UTIL | 0.25 | 0x148210c30 | data flow |
| `government_reform_slots` | NAI.AI_GOVERNMENT_REFORM_SLOT_UTILITY | 0.1 | 0x14820fbc0 | data flow |
| `army_movement_speed` | NAI.MOVEMENT_SPEED_FACTOR | 0.05 | 0x1482473f0 | data flow |
| `monthly_political_influence_gain_modifier` | NAI.AI_PI_MODIFIER_UTILITY | 0.05 | 0x14822e8c0 | data flow |
| `movement_cost` | NAI.MOVEMENT_SPEED_FACTOR | -0.05 | 0x1482475f0 | data flow |
| `army_initiative` | NAI.AI_ARMY_INITIATIVE_UTILITY | 0.01 | 0x148250000 | data flow |
| `military_tactics` | NAI.AI_MILITARY_TACTICS_UTILITY | 0.01 | 0x14824fe20 | data flow |
| `local_trades_per_burgher` | NAI.AI_LOCAL_TRADES_PER_BURGHER_UTILITY | 0.001 | 0x14824b0d0 | data flow |
| `local_merchant_power` | NAI.AI_MARKET_POWER_UTIL | 0.0005 | 0x14824adc0 | data flow |

Constant inherent weights on base currencies (not a modifier's own currency):

| currency | define | p0 | lambda |
|---|---|---|---|
| EC 20 (base currency of monthly_political_influence) | NAI.AI_PI_INHERENT_UTIL | 0.0001 | 0x14822e7d0 |

### Scaled inherent weights (p0 depends on the country)

| modifier | lambda | what p0 is | tie |
|---|---|---|---|
| `colonial_migration_size_modifier` | 0x14820ed90 | p0 = NAI.AI_COLONIAL_MIGRATION_SPEED_UTILITY (1e5) times field +0x2ac (int, 1e5 scale) to 2^30; guarded product, I64 saturation; inherent, kind 0 | data flow |
| `colonial_range` | 0x14820ea20 | inherent curve kind 0, p0 = colonial range utility (NAI.AI_COLONIAL_RANGE_UTILITY, or NAI.AI_GREAT_POWER_COLONIAL_RANGE_UTILITY when scope byte +0x6275 == 1) in 2^30, gat | data flow |
| `country_cabinet_efficiency` | 0x14822e5f0 | inherent curve kind 6 (callback): p0 = callback vtable 0x14ce0f978 (callable at +0x40: vtable 0x14ce0fa18). No inputs. | data flow |
| `cultures_capacity` | 0x148220fd0 | inherent kind 0, p0 only: inherent value of culture capacity: value V from callee 0x142655160 (scope object) divided by a floor-1000 capacity X from callee 0x14262cf40, t | data flow |
| `diplomatic_reputation` | 0x14822e9b0 | inherent curve kind 0, p0 = 0.01 (0xa3d70a) halved once per count at scope +0x3adc (calls a virtual on scope +0x39f8 each step, result unused). | data flow |
| `exploration_preparation_time_modifier` | 0x14820e7c0 | inherent value, kind 0, p0 = NAI.EXPLORATION_PREPARATION_TIME_UTILITY (1e5) times the int at scope+0x4c4 (1e5 fixed point), divided by six with rounding, with I64 saturat | data flow |
| `global_integration_speed_modifier` | 0x148239870 | inherent curve kind 0, p0 = AI_GLOBAL_INTEGRATION_SPEED_UTILITY x (unintegrated-land term from scope +0x464c and the entry-sum at +0x1e0 of the object at +0x3340), in 2^3 | data flow |
| `global_maritime_presence_decay` | 0x148240b20 | inherent curve kind 0, p0 = NAI.AI_GLOBAL_MARITIME_PRESENCE_DECAY_UTIL x (port ratio: coastal count at +0x17c of the scope +0x3340 object / location count at scope +0x464 | data flow |
| `global_maritime_presence_modifier` | 0x148240db0 | inherent curve kind 0, p0 = NAI.AI_GLOBAL_MARITIME_PRESENCE_MODIFIER_UTIL x (port ratio: coastal count at +0x17c of the scope +0x3340 object / location count at scope +0x | data flow |
| `global_max_bureaucracy_slots` | 0x148250c50 | global_max_bureaucracy_slots inherent curve kind 0: p0 = NAI.AI_BUREAUCRACY_SLOT_UTILITY (1e5 to 2^30, saturating) when the used count from 0x143058150(country object) is | data flow |
| `global_max_bureaucracy_slots` | 0x14819bbe0 | inherent curve kind 0, p0 = callee 140f27990 value on the object at +0x48 of the (a.obj+8) object (1e5 if absent), in 2^30, I64 saturated at +-0x30d3fffffffff. | UNVERIFIED tie |
| `global_max_bureaucracy_slots` | 0x14819c120 | inherent curve kind 0, p0 = callee 140f27990 value on the object at +0x48 of the (a.obj+8) object (1e5 if absent), in 2^30, I64 saturated at +-0x30d3fffffffff. | UNVERIFIED tie |
| `global_merchant_power` | 0x14824aeb0 | inherent curve kind 0, p0 = NAI.AI_MARKET_POWER_UTIL x the sum over the scope's int list (count +0x45fc, base +0x45f0, 4-byte ids) of each entry's (+0x28 + +0x18) qwords, | data flow |
| `global_pop_assimilation_speed` | 0x14823fc60 | inherent curve kind 0, p0 = NAI.AI_GLOBAL_ASSIMILATION_SPEED_UTIL x (1e5 minus the ratio D/U, D = object +0x658 and U = object +0x5e0 of the scope object +0x3348, default | data flow |
| `global_pop_assimilation_speed_modifier` | 0x14823ff40 | inherent curve kind 0, p0 = NAI.AI_GLOBAL_ASSIMILATION_SPEED_MODIFIER_UTIL x (1e5 minus the ratio D/U, D = object +0x658 and U = object +0x5e0 of the scope object +0x3348 | data flow |
| `global_pop_conversion_speed` | 0x14823bf80 | inherent curve kind 0, p0 = AI_GLOBAL_CONVERSION_SPEED_UTILITY x (ratio of +0x668 / +0x5e0 of the scope +0x3348 object, default global 0x14fb7eb80), in 2^30. | data flow |
| `global_production_efficiency` | 0x148211b10 | p0 = NAI.AI_TOWN_RATIO_PRODUCTION_EFFICIENCY_UTIL (1e5) times ratio from 0x147f592b0(*param_3) (1e5 scale); guarded product, I64 saturation; inherent, kind 0 | data flow |
| `global_raw_material_output` | 0x148211cb0 | p0 = (1e5 - ratio from 0x147f592b0(*param_3)) times NAI.AI_RGO_PRODUCTION_EFFICIENCY_UTIL (1e5) to 2^30; guarded product, I64 saturation; inherent, kind 0 | data flow |
| `improve_relation_impact` | 0x14822f4a0 | inherent curve kind 0, p0 = NAI.AI_IMPROVE_RELATIONS_IMPACT_UTILITY x the int at scope +0x3d6c (improve-relations count), in 2^30. Calls a virtual on scope +0x39f8 first  | data flow |
| `local_disease_resistance` | 0x148231560 | inherent curve kind 0, p0 = AI_DISEASE_RESISTANCE_UTILITY x AI_DISEASE_RESISTANCE_AFFECTED_MULTIPLIER(or 1e5) x (entry +0x11d8 value / scope +0x3080 value), in 2^30. | data flow |
| `local_garrison_size` | 0x148245e30 | p0 = NAI.AI_GARRISON_SIZE_UTILITY (1e5 define) to 2^30 if the chosen garrison object has flag +0xaba == 1, else 0; I64 guards as in the converter; inherent, kind 0 | data flow |
| `local_institution_growth_modifier` | 0x148246fc0 | inherent curve kind 0 (local_institution_growth_modifier): p0 = NAI.AI_GLOBAL_INSTITUTION_GROWTH_UTILITY x (value from the getter (vtable +8) of the object picked by the  | data flow |
| `local_max_control` | 0x148224270 | inherent curve kind 0, p0 = (NAI.AI_AVERAGE_CONTROL_UTILITY x 100) / (location count at scope +0x464c, plus 1) in 2^30. | data flow |
| `local_max_rgo_size_modifier` | 0x1482142d0 | inherent kind 0, p0 only: inherent value of goods: product of the scope's good share (goods object via call 0x1400562e0 and keyed lookup 0x143958370 at good +0xcf0, 1e5)  | data flow |
| `local_population_capacity` | 0x148220710 | inherent kind 0, p0 only: local population capacity utility (define AI_LOCAL_POPULATION_CAPACITY_UTILITY at 0x14fb82a70, 1e5 to 2^30), chosen when a ratio of a virtual sc | data flow |
| `local_trade_center_power` | 0x148247da0 | inherent, kind 0: p0 = market-flipping value: if the scope object (merchant object from the list at 0x14fb1f2b0 by index param4+8 when param4 short == 7, else the null ob | data flow |
| `merchant_power_from_maritime` | 0x1482417f0 | inherent curve kind 0, p0 = NAI.AI_GLOBAL_MERCHANT_POWER_FROM_MARITIME_UTIL x (coastal count at +0x17c of the scope +0x3340 object / location count at scope +0x464c, floo | data flow |
| `naval_unit_attrition` | 0x1482502d0 | inherent curve kind 0, p0 = NAI.AI_NAVY_ATTRITION_UTILITY in 2^30 when the country's object at scope +0x3340 (or the default global 0x14fb7ea90) has int +0x17c != 0, else | data flow |
| `navy_movement_speed` | 0x1482474e0 | inherent curve kind 0, p0 = NAI.MOVEMENT_SPEED_FACTOR in 2^30 when the country's object at scope +0x3340 (or the default global 0x14fb7ea90) has int +0x17c != 0, else 0. | data flow |
| `port_cost_distance_from_capital` | 0x148241560 | inherent curve kind 0, p0 = NAI.AI_GLOBAL_PORT_PROXIMITY_COST_UTIL x (coastal count at +0x17c of the scope +0x3340 object / location count at scope +0x464c, floored at 1) | data flow |
| `power_projection` | 0x1482503e0 | p0 = NAI.AI_POWER_PROJECTION_UTIL_FROM_COLONIZATION (1e5) times field +0x2ac (int, 1e5 scale) to 2^30; guarded product, I64 saturation; inherent, kind 0 | data flow |
| `revoke_privilege_cost_modifier (id from 0x140c80fb0)` | 0x148231a20 | inherent curve kind 0 (revoke_privilege_cost_modifier, estate currency): p0 = -(int at +0x3dc of the scope's +0x33e0 block, or of the object at global 0x14fb84ec8 when th | data flow |
| `sea_cost_on_distance_from_capital` | 0x1482412d0 | inherent curve kind 0, p0 = NAI.AI_GLOBAL_SEA_COST_UTIL x (port ratio: coastal count at +0x17c of the scope +0x3340 object / location count at scope +0x464c, floored at 1 | data flow |
| `sea_cost_on_distance_from_capital_when_maritime` | 0x148241040 | inherent curve kind 0, p0 = NAI.AI_GLOBAL_MARITIME_PROXIMITY_COST_UTIL x (port ratio: coastal count at +0x17c of the scope +0x3340 object / location count at scope +0x464 | data flow |
| `tolerance_heathen` | 0x14823c6b0 | inherent curve kind 0, p0 = NAI.AI_HEATHEN_TOLERANCE_UTILITY x the heathen-faith population ratio (1e5 at +0x638 of the scope +0x3348 object, default global 0x14fb7eb80), | data flow |
| `tolerance_heretic` | 0x14823c860 | inherent curve kind 0, p0 = NAI.AI_HERETIC_TOLERANCE_UTILITY x the heretic-faith population ratio (1e5 at +0x630 of the scope +0x3348 object, default global 0x14fb7eb80), | data flow |
| `tolerance_own` | 0x14823c500 | inherent curve kind 0, p0 = NAI.AI_TRUE_TOLERANCE_UTILITY x the true-faith population ratio (1e5 at +0x620 of the scope +0x3348 object, default global 0x14fb7eb80), in 2^ | data flow |
| `trade_sea_efficiency` | 0x148241a80 | inherent curve kind 0, p0 = NAI.AI_GLOBAL_SEA_TRADE_COST_UTIL x (coastal count at +0x17c of the scope +0x3340 object / location count at scope +0x464c, floored at 1), in  | data flow |

## How it works, with addresses

Keywords: AI modifier valuation, dispatch, registry, exe trace
Related: [Plain answer for mod authors](#plain-answer-for-mod-authors), [1. What the AI values, and what it is blind to](overview.md#1-what-the-ai-values-and-what-it-is-blind-to)

- DECODED. Dispatch 0x1481e0800: `cur = int[db+0x90][modid]`; a negative entry (or an id past the table length db+0x9c) bumps the miss counter int[db+0xa8][modid] and returns: no value at all. Otherwise the modifier amount is valued as currency `cur`.
- DECODED. The table is written in one place only, the add-currency helper 0x147f87860 (rcx db, rdx &out_index, r8w modifier id, r9w amount kind). Its only callers are the registry functions 0x147f66d20, 0x147f8a4b0, 0x147f906b0 and the monthly helper 0x147f884e0 (monthly_X and X_decay into a base EC currency). They run once at startup. So the set of valued static modifiers is fixed by the exe; mods cannot add one by script.
- DECODED. Each currency descriptor (table [0x14fc0be88], 0x168 bytes each) has a converter list at +0x128 (appended by 0x147f63480) and an inherent list at +0x140 (appended by 0x147f63640). Inherent lambdas are called from the curve getter 0x147fa3100 at 0x147fa3694 (rcx functor, rdx curve out, r8 &scope); converter lambdas from 0x147f9c801 and end in the builder 0x141b82b60 (out, target, CURVE, predicate, ...).
- DECODED. Curves: 2^30 fixed point, kind byte at +0x80; kind 0 = p0 x amount, 2 = linear from (p0, p2) to (p1, p3) with x clamped, 4 = quadratic ease, 6 = callback, 7 = script (see the SUL ai_build_sim README). Defines are 1e5 fixed point and convert with the saturating from_1e5.
- MEASURED (light). The survey's live capture cap3.jsonl named EM_ currencies for local_merchant_capacity, local_food_capacity, local_pop_promotion_speed, local_max_literacy, local_cultural_influence, local_institution_growth_modifier, stability_investment, discipline, diplomatic_reputation and monthly_legitimacy: all ten are in the valued set; local_nobles_estate_power is a runtime estate modifier, as predicted.

### The fifth creator, 0x147f89c00

- DECODED. It creates a TT_ trigger currency: it hashes the trigger key (FNV) into the db+0x190 map and calls 0x147f631b0 for a new descriptor. It never writes db+0x90 (the modifier-to-currency table), so it cannot make a modifier valued.
- All 13 of its real call sites are inside the registry functions above (startup only). `rk scan refs` lists 3 more references outside them; their bytes do not decode as calls (rip+8 data and padding), so they are not callers.
- So neither "the table is fixed at startup" nor the 206 valued / 524 blind split changes. TT_ currencies matter only as converter targets and as owners of some lambdas (the supply-limit levy and Essential/Expected Manpower ones).

### Machine check of the valued set

- check_valued.py derives the set from the code, not from the table: it finds every call to 0x147f87860 (refs whose bytes decode as a call), reads the modifier id each passes in r8w (direct, from a pointer table walked in a loop, or the loop's out-of-range default), skips the calls inside 0x147f884e0 (decay and monthly entries), names each id from the modifier-type registry, and diffs that set against modifier_valuation.json. Exit 1 on any mismatch.
  - `code-derived valued set: 206; table: 206; call sites whose id is read from a runtime object (data-driven, not a static modifier): 26`
  - `OK`
  - The 26 data-driven sites load r8w from a runtime record (`movzx r8d, word ptr [reg + off]`), e.g. 0x147f6a35f, 0x147f6c027, 0x147f6faa7, 0x147f7055e; they register estate, goods and pop-type modifiers, not static ones.
- Mutation test (check_valued_mutants.py: edits a copy of the table and reruns the check):
  - `unmodified 0 pass`
  - `remove research_speed_modifier 1 caught ["  IN CODE, NOT IN TABLE: research_speed_modifier ['0x147f741ea']"]`
  - `remove monthly_legitimacy 1 caught ["  IN CODE, NOT IN TABLE: monthly_legitimacy ['0x147f6833e']"]`
  - `remove global_build_buildings_efficiency 1 caught ["  IN CODE, NOT IN TABLE: global_build_buildings_efficiency ['0x147f6a831']"]`
  - `add blind Accept (id from 0x140b14990) 1 caught ['  IN TABLE, NOT IN CODE: Accept (id from 0x140b14990)']`
  - `add blind local_build_buildings_efficiency 1 caught ['  IN TABLE, NOT IN CODE: local_build_buildings_efficiency']`
  - `rename discipline 1 caught ["  IN CODE, NOT IN TABLE: discipline ['0x147f72744']", '  IN TABLE, NOT IN CODE: discipline_typo']`
  - `MUTANTS: all caught`

## Defines: where every weight comes from

Keywords: defines, NAI, NCountry, weights
Related: [Plain answer for mod authors](#plain-answer-for-mod-authors), [1. What the AI values, and what it is blind to](overview.md#1-what-the-ai-values-and-what-it-is-blind-to)

- The exe image holds 0 for every one of the 143 NAI / NCountry defines the lambdas read (weight_defines.json column `image`). The game fills them at load from script (common/defines/00_defines.txt), stored as value x 1e5. Every number in these notes is the vanilla script value, not an exe value.
- Mods can override any of them (a defines file in the mod). A changed define changes the weight directly: for kind 0 inherent curves p0 is the define (or the define times a country figure), so the AI value scales linearly with it.
- None of them is in the sliders file (sliders/defines_values.json); the full list with addresses, script values and the lambdas that read each is weight_defines.tsv. The weights used in the worked examples:

| define | script value | stored (x1e5) | lambdas |
|---|---|---|---|
| NAI.AI_RESEARCH_SPEED_UTILITY | 2 | 200000 | 0x14824cfa0 |
| NAI.AI_GLOBAL_BUILDING_COST_UTIL | -0.75 | -75000 | 0x148214790 |
| NAI.AI_GLOBAL_URBAN_BUILDING_COST_UTIL | -0.5 | -50000 | 0x1482148a0 |
| NAI.AI_ARMY_DISCIPLINE_UTILITY | 0.5 | 50000 | 0x1482500f0 |
| NAI.AI_AVERAGE_CONTROL_UTILITY | 0.05 | 5000 | 0x148224270 |
| NAI.AI_TOWN_RATIO_PRODUCTION_EFFICIENCY_UTIL | 2 | 200000 | 0x148211b10 |
| NAI.AI_RGO_PRODUCTION_EFFICIENCY_UTIL | 2 | 200000 | 0x148211cb0 |
| NAI.AI_GLOBAL_SEA_TRADE_COST_UTIL | 0.2 | 20000 | 0x148241a80 |
| NAI.AI_STABILITY_INHERENT_UTILITY | 0.25 | 25000 | 0x148215ad0 |
| NAI.GOVERNMENT_POWER_INHERENT_UTILITY | 0.9 | 90000 | 0x14820f710 |
| NAI.AI_PI_INHERENT_UTIL | 0.0001 | 10 | 0x14822e7d0 |
| NAI.AI_ESSENTIAL_MANPOWER_UTILITY_VALUE | 0.25 | 25000 | 0x1482166e0 |
| NCountry.MILITARY_CONTROL_FLOOR | 0.1 | 10000 | 0x1482178b0, 0x148217e00, 0x148218bc0, 0x148221d70, 0x1482222c0, 0x148223080 |
| NCountry.MAX_MANPOWER_YEARS | 5 | 500000 | 0x1482166e0, 0x148216b60, 0x148217e00, 0x1482183c0, 0x1482191f0, 0x14821ae20, 0x148240690 |

## Worked examples (10 modifiers a mod is likely to touch)

Keywords: examples, AI modifier value, worked numbers
Related: [1. What the AI values, and what it is blind to](overview.md#1-what-the-ai-values-and-what-it-is-blind-to), [Plain answer for mod authors](#plain-answer-for-mod-authors), [Table summary](#table-summary)

Country used (assumed inputs, not game data): 60 locations, 15 of them coastal, town ratio 0.25, monthly tax base 20 gold, loan capacity above 240, a location at control 0.6, global_manpower_modifier +10%. Defines at vanilla script values. Utility of an inherent kind 0 curve = p0 x amount (1.0 = 100%). Gold equivalent: first unit of gold is worth 1/K, K = min(12 x 20, loan capacity) = 240, so 1 utility is about 240 gold for this country near an empty treasury (derived from the decoded gold curves, UNVERIFIED in play). Each example: DECODED if its kernel PASSes on 30+ runs (or is an input-free constant), else UNVERIFIED.

1. **research_speed_modifier +10%**: p0 = NAI.AI_RESEARCH_SPEED_UTILITY = 2; value = 0.10 x 2.0 = 0.20 utility, about 48 gold. DECODED (kernel 14824cfa0: PASS 60/60, ejudge.py).
2. **global_build_buildings_efficiency +10%**: p0 = -(NAI.AI_GLOBAL_BUILDING_COST_UTIL) = -(-0.75) = 0.75; value = 0.10 x 0.75 = 0.075, about 18 gold. (local_build_buildings_efficiency is blind: 0.) DECODED (kernel 148214790: PASS 60/60, ejudge.py).
3. **global_urban_build_buildings_efficiency +10%**: p0 = -(NAI.AI_GLOBAL_URBAN_BUILDING_COST_UTIL) = -(-0.5) = 0.5; value = 0.05, about 12 gold. DECODED (kernel 1482148a0: PASS 60/60, ejudge.py).
4. **global_production_efficiency +10%**: p0 = NAI.AI_TOWN_RATIO_PRODUCTION_EFFICIENCY_UTIL (2) x ratio from 0x147f592b0 (0.25) = 0.5; value = 0.05, about 12 gold. The formula is proved; what the ratio counts is named from the define only. DECODED (kernel 148211b10: PASS 60/60, ejudge.py).
5. **global_raw_material_output +10%**: p0 = (1 - 0.25) x NAI.AI_RGO_PRODUCTION_EFFICIENCY_UTIL (2) = 1.5; value = 0.15, about 36 gold. A rural country values it more, a town-heavy one less (same ratio as above). DECODED (kernel 148211cb0: PASS 60/60, ejudge.py).
6. **trade_sea_efficiency +10%**: p0 = NAI.AI_GLOBAL_SEA_TRADE_COST_UTIL (0.2) x 15 coastal / 60 locations = 0.05; value = 0.005, about 1.2 gold. A landlocked country gives it 0. DECODED (kernel 148241a80: PASS 60/60, ejudge.py).
7. **local_max_control +10% (one location)**: p0 = NAI.AI_AVERAGE_CONTROL_UTILITY (0.05) x 100 / (60 + 1) = 0.0820; value = 0.0082, about 2 gold. Its converter 0x148223ae0 adds a second term (no kernel: UNVERIFIED). DECODED (kernel 148224270: PASS 60/60, ejudge.py).
8. **+1 stability (any modifier that feeds the EC 3 stability currency, e.g. stability_investment)**: kind 2 line from (-100, 0) to (T, 10 x NAI.AI_STABILITY_INHERENT_UTILITY = 10 x 0.25 = 2.5), T = the country's ai_stability_target_modifier. With T = 26 (vanilla static modifiers ai_succession_disaster_targets and two others): slope 2.5 / 126 = 0.0198 per point below 26, so +1 stability at 0 is worth 0.0198 (about 4.8 gold); 0 above 26. With no target modifier, p1 = p3 = 0 and this term is 0. The other EC 3 lambdas (0x148214d80, 0x148214f90, 0x1482149d0) add terms not worked here. DECODED (kernel 148215ad0: PASS 60/60; container planted: PASS 60/60, plant_judge.py, ejudge.py).
9. **monthly_political_influence +1**: converts through the monthly helper into EC 20 (political influence), valued at NAI.AI_PI_INHERENT_UTIL = 0.0001 per point: about 0.024 gold per point of influence. The monthly-to-stock factor of 0x147f884e0 is not worked out: the per-month figure is UNVERIFIED even if the weight is DECODED. DECODED (kernel 14822e7d0: PASS 60/60, ejudge.py).
10. **local_manpower +1.0 (one location)**: converter: 1.0 x (1 + 0.10) x (1 + 0) x max(NCountry.MILITARY_CONTROL_FLOOR 0.1, 0.6) = 0.66 into the keyed manpower currency; 0x148217e00 also sends 0.66 x 12 x NCountry.MAX_MANPOWER_YEARS (5) = 39.6 into a TT_ manpower currency. Those are then valued by 0x1482166e0 (Essential Manpower, kind 4) and 0x148216b60 (Expected Manpower, kind 2), so the final utility depends on the country's manpower state: conversion step only. DECODED (kernel 1482178b0: PASS 60/60; container planted: PASS 60/60, plant_judge.py, ejudge.py). End value: DECODED (kernel 148216b60: PASS 60/60, ejudge.py).
