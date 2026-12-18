# EU5 1.4.9: when the AI starts a building it has scored

Static decode of the construction walk (eu5.exe 1.4.9, base 0x140000000), 2026-11-23. Companion notes: the scorer and the money curves are in `Specialized Urban Locations Development/tools/ai_build_sim/README.md`; modifier valuation and the economy sliders have their own notes (modifier-valuation.md, economy-sliders.md). Python ports: `tools/ai_build_sim/gates.py`; check script: `tools/ai_build_sim/verify_gates.py`; live probe: `Deep Research/targets/eu5-1.4.9/probes/p_gates.js` (not run yet).

Tags: DECODED = read from the exe; MEASURED = checked on captures, saves or the emulator; UNVERIFIED = a reading that still needs a live check.

## Plain answer for mod authors

Keywords: AI construction, build queue, queue walk, when AI starts building, construction start, gold reserve, summary
Related: [2. When a modifier building gets built](overview.md#2-when-a-modifier-building-gets-built), [AI building choice](building-choice.md#ai-building-choice), [More AI Building Facts](building-choice.md#more-ai-building-facts)

- The AI scores buildings when it rebuilds its queue. It starts them later, in a "walk" that runs once every 1 to 3 months per country (bigger ranks walk more often), on a fixed day.
- On a walk it goes down its queue from the highest score. Each start must leave the treasury above a reserve of 3 x tax base (6 x while the country is at war: corrected 2026-11-23, it was "in saving mode"). It stops at the first entry it cannot pay. If the treasury is under the reserve at the start of the walk, nothing starts at all. In debt nothing starts.
- The budget (saving) mode does not touch any start gate. It feeds the building close / reopen pass instead (rule 2b, added 2026-11-23).
- A few starts per walk: 1 + 2.5% of owned locations (max 30), plus 1 per 600 gold above the reserve.
- A modifier building (no method that makes goods) is never tested against the profit thresholds. Its "Too low profit" gate does not exist. It is scored only on what its modifiers are worth.
- Instead it has to fit a maintenance budget at start time. The AI allows itself 25% of its income (max(trade balance, 0) + one more income value) for building upkeep, plus a bonus when income is high, and may go 20% over that. The building's upkeep (the price of its method inputs at the local market) must fit in what is left after last month's building upkeep and the upkeep of other modifier buildings it is already building. If it does not fit, the AI skips it unless it already owns that building there (a level-up).
- Buildings that produce goods skip the maintenance budget entirely.
- What a modder can move: the score (modifiers, the AI weight), the price (cheaper buildings pass the reserve test earlier), the input cost of the methods (low upkeep passes the budget), and the defines below.

## The path from "scored" to "construction started"

Keywords: build queue walk, cadence, war, saving mode, debt, loans, defines, exe trace, construction gate
Related: [Plain answer for mod authors](#plain-answer-for-mod-authors), [2. When a modifier building gets built](overview.md#2-when-a-modifier-building-gets-built)

Functions: daily AI economy tick 0x147ef36a0 calls dispatcher 0x147eb4230 every day; it calls the walk 0x147eb4590. Line numbers are `f_147eb4590.ann.c` in `Deep Research/work/night-2026-11-23/gates/dec/`. Values are 1e5 fixed point.

### Cadence (0x147eb4230)

1. The walk runs when (year x 12 + month - 1) mod k = id mod k, k = max(AI_CONSTRUCTION_DAILY_RANK_BASE_DIVISION (4)
   - 1 - rank level, 1), on day id mod (days in month) + 1. DECODED; MEASURED 658 of 658 walks (README). So county every 3 months, duchy every 2, kingdom and empire every month (vanilla 4).
2. The queue itself is rebuilt by 0x147ea4a50 (queue rebuild, also the input shortage table), not by the walk. The walk has one caller, 0x147eb4230. DECODED. 2b. (Added 2026-11-23, review.) 0x147ea4a50 is a building manager, not only a queue builder: it calls the queue builders 0x147ec20c0 / 0x147ec38f0 (both call the scorer), and in the same pass closes or reopens buildings (f_147ea4a50.ann.c L6540-7010). r = last_months_building_maintenance (country+0x52b0) / allowed (0x147ee7390), only when allowed > 0. If r > AI_BUILDING_MAINTENANCE_LEEWAY (1.2), or the budget mode (pending ai+0x2f8, else *(country+0x4e20)+0xd18) is 2 (high saving) with country+0x45b4 >= 6 and r > 1.00001: it posts CCloseBuildingCommand (0x147ee6230) on open (+0x69 = 1), non-producing (+0xd94 = 0), owned buildings whose type has +0xdd2 = 0, adding each one's upkeep until the excess is covered. If r < 1 and country+0x45b4 = 0: it posts COpenBuildingCommand (0x147ee66d0) on closed non-producing buildings. Read from code, no check: UNVERIFIED. This is the only place found where the stored saving mode touches buildings.

### Walk prologue

3. Return at once if country+0x627c is set or the queue is empty (queue size at *(country+0x4e20)+0xd04). DECODED.
4. Food emergency: markets of the country with food stock ratio below AI_MARKET_CRITICAL_FOOD_THRESHOLD (0.1), or below AI_MARKET_LOW_FOOD_THRESHOLD (0.5) in one case, go on a list (L121-237). DECODED.
5. Reserve = AI_BUFFER_TAX_BASE_FACTOR (3) x tax base (country+0x3080), x2 when country+0x3f64 is not 0. Stored at AI context +0xc90; the scorer prints the same value as "Gold Buffer Target". DECODED (read; the x2 has no check: a x3 mutant passes verify_gates.py). Corrected 2026-11-23 (review): +0x3f64 is not saving mode. It is the count of the int list at +0x3f58 (pointer +0x3f58, count +0xc; the walk calls the virtual on country+0x39f8 to refresh it right before the read at 0x147eb4a51; 0x1472701c0 copies the same list). The slider pass reads the same field as "at war" (army, navy, fort to 100 %), and in save tli_V30_budget_1668 all 108 active war participants have army maintenance 1.0. The stored budget mode (*(country+0x4e20)+0xd18, pending ai+0x2f8) is read by none of the walk, the cadence 0x147eb4230, affordability 0x148054ae0 or 0x147ee7390. The old remark that "0 of 211 walks in saving mode High started anything" is therefore not evidence of a doubled reserve; a likely cause is a low treasury in high saving (debt over 10 x tax base or a recent bankruptcy), UNVERIFIED.
6. surplus = treasury (AI context +0x358) - reserve. surplus < 0 and no food emergency: return, no starts (L264). DECODED. Debt therefore means no starts.
7. Caps (L515-631), locations = country+0x464c, k = trunc(surplus / (10 x AI_CONSTRUCTION_QUEUE_SIZE_BUILDING_PRICE_REFERENCE)) = trunc(surplus / 600):
   - build cap = min(floor(locations x AI_CONSTRUCTION_QUEUE_PARALLEL_BUILD_RATIO (0.025)) + 1 + k, PARALLEL_BUILD_MAX (30)).
   - check cap = min(floor(locations x AI_CONSTRUCTION_QUEUE_PARALLEL_CHECK_RATIO (0.05)) + 1, PARALLEL_CHECK_MAX (60)).
   - same-type cap = max(floor(locations x AI_ALLOWED_PARALLEL_SAME_TYPE_CONSTRUCTION_RATIO (0.02)) + 1 + k, AI_ALLOWED_PARALLEL_SAME_TYPE_CONSTRUCTION_MINIMUM (3)). DECODED. gates.start_caps.
8. Maintenance budgets (L632-711), with allowed from 0x147ee7390 (rule 9) and u = country+0x52b0 = last_months_building_maintenance:
   - Available = allowed - u; Leeway = mul(allowed, AI_BUILDING_MAINTENANCE_LEEWAY (1.2)) - u.
   - For each construction in progress whose type has no goods-producing method (+0xd94 = 0): both minus its upkeep (rule 13). Also clears the proximity flag if one of them is a local_proximity_source. DECODED.
9. Allowed building maintenance 0x147ee7390: x = max(monthly_trade_balance (country+0x5200), 0) + country+0x3070. x <= 0 gives 0. Else allowed = AI_ALLOWED_BUILDING_MAINTENANCE (0.25) x x, plus (x - a - b - 50) / 4 when that is positive, where a = FUN_14286fb50 on country+0x4400 (0 when empty) and b = FUN_142f87380(country+0x4400, 0, 1.0). The quarter is hard coded. DECODED; MEASURED in the emulator (208 of 208 inputs equal, b stubbed). The field names come from the country save writer 0x1426c5770 and its token table (0x3b4e last_months_building_maintenance at +0x52b0, 0x36f8 monthly_trade_balance at +0x5200, 0x3b50 last_months_fort_maintenance at +0x52a8): DECODED. country+0x3070 is not saved (a monthly income aggregate next to the tax base): UNVERIFIED. a and b: UNVERIFIED (expense terms of the country economy object). The define text says this define is "only used to close or reopen buildings during crisis"; in 1.4.9 the walk reads it too. Wording corrected 2026-11-23 (review; formula unchanged): a = FUN_14286fb50(&o, owner, base, 1.0, 0), the stability investment cost at 100 % (0 when the owner pointer at country+0x4400 is null or its validity virtual returns false; base = owner+0x5220 or FUN_14265b690); b = FUN_142f87380(eco, &o, 0, 1.0, 0), the court cost at 100 % (slider index 0). The sliders notes give the same formula. The sign of these costs (positive expense or negative balance term) is open (sliders notes); if negative, the bonus quarter grows with them. The emulator check feeds only a = 0 and b >= 0, so it does not test that case. Mutation review: a quarter-to-half mutant and a 50-to-40 mutant fail the emulator check (48/208, 47/208) but pass verify_gates.py unchanged (205,257 rows): the capture check does not test this formula, only the 1.2 leeway relation.
10. Predicted income term for the queue (L725-764): a monthly value x AI_CONSTRUCTIONS_PREDICTED_INCOME_MONTHS (24), minus the reserve, goes to FUN_147ebe160. It does not gate starts directly. DECODED (role UNVERIFIED).
11. Fort flag = 0x147ec03e0: forts started this pass <= floor(tax base / 1000), last_months_fort_maintenance <= AI_ALLOWED_FORT_BUDGET (0.1) x FUN_147f618b0 (income, UNVERIFIED), and more than 6 months since the date at country+0x41a8 (UNVERIFIED meaning). DECODED.

### Main loop (L819): entries from the highest stored utility down

Sort key: the utility stored in the queue entry (+8, 2^30 fixed), sorted ascending and walked from the end. DECODED. The loop ends when the build cap or the check cap is below 1, or the queue is done.

12. Treasury (FUN_147fa3ef0) < reserve: stop the walk; in a food emergency only entries in a listed market go on (L866-880). DECODED.
13. Roads and city upgrades have their own paths (L885-1300; road scorer FUN_147edc0b0, found city CFoundCityCommand). Not covered further here.
14. Buildings (L1830-2320), in this order. "Skip" = next entry, "stop" = end of walk. a. Fort types (modifier fort_level > 0 or minimum_fort_level > 0) need the fort flag, else skip. One fort per pass. DECODED. b. A local_proximity_source type is skipped if another one is in construction or started this pass. DECODED. c. Maintenance gate, only for types with +0xd94 = 0 (no goods-producing method). Producing types skip it with upkeep 0. upkeep = FUN_144a12440(type, location market) x country+0x2ed0 (0 unless type +0xd95; per method list the dearest method's input cost at market prices). country+0x2ed0 is written by CCountry::CalcExpenses (a building upkeep scale, 1.0 by default; slider logic UNVERIFIED, see the sliders notes).
       - Available < 0: pass only if type +0xdb2 is set (likely the key ai_ignore_maintenance, UNVERIFIED: vanilla local_governor, lieutenancy, seljuk_mint) or the ownership test passes; upkeep counted 0.
       - Available = 0: pass, upkeep counted 0.
       - Available > 0: pass if upkeep <= Leeway (compare at 0x147eb6a29), else the ownership test.
       - Ownership test: FUN_142dbf2c0(location+0x168, type) lists the buildings of this type at the location; it passes if one has owner (+0x58) = this country and its virtual slot +8 returns true (likely "active", UNVERIFIED). Else skip. DECODED. d. FUN_1425eee30(country, location, type) can-build check, else skip. DECODED (content UNVERIFIED). e. Same-type count (running and started this pass) < same-type cap, else skip. DECODED. f. Type +0x1b8 > 0: ramping or in-flight buildings at the location (0x147ec58b0) < AI_MAX_NEW_BUILDINGS_PER_LOCATION (3), else skip. DECODED. g. FUN_1449faa10, else skip. DECODED: it returns this owner's existing building of the type at the location. FUN_147ec59a0 is the worker filter (building-choice.md, "Worker filter"), decoded 2026-12-05. h. Price: unless FUN_147ec59a0 says it is not needed (role UNVERIFIED), the 21-currency cost of the type goes to 0x147ee7290, which runs affordability 0x148054ae0 (rule 15). Unaffordable and the cost is not empty (FUN_14332eee0): stop the walk (food emergency: skip). DECODED. i. Live rescore with the scorer 0x147ec6750 (L2152); the check cap drops by 1. Utility <= 0: skip. DECODED. So the order uses the stored score, but the start needs the live score to still be positive. j. Start: a CConstructBuildingCommand is posted (FUN_147eece10); same-type count +1; Available and Leeway minus the upkeep from c; build cap -1. A copy of the entry for the next level at the same location goes back into the queue with utility = stored utility x AI_CONSTRUCTION_QUEUE_REPEAT_MULT (0.9)^n - REPEAT_BIAS (0), n = the started entry's repeat count, while level + 1 < max level (FUN_1425f3620, FUN_144a10ad0; names UNVERIFIED). Kept only if > 0. DECODED; the fixed-point pow 0x140ca77a0 MEASURED in the emulator (0.9^2 = 0.81002).
15. Affordability 0x148054ae0(ctx, cost[21], obj, p4, p5, p6), as the walk calls it (p4 = 0, p5 = p6 = the walk flag, which is !(player or automation test), so 1 for AI countries: UNVERIFIED):
    - Stability cost: stability - cost >= ai_stability_target_modifier and >= AI_STABILITY_LOWER_LIMIT (-50).
    - Government power cost: same with ai_government_power_target_modifier and AI_GOVERNMENT_POWER_LOWER_LIMIT (50).
    - The other currencies must be covered (FUN_1428e7f20).
    - Gold price = cost x (1 + ctx[0x7e]) x a discount modifier. Price <= loan headroom + max(treasury, 0).
    - p5: treasury - price >= reserve. p6: treasury - price >= country+0x4f40 (UNVERIFIED meaning).
    - Returns price - (treasury + country+0x4550) < 0. DECODED. So for the AI the binding rule is treasury - price >= reserve; loan headroom only matters when p5 is 0. queue_sim.py tests only treasury >= price; the decoded rule is stricter.

### How war, saving mode and debt change each gate

Corrected 2026-11-23 (review): the column headed "Saving mode (country+0x3f64 != 0)" was the war list, not saving mode. Saving mode has its own column now.

| Gate | At war (country+0x3f64 != 0) | Saving mode (+0xd18 = 1 or 2) | Debt (treasury < 0) |
|---|---|---|---|
| Walk entry (rule 6) | reserve x2: walk needs treasury >= 6 x tax base | not read | surplus < 0: no walk (food emergency excepted) |
| Extra starts k (rule 7) | smaller (surplus over the doubled reserve) | not read | 0 or negative |
| Per entry (12, 15) | treasury - price >= 6 x tax base | not read | price <= loan headroom + 0 and treasury - price >= reserve fail: stop |
| Maintenance (8, 14c) | not changed by the walk | not read | not changed (the budget uses trade balance and income) |
| Close / reopen (2b) | not read | high saving with country+0x45b4 >= 6 closes buildings above 100 % of allowed instead of 120 % | not read directly |

### Defines read (vanilla 1.4.9 values; the MnT live dump has the same)

AI_BUFFER_TAX_BASE_FACTOR 3, AI_CONSTRUCTION_QUEUE_PARALLEL_BUILD_RATIO 0.025, _BUILD_MAX 30, _CHECK_RATIO 0.05, _CHECK_MAX 60, AI_ALLOWED_PARALLEL_SAME_TYPE_CONSTRUCTION_RATIO 0.02, _MINIMUM 3, AI_CONSTRUCTION_QUEUE_SIZE_BUILDING_PRICE_REFERENCE 60, AI_ALLOWED_BUILDING_MAINTENANCE 0.25, AI_BUILDING_MAINTENANCE_LEEWAY 1.2, AI_ALLOWED_FORT_BUDGET 0.1, AI_MAX_NEW_BUILDINGS_PER_LOCATION 3, AI_CONSTRUCTION_QUEUE_REPEAT_MULT 0.9, _REPEAT_BIAS 0, AI_STABILITY_LOWER_LIMIT -50, AI_GOVERNMENT_POWER_LOWER_LIMIT 50, AI_CONSTRUCTIONS_PREDICTED_INCOME_MONTHS 24, AI_CONSTRUCTION_DAILY_RANK_BASE_DIVISION 4, AI_MARKET_CRITICAL_FOOD_THRESHOLD 0.1, AI_MARKET_LOW_FOOD_THRESHOLD 0.5. The scorer's profit gate (AI_BUILDING_PROFIT_THRESHOLD 0.25, _MARGIN_THRESHOLD 1.2) applies only to types with +0xd94 set.
