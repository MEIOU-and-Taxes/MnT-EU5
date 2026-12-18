# EU5 1.4.9: how the AI values modifiers, when it builds, and how it runs its budget

Consolidated answer, 2026-11-23 (second review round). Built from three static decodes made tonight (modifier-valuation.md, build-gates.md, economy-sliders.md) and an independent review of them: every machine check rerun, each port mutated several ways to see whether its check notices, and the contradictions between the notes settled from the code. No game was run.

Tags on every claim:
- DECODED: read from the exe, and a check exists that fails when the port is broken (emulator against the real function, mutation tested tonight).
- MEASURED: confirmed on capture or save data.
- UNVERIFIED: read from the code or derived, but nothing would catch a mistake. Most are careful readings; the tag says only that nothing has tested them yet.

Numbers are vanilla 1.4.9. Every define named here is script-side (game/loading_screen/common/defines/ 00_defines.txt): the exe image holds 0 at each define address and fills it at load, so a mod that overrides the define changes the rule. "Per 1.0" means per 100 % of a percent modifier.

## 1. What the AI values, and what it is blind to

Keywords: AI modifier value, AI blind spots, summary, mod design
Related: [Units](../systems/military.md#units), [Military Strength](../systems/military.md#military-strength), [Plain answer for mod authors](modifier-valuation.md#plain-answer-for-mod-authors), [Table summary](modifier-valuation.md#table-summary), [Worked examples (10 modifiers a mod is likely to touch)](modifier-valuation.md#worked-examples-10-modifiers-a-mod-is-likely-to-touch), [AI peace deals (exe 1.4.9, static, 2026-12-06)](diplomacy-and-peace.md#ai-peace-deals-exe-149-static-2026-12-06), [When Things Fire](../script/events-and-on-actions.md#when-things-fire)

**In short, for a player or modder** (round 2 of the modifier decode, 2026-11-23):

- **206 of the 730 static modifiers are valued; 524 are blind.** Blind means the AI scores the modifier at exactly 0 when it weighs a building, reform or anything else that carries it. The modifier still works in the game once present; the AI just never builds or picks something for it. A building whose only effects are blind modifiers is worth nothing to the AI except its `ai_construct_weight`. DECODED (check_valued.py rebuilds the valued set from the registration calls in the exe and matches the table, 206 = 206; 6 of 6 deliberate table edits are caught).
- **Corrected ties** (each weight function re-tied to its currency by following the data flow; 6 hand-checked in the disassembly). DECODED:
  - The 0.0001 weight (AI_PI_INHERENT_UTIL) values political influence itself, 0.0001 utility per point of influence. It does not belong to `global_monthly_food_modifier`.
  - Stability is valued on a line from -100 stability (0 utility) to the country's `ai_stability_target_modifier` T (10 x AI_STABILITY_INHERENT_UTILITY = 2.5 utility), flat above T. With no target modifier this term is 0.
  - Government power has the same shape: up to 10 x GOVERNMENT_POWER_INHERENT_UTILITY = 9 utility at `ai_government_power_target_modifier` (vanilla 61 in three disaster-target static modifiers). It is not a `monthly_legitimacy` weight.
  - `land_morale` has a currency but no weight function of its own: the one tied to it in round 1 belongs to a database-object currency.
  - The Essential and Expected Manpower curves value a manpower trigger currency, not `stability_cost_efficiency`.
- **Worked examples** (a country with 60 locations, 15 coastal, town share 0.25, monthly tax base 20 gold, loan capacity above 240 gold; vanilla defines):
  - `research_speed_modifier` +10 %: 0.10 x AI_RESEARCH_SPEED_UTILITY 2.0 = 0.20 utility, about 48 gold. DECODED (weight); the gold figure is UNVERIFIED.
  - `global_raw_material_output` +10 %: 0.10 x (1 - 0.25 town share) x AI_RGO_PRODUCTION_EFFICIENCY_UTIL 2.0 = 0.15 utility, about 36 gold. A town-heavy country values it less; `global_production_efficiency` takes the other side, 0.10 x 0.25 x 2.0 = 0.05 utility. DECODED (formula); INFERRED (that the ratio is the town share, from the define name only).
  - +1 stability for a country whose target T is 26 (vanilla `ai_succession_disaster_targets` and two others): 2.5 utility / 126 points = 0.0198 utility per point below 26, about 4.8 gold; 0 above 26. DECODED (curve, judged with the modifier table planted); the gold figure is UNVERIFIED.
  - The gold figures use 1 utility = K gold, K = min(12 x monthly tax base, loan capacity) = 240 gold here, for a country near an empty treasury. That equivalence is derived from two decoded curves and has not been seen in play.
- **Changing a weight:** every weight comes from one of 143 NAI / NCountry defines in game/loading_screen/common/defines/00_defines.txt. The exe holds 0 at each define address and fills it from script at load (stored as value x 100,000), so a mod's defines file overrides it and the weight follows. The list with each define's script value and the weight functions that read it: Deep Research/work/night-2026-11-23/modifiers/weight_defines.tsv.
- **Full table:** Deep Research/work/night-2026-11-23/modifiers/modifier_valuation.tsv (one row per modifier and weight function: currency, curve, defines, judge verdict, tie method); worked steps for 10 modifiers in modifier-valuation.md. When a valued building actually gets built: section 2.

**How a modifier gets a value.** When the AI scores a building (or anything else carrying modifiers), each modifier is looked up in a fixed table: modifier id to an "AI currency". No currency: worth exactly 0. With a currency, its amount becomes utility through one or more small functions: a flat weight (a define x the amount), a weight scaled by the country (location count, coastal share, faith shares), or a conversion into another currency the AI values.

- The table is built once at startup by the exe. A mod cannot add a modifier to it by script. UNVERIFIED (registry code read: one helper, 0x147f87860, is the only writer and its callers run at startup; the other currency creators, including 0x147f89c00 for trigger currencies, never write the table; a live table dump makes it MEASURED).
- 206 of 730 static modifiers are valued; 524 are blind (score 0). Data-driven modifiers (estate power, goods, pop types) get their own entries at 26 registration sites. DECODED (code-derived check above).
- The weights are read from NAI defines every time. Changing a define in a mod changes the weight. DECODED (the kernel judge seeds the defines with random values and the real function follows them; kernel mutants fail).

**Blind modifiers a mod author will meet** (worth 0 when the AI scores a building or reform; they still act in the game once present). UNVERIFIED (same basis as the blind set):
- Building and construction: `local_build_buildings_efficiency`, `local_build_new_buildings_efficiency`, `global_construction_speed`, `local_construction_speed`, `global_rural_build_buildings_efficiency`, `global_port_build_buildings_efficiency`, `global_fort_build_buildings_efficiency`, `free_building_levels`, `building_upkeep_multiplier`, `building_upkeep_efficiency`, `max_constructions_at_same_time`.
- Economy and control: `local_monthly_prosperity`, `global_monthly_control`, `local_monthly_rural_control`, `global_estate_min_tax`, `diplomatic_spending_cost`, `levy_maintenance_modifier`.
- AI behaviour keys: `ai_stability_target_modifier`, `stability_importance_modifier` (no value of their own; `ai_stability_target_modifier` is read directly as the target T of the stability curve).
- All `can_*`, `blocked_*`, `has_*` flags.
- Full list: Deep Research/work/night-2026-11-23/modifiers/blind_modifiers.txt.

**Valued, and worth knowing:** `global_build_buildings_efficiency`, `global_urban_build_buildings_efficiency`, `tax_income_efficiency`, `global_estate_max_tax`, `stability_cost_efficiency`, `stability_investment`, `global_monthly_prosperity`, `local_monthly_control`, `global_production_efficiency`, `monthly_legitimacy`, `research_speed_modifier`. UNVERIFIED (direct registry reference, read).

**The most useful flat weights** (utility per 1.0; +10 % research = 0.2 utility). The function that builds each value passed the emulator judge 60/60 with seeded defines: the value is DECODED. Every row's tie to its modifier was confirmed by the round 2 data-flow re-tie: DECODED.

| Modifier | Define (00_defines.txt value) | Utility per 1.0 |
|---|---|---|
| `global_distance_from_capital_speed_propagation` | AI_GLOBAL_PROXIMITY_COST_UTILITY (5) | 5 |
| `research_speed_modifier` | AI_RESEARCH_SPEED_UTILITY (2) | 2 |
| `land_morale_recovery` | AI_LAND_MORALE_RECOVERY_UTILITY (1.25) | 1.25 |
| `global_institution_growth_modifier` | AI_GLOBAL_INSTITUTION_GROWTH_UTILITY (0.8) | 0.8 |
| `global_build_buildings_efficiency` | AI_GLOBAL_BUILDING_COST_UTIL (-0.75; the code negates it) | 0.75 |
| `global_max_rgo_size_modifier` | AI_GLOBAL_RGO_SIZE_UTIL (0.6) | 0.6 |
| `global_supply_limit_modifier` | AI_GLOBAL_SUPPLY_LIMIT_UTILITY (0.6) | 0.6 |
| `discipline` | AI_ARMY_DISCIPLINE_UTILITY (0.5) | 0.5 |
| `global_urban_build_buildings_efficiency` | AI_GLOBAL_URBAN_BUILDING_COST_UTIL (-0.5; negated) | 0.5 |
| `global_max_rgo_size_modifier_in_rural` | AI_GLOBAL_RURAL_RGO_SIZE_UTIL (0.3) | 0.3 |
| `raw_material_in_province_impact` | AI_RGO_PRODUCTION_BONUS_MODIFIER_UTIL (0.25) | 0.25 |
| `government_reform_slots` | AI_GOVERNMENT_REFORM_SLOT_UTILITY (0.1) | 0.1 |
| `monthly_political_influence_gain_modifier` | AI_PI_MODIFIER_UTILITY (0.05) | 0.05 |
| `army_movement_speed`, `military_tactics`, `army_initiative`, `local_trades_per_burgher`, `local_merchant_power` | see the modifier notes | 0.05 to 0.0005 |

- Scaled weights (value depends on the country): `local_max_control` (AI_AVERAGE_CONTROL_UTILITY 0.05 x 100 / (location count + 1): 0.082 utility per 1.0 at 60 locations), maritime and port modifiers (x coastal share; `trade_sea_efficiency` = 0.2 x 15 / 60 = 0.05 per 1.0 in the example country), `tolerance_own/heretic/heathen` (x that faith's population share), `global_production_efficiency` and `global_raw_material_output` (x town share and its complement). Curves DECODED where the kernel passed with coverage; ties DECODED (round 2).
- Political influence has a tiny inherent weight, 0.0001 utility per point (AI_PI_INHERENT_UTIL). DECODED. How much stock one point of `monthly_political_influence` adds before that weight applies is not worked out.
- `stability_cost_efficiency` is valued through a conversion only. AI_STABILITY_INHERENT_UTILITY (0.25) belongs to the stability curve above; the two manpower curves to a manpower trigger currency. DECODED (round 2 re-tie).

**How much is a utility point in gold?** Gold is valued on a curve whose first unit is worth 1/K utility, with K = min(AI_MAX_GOLD_UTILITY_TAX_BASE_MONTHS (12) x monthly tax base, loan capacity) (curve checked within 1 % on captures, SUL README). A country with no profit margin weighs gold terms up to 1 + AI_GOLD_COST_UTIL_FROM_LOW_ PROFIT_MARGIN (3) = 4 times (margin target AI_PROFIT_MARGIN_TARGET 0.25). Rule of thumb: +10 % research speed (0.2 utility) is worth about 2.4 months of tax base to a cash-poor country. UNVERIFIED (derived).

**What a mod can change (valuation):**
- The NAI `*_UTIL` / `*_UTILITY` define of a valued modifier: scales that modifier's weight for every AI (values in the table above).
- AI_MAX_GOLD_UTILITY_TAX_BASE_MONTHS (12), AI_PROFIT_MARGIN_TARGET (0.25), AI_GOLD_COST_UTIL_FROM_LOW_PROFIT_ MARGIN (3): how dear gold is, so how much any modifier is worth against a price.
- `ai_construct_weight` on a building: an extra scripted term added to the engine terms (SUL README).
- A blind modifier stays blind: pair it with a valued one in the same building or effect.

**Not yet proven (modifier valuation):**
- 8 weight functions whose currency the data flow could not resolve, among them the three bureaucracy-slot loop functions (0x14819bbe0, 0x14819c120, 0x148252430); they keep their round 1 tie.
- 18 weight-function ports that read game state but reached only one distinct output in the emulator (WEAK): bit exact, but too little evidence. List in modifier-valuation.md.
- 11 weight functions that cannot run offline (they fault in engine code on synthetic memory); ports exist but are unjudged.
- 40 weight functions with no port yet, including the heavy stability function 0x148214f90 (AI_EMBRACE_INSTITUTION_STABILITY_UTILITY, 2,050 bytes, engine singletons), so the stability example above is one of four stability terms.
- One port, 0x148239870 (`global_integration_speed_modifier`), fails only because the emulator mis-runs a vector loop on 17+ entries; the port matches the true sum.
- The monthly-to-stock factor: how much currency one point of a `monthly_*` modifier adds (helper 0x147f884e0).
- What the ratio from 0x147f592b0 counts (named "town ratio" from its define only).
- The gold equivalence of a utility point, in play.

## 2. When a modifier building gets built

Keywords: AI construction, modifier buildings, governor, build queue, summary
Related: [Plain answer for mod authors](build-gates.md#plain-answer-for-mod-authors), [AI building choice](building-choice.md#ai-building-choice), [More AI Building Facts](building-choice.md#more-ai-building-facts)

A "modifier building" here is a type with no production method that makes goods. The AI scores buildings when it rebuilds its queue, and starts them later in a "walk" over that queue.

**Cadence.** The walk runs every 1 to 3 months per country (empire and kingdom monthly, duchy every 2, county every 3; AI_CONSTRUCTION_DAILY_RANK_BASE_DIVISION 4), on a fixed day set by the country id. MEASURED (658/658 walks, SUL README).

**What must be true at the walk, in order** (UNVERIFIED unless tagged: the walk is read from code, and no check of the walk logic fails on a mutant):
1. Treasury at least the reserve: 3 x tax base, or 6 x while the country is at war (its war list is not empty). Below the reserve, or in debt, nothing starts at all. The factor 3 matches the scorer's printed "Gold Buffer Target" on the 45 capture rows that pair with a logged tax base (MEASURED, light); the doubling at war has no data yet. The budget (saving) mode is not read here.
2. Room in the caps: 1 + 2.5 % of owned locations, plus 1 per 600 gold above the reserve (600 = 10 x the price reference 60), at most 30 starts per walk; at most 2 % of locations (minimum 3) of one type at once; at most 3 new buildings in one location.
3. Entries are taken from the highest stored score down. Each start must leave the treasury above the reserve. The first entry the AI cannot pay ends the walk.
4. Maintenance budget (modifier buildings only; producing buildings skip it):
   - allowed = 25 % of income x, plus a quarter of (x - stability investment cost at 100 % - court cost at 100 %
     - 50) when that is positive; x = max(monthly trade balance, 0) + a second income field. DECODED (emulator against the real function, 208/208; quarter and 50 mutants fail).
   - Available = allowed - last month's building upkeep; Leeway = 1.2 x allowed - last month's building upkeep. MEASURED (the scorer's printed pair fits on 205,257 of 224,641 capture rows; a 1.25 leeway mutant drops it to 9,172). The other 9 % of rows need a negative last-month upkeep, cause unknown.
   - Both shrink by the upkeep of modifier buildings already under construction.
   - The building passes if its upkeep (method inputs at local market prices, x an upkeep scale) fits in the Leeway, or if Available is exactly 0, or if the AI already owns a working building of that type there (a level-up). With Available below 0 only a few types pass (a type flag, likely `local_governor`, `lieutenancy`, `seljuk_mint`).
5. A "can build" check; the live score must still be above 0; stability and government power costs must not push those below AI_STABILITY_LOWER_LIMIT (-50) and AI_GOVERNMENT_POWER_LOWER_LIMIT (50).
6. After a start, a copy for the next level goes back into the queue at 0.9^n of the score.

**Building closures.** In the same pass that rebuilds the queue, the AI compares last month's building upkeep with the allowed budget. Above 120 % it closes open modifier buildings it owns until the excess is covered; in high saving mode (with one more country counter at 6 or more) it closes above 100 %. Below 100 % (counter at 0) it reopens closed ones. Producing buildings are never closed by this pass. UNVERIFIED (read).

**What a mod can change (build gates)**, all in NAI, vanilla values from 00_defines.txt:
- AI_BUFFER_TAX_BASE_FACTOR 3: the reserve (also the stability investment cash buffer and the diplomatic cash check, section 3).
- AI_ALLOWED_BUILDING_MAINTENANCE 0.25 and AI_BUILDING_MAINTENANCE_LEEWAY 1.2: the upkeep budget, for starts and closures alike. This is usually the gate that blocks a modifier building.
- AI_CONSTRUCTION_QUEUE_PARALLEL_BUILD_RATIO 0.025, _BUILD_MAX 30, _CHECK_RATIO 0.05, _CHECK_MAX 60, AI_CONSTRUCTION_QUEUE_SIZE_BUILDING_PRICE_REFERENCE 60: starts and checks per walk.
- AI_ALLOWED_PARALLEL_SAME_TYPE_CONSTRUCTION_RATIO 0.02, _MINIMUM 3; AI_MAX_NEW_BUILDINGS_PER_LOCATION 3.
- AI_CONSTRUCTION_QUEUE_REPEAT_MULT 0.9 (next-level copies), AI_CONSTRUCTION_DAILY_RANK_BASE_DIVISION 4 (cadence).
- AI_STABILITY_LOWER_LIMIT -50, AI_GOVERNMENT_POWER_LOWER_LIMIT 50, AI_ALLOWED_FORT_BUDGET 0.1 (forts).
- AI_BUILDING_PROFIT_THRESHOLD 0.25 and the margin threshold 1.2 apply to producing buildings only.
- On the building itself: its score (valued modifiers, `ai_construct_weight`), its upkeep (method inputs), its price. Giving it a goods-producing method skips the upkeep gate but puts it under the profit gates.

## 3. Economic sliders: when and why the AI moves them

Keywords: AI sliders, budget, saving mode, war, maintenance, summary
Related: [Plain answer](economy-sliders.md#plain-answer), [Round 3 plain answer (2026-11-23): what the gold and the stability are worth](economy-sliders.md#round-3-plain-answer-2026-11-23-what-the-gold-and-the-stability-are-worth), [Normal mode (round 2)](economy-sliders.md#normal-mode-round-2)

The AI revisits its sliders once a month, each country on its own day (set by its country id). It first picks a budget mode, then sets each slider. In the 1668 test save 1789 of 2053 countries with income are in normal mode. Whatever the AI posts, the game stores army, navy and fort at 50 % or more and upkeep at 100 % (the maintenance command clamps it). DECODED (command clamp emulated 20000/20000; dropping the floor or the upkeep force fails).

### Normal mode (most countries)

How the "scored" sliders work: the AI compares three levels (current, one step down, one step up), adds what each is worth (the gold cost valued as a loss of gold plus the benefit valued in its own currency) and keeps the best. A tie keeps the current level. So it moves at most one step a month, and only when the step is strictly better. DECODED: candidate list and selection emulated 20000/20000; the stability chooser 0x147ff8ef0 and the diplomatic chooser 0x147ff8940 run end to end in the emulator (1500/1500 each, port-line mutants 57/76 and 37/66). Both costs are positive gold amounts and the scorer counts them as `0 - cost` (DECODED).

**What gold is worth to the AI** (DECODED, valuation 0x147f98da0 and the gold curves judged in the emulator). In words: gold is worth much more to a poor or indebted country than to a rich one, it is worth nothing extra once the country is more than 0.95 x K in the red, and it is worth up to 4 times more when the 12-month profit margin is thin. In numbers: K = min(12 x tax base, loan capacity); the gold position g is treasury minus total debt (plus two small terms whose meaning is UNVERIFIED); one more gold is worth z^-5 / K with z = (g + K) / K, so 1/K at g = 0, 1/32 of that at g = K, 4.2 times it at g = -0.25 K, and 0 below g = -0.95 K. That is multiplied by 1 + w, w = 3 x (1 - margin / 0.25) with margin = 12-month median balance / income clipped to 0 .. 0.25, and by 1 + gold_importance_modifier. The stability chooser first hides 3 x tax base (6 x at war) of gold from g.

**The stability step rule** (DECODED as ported; the save does NOT fit it, see below). One 20 % step costs 0.02 x E gold a month, E = the country's economic base, divided by 1 + stability_cost_efficiency; it gains +0.1 stability a month (capped so stability does not pass its maximum; nothing without the `has_stability_investment` advance). The one ported stability value curve rises in a straight line from 0 at stability -100 to 2.5 at T = `ai_stability_target_modifier`, and is flat above T. With T = 0 the AI steps up when E < 1.5 x tax base x z^5 / (1 + w) and stability is below T, and the choice is all or nothing: the slider walks 20 % a month to 0 or to 100 %. Example, tax base 10, stability -20: treasury 30 and E 10 goes to 100 %, E 20 goes to 0; treasury 150 invests up to E 480; treasury 0 with no margin goes to 0; stability +20 goes to 0.

**The save does not look like that, so the "why" for stability is NOT yet explained.** MEASURED, 1668 save: 286 of 466 normal countries at stability 60 to 99 sit at 100 % investment, where the ported rule says 0; and 1478 of 1755 normal countries kept the same level from 1658 to 1668, middle levels included (40 %: 68, 60 %: 67), where the rule says walk to an end. Something else gives stability value above 0 or stops the walk (three stability value curves are not ported yet; being checked). Until that is settled, every "why up / why down" for stability investment and diplomatic spending is UNVERIFIED.

| Slider | Goes up when | Goes down when | Step, how often | Tag |
|---|---|---|---|---|
| Court (AI countries) | last month's gold balance was positive; or the balance was not positive and government power is falling | the balance was not positive and power is steady or rising | 5 %, every month, 0 to 100 % | step rule DECODED (emulator; balance, power-trend, cap and branch mutants fail); "falling power" reading of column 9 UNVERIFIED |
| Court, first check | set to 50 % and the rule skipped when the country's monthly gain modifier for its government resource is 0 or less: monthly_legitimacy, monthly_republican_tradition, monthly_devotion, monthly_horde_unity or monthly_tribal_cohesion, by government type | | | DECODED (read, not emulated) |
| Stability investment | the +20 % level is worth more (stability gained vs gold spent; rule above) | the -20 % level is worth more | 20 %, every month | chooser DECODED and emulated; stability value UNVERIFIED (save does not fit) |
| Stability, reserve | while scoring, 3 x tax base (6 x at war) is set aside from the gold the AI sees | | | DECODED (emulated) |
| Diplomatic | only if "healthy and cash rich" (below); then the +20 % level is worth more (gold, same rule as above but no reserve, vs `diplomatic_maintenance_mod`: diplomats, reputation, subject loyalty, annexation speed). One step costs 0.02 x E x (1 + diplomatic_spending_cost) gold a month | not healthy and cash rich: set to 0; else the -20 % level is worth more | 20 %, every month | chooser and gate DECODED and emulated; value of the modifier UNVERIFIED (not ported) |
| Army, Navy | at war or preparing for war: 100 % | peace: posts 0, stored as 50 % | jumps | clamp DECODED; war rule UNVERIFIED; MEASURED (all 108 at-war countries at 100 %) |
| Fort | at war, preparing for war, or 3+ hostile subunits near the border: 100 % | otherwise posts 0, stored as 50 % | jumps | clamp DECODED; rule UNVERIFIED |
| Cultural | never | fixed 0 | | UNVERIFIED (read); MEASURED pattern |
| Colonial, Exploration, Food | fixed 100 % | | | UNVERIFIED (read); MEASURED pattern |
| Upkeep | fixed 100 % (the command forces 100 % anyway) | | | DECODED (clamp) |
| Index 10, bureaucracies | per bureaucracy, the +10 % level is worth more | the -10 % level is worth more | 10 %, every month | UNVERIFIED |
| Index 10, IO payments | not set in normal mode | | | UNVERIFIED |

"Healthy and cash rich" (0x147ee7070): stability >= 0, government power above 0.55 (true for 2588 of 2612 countries in the save), two country counters at 0, and treasury at least 1.5 x tax base (3 x at war). DECODED (emulated 3000/3000).

Save evidence for normal mode (MEASURED): court sits on the 5 % grid in 1746 of 1789 countries, 1441 of them at 100 %; stability investment on the 20 % grid in 1776/1789 (665 at 0, 793 at 100 %); diplomatic on the 20 % grid in 1787/1789 (1101 at 0, 533 at 100 %).

### Budget modes

- Low saving (1): entered from normal when the median monthly balance of the last 12 months (BALANCE_STATISTICS_IN_MONTHS 12) is negative. DECODED as ported (sliders.next_mode) and MEASURED on saves: the port predicts 1977 of 2053 countries against 1789 for "everyone normal"; mutating the median rule or the 12-month window drops it to 1847 and 1819.
- High saving (2): entered when debt is over AI_HIGH_DEBT_RATIO_TO_TAX_BASE (10) x tax base, or the country went bankrupt in the last BANKRUPTCY_DURATION_IN_MONTHS (60). UNVERIFIED: on the save check a 20 x or 5 x threshold and a 12-month or missing bankruptcy rule all score 1974 to 1980, so the saves cannot tell.
- High drops to low only when debt is under 1 gold and the bankruptcy window is over; low returns to normal only with no debt and a median balance above 0. So a country stays in saving until its debt is fully repaid. UNVERIFIED (read; consistent with the save, where 28 of 36 high-pattern countries do not meet the entry rule today and are explained only by staying in high saving until debt is gone).
- The decision is made monthly but written as "pending"; the stored mode (*(country+0x4e20)+0xd18) is updated when an AI strategy result is applied (strategy recalculation, yearly run, or a country command). UNVERIFIED.

### Saving modes, per slider

- Court: rebuilt from 0 in 5 % steps until government power growth passes a target: +0.3 under 40 power, +0.15 from 40 to 85 (cost ignored in both), +0.05 at 85 or more while the budget allows. DECODED (emulator 20000/20000; step, cutoff, target and boundary mutants fail).
- Stability investment: rebuilt from 0 in 5 % steps; with stability above 0 it stops once stability growth is positive or the budget runs out; at 0 or below it climbs until growth passes +0.1, cost ignored. DECODED (same).
- Diplomatic: 0 in both saving modes.
- Cultural 25 %, Colonial and Exploration 50 % in low saving if a 60-month debt repayment (AI_SAVING_MODE_MONTHS_TO_REPAY_DEBT 60) still fits, else 0; all 0 in high saving.
- Food: 100 % in low saving; in high saving what 80 % of the remaining budget pays for, at least 10 %.
- Index 10: bureaucracies scored in low saving, -10 % a month toward 0 in high saving; IO payments posted only in saving modes, at `ai_maintenance_value` (default AI_DEFAULT_IO_MAINETANCE_VALUE 0.5) when the payment ignores saving, else 0 (the IO poster 0x147ffa7b0 is DECODED, emulated 1000/1000).
- Tags for the cultural, colonial, food and bureaucracy bullets: UNVERIFIED (read); the patterns are MEASURED in saves (low saving with repayment 47, high 36, low or high with all four at 0: 181).
- **Saving mode in practice.** The stability cost is positive (DECODED: the cost function floors at 0) and the court cost is positive (read, and MEASURED lightly on 3 high-saving countries), but the steppers add the cost to the budget. So in low and high saving, stability investment (stability above 0) and court (power 85+) climb in 5 % steps until their growth target is met; the budget only stops them at the first step, when the balance left is below what the slider costs now (then the slider keeps its level). Each step also raises, not lowers, the budget the later sliders see. This is what the code does with these inputs; whether it is intended is not ours to say. Stepper DECODED; the court cost sign UNVERIFIED until the probe logs the budget.

### At war

War is not a saving mode. War (a non-empty war list) puts army, navy and fort at 100 %, doubles the stability investment reserve and the construction reserve (3 x to 6 x tax base) and the diplomatic cash bar (1.5 x to 3 x). It does not change the budget mode.

### What a mod can change (sliders), all NAI or NEconomy, vanilla values from defines_values.json

- Mode: AI_HIGH_DEBT_RATIO_TO_TAX_BASE 10, BANKRUPTCY_DURATION_IN_MONTHS 60, BALANCE_STATISTICS_IN_MONTHS 12.
- Reserve and diplomatic cash bar: AI_BUFFER_TAX_BASE_FACTOR 3.
- Saving court: AI_SAVING_MODE_GOVERNMENT_POWER_THRESHOLD 85, _GOVERNMENT_CRITICAL_POWER_THRESHOLD 40, _HIGH_GOVERNMENT_POWER_GROWTH 0.05, _LOW_GOVERNMENT_POWER_GROWTH 0.15, _VERY_LOW_GOVERNMENT_POWER_GROWTH 0.3.
- Saving stability: AI_SAVING_MODE_STABILITY_THRESHOLD 0, _HIGH_STABILITY_GROWTH 0, _LOW_STABILITY_GROWTH 0.1.
- Low saving fixed levels: AI_SAVING_MODE_MONTHS_TO_REPAY_DEBT 60, _COLONIAL_MAINTENANCE 0.5, _EXPLORATION_MAINTENANCE 0.5, _CULTURAL_MAINTENANCE 0.25.
- Fort: AI_HOSTILE_BORDER_MIN_SUBUNITS 3. IO payments: AI_DEFAULT_IO_MAINETANCE_VALUE 0.5 and, per payment, `ai_maintenance_value` / `ai_maintenance_ignore_saving`.
- Normal-mode stability and diplomatic choices follow the AI's valuation of stability and of `diplomatic_maintenance_mod` (a static modifier a mod can edit: what it gives is what the AI weighs).
- Cost of a step: NEconomy STABILIY_EXPENSE_FACTOR 0.1 and DIPLOMATIC_SPENDING_FRACTION 0.1 (x the economic base), modifiers `stability_cost_efficiency` and `diplomatic_spending_cost`; gain: STABILITY_INVEST_FACTOR 0.5.
- Gold value: AI_MAX_GOLD_UTILITY_TAX_BASE_MONTHS 12 (K), AI_PROFIT_MARGIN_TARGET 0.25, AI_GOLD_COST_UTIL_FROM_LOW_PROFIT_MARGIN 3, modifier `gold_importance_modifier`.
- Stability value: AI_STABILITY_INHERENT_UTILITY 0.25 (x 10 at T), modifiers `ai_stability_target_modifier` (T) and `stability_importance_modifier`. What else values stability is UNVERIFIED (see the save mismatch).
- Court 50 % check: the government's monthly_legitimacy (and the other four) modifier.
- Not scriptable: the 5 % court step, the 20 % / 10 % scored steps, the 50 % military floor, and AI loan repayment reserve policy (when monthly balance >= 0, `0x147efc880` / `0x147f219d0` greedily queues `CRepayLoanCommand` whenever `payoff_cost <= available_gold` with zero reserve subtracted; only `NAI::AI_LOAN_CHECK_DAYS` spaces out checks; see [AI Loan Repayment](economy-sliders.md#ai-loan-repayment-exe-trace-149-2026-12-11)).
