# EU5 1.4.9: when and why the AI changes its economy sliders

Static decode of eu5.exe 1.4.9 (no game run), 2026-11-23. Tags: DECODED (read from code, and for the steppers also run in the emulator), MEASURED (seen in saves), UNVERIFIED (inferred, not proven). Ports: `Specialized Urban Locations Development/tools/ai_build_sim/sliders.py`, checks `check_sliders.py` and `check_normal.py` (emulator) and `save_sliders.py` (saves). Round 2 (normal mode) added the scorer, the court chooser, index 10 and the command clamp. Ready probe: `Deep Research/targets/eu5-1.4.9/probes/p_sliders.js`.

## Round 3 plain answer (2026-11-23): what the gold and the stability are worth

Keywords: AI sliders, stability investment, gold value, budget, summary
Related: [3. Economic sliders: when and why the AI moves them](overview.md#3-economic-sliders-when-and-why-the-ai-moves-them), [Plain answer](#plain-answer), [Normal mode (round 2)](#normal-mode-round-2)

**The decision, in numbers (normal mode).** Each month the stability chooser compares three levels (now, one 20 % step down, one up) and keeps the one with the highest sum of two values: the gold that level costs, valued as a loss, and the stability it buys. A tie keeps the current level. DECODED and run end to end in the emulator with the real chooser, scorer, valuation entry and cost wrapper (judge PASS, numbers below).
- Cost of one 20 % step, gold per month (both costs are positive; DECODED from code):
  - stability: 0.2 x STABILIY_EXPENSE_FACTOR (0.1) x E / (1 + max(stability_cost_efficiency, -0.5)) = 0.02 x E;
  - diplomatic: 0.2 x DIPLOMATIC_SPENDING_FRACTION (0.1) x (1 + max(diplomatic_spending_cost, -0.99)) x E = 0.02 x E;
  - E is the country's economic base (the ECO_BASE_POP / TAX / SUBJECT / INTEREST / FOREIGN_BUILDINGS / TARIFF / TRADE_PROFIT / TRADE_VALUE breakdown times an INSTITUTIONS factor, 0x14265b690; cached at c+0x5220 when flag 0x14fb57a90 is set). Both functors (0x1427a87e0, 0x1427a8770) fetch the same E.
- Gain of one stability step: STABILITY_INVEST_FACTOR (0.5) x 0.2 = +0.1 stability per month, with the level capped so the country does not pass max stability (0x14286f160). Without `has_stability_investment` (an age_of_traditions advance) both gain and cost are 0, every level ties and the slider does not move.
- The scorer values each cost as `0 - cost` (wrapper 0x147ffc810, functor op 0x14828b270), so spending is a loss of gold. This corrects the round 2 review line that the stability and diplomatic entries are not negated.

**What gold is worth** (valuation 0x147f98da0 plus the gold currency's lambdas; DECODED, judged):
- The valuation runs from the currency's current value to current + amount (amount converted 1e5 to 2^30).
- Gold position g = treasury - total_debt + eco+0x20 + min(12 x c+0x5120, 0) (0x1482530b0; the last two terms' meaning UNVERIFIED). The stability chooser first moves g down by the reserve, 3 x tax base (6 x at war), and gives it back after scoring. The diplomatic chooser has no reserve.
- K = min(12 x tax base, total loan capacity), at least 1 gold. Curve u(g) = (1 - z^-4) / 4 with z = (g + K) / K. The value of one more gold is z^-5 / K: 1/K at g = 0, 1/(32 K) at g = K, 4.2/K at g = -0.25 K. Below g = -0.95 K the curve is flat: gold lost there costs nothing (a deeply indebted country values spending at 0).
- Times (1 + w), w = AI_GOLD_COST_UTIL_FROM_LOW_PROFIT_MARGIN (3) x (1 - m / 0.25), m = the 12-month median balance / income clipped to 0 .. AI_PROFIT_MARGIN_TARGET (0.25). A country with no margin values gold 4 x.
- Times (1 + gold_importance_modifier + eco+0x88) (the weight lambda 0x148253140).

**What stability is worth** (the one ported stability curve, 0x148215ad0): a straight line from 0 at stability -100 to 10 x AI_STABILITY_INHERENT_UTILITY = 2.5 at T = `ai_stability_target_modifier`, flat above T, times (1 + stability_importance_modifier). So one step is worth 0.1 x 2.5 / (T + 100) while stability is below T, and 0 above it. When the country's modifier table has no entry for that key the curve is all zero; vanilla script never sets it. Three more stability lambdas are not ported (0x1482149d0 converter, 0x148214d80 saving up, 0x148214f90 institutions).

**The rule for a mod author** (stability, importances 0, T = 0, K = 12 x tax base): one step up is worth it when

    E < 1.5 x tax base x z^5 / (1 + w),   z = (g - reserve + K) / K,   and stability < T

Both sides are close to linear in the level, so if one step up wins, the next one wins too: the slider walks 20 % a month to 100 % or to 0. Worked examples, computed with the ported curves (tax base 10, so K = 120 and the reserve is 30; values per step):

| Case | Treasury | w | E | Stability | Gold value of a step | Stability value | Chooser goes to |
|---|---|---|---|---|---|---|---|
| A | 30 (g at the reserve, z = 1) | 0 | 10 | -20 | -0.00167 | +0.00250 | 100 % |
| A' | 30 | 0 | 20 | -20 | -0.00336 | +0.00250 | 0 |
| B | 150 (z = 2) | 0 | 100 | -20 | -0.00053 | +0.00250 | 100 % (threshold E < 480) |
| C | 0 (z = 0.75) | 3 (no margin) | 10 | -20 | -0.02825 | +0.00250 | 0 |
| D | 150 | 0 | 10 | +20 | -0.00005 | 0 | 0 |

`stability_cost_efficiency` +0.5 divides the gold side by 1.5; `stability_importance_modifier` +0.2 multiplies the stability side by 1.2; `ai_stability_target_modifier` moves T (and the slope 2.5 / (T + 100)). Diplomatic spending: the same gold side with z = (g + K) / K (no reserve) and the gate below; the benefit is the AI value of the currency mapped from `diplomatic_maintenance_mod` at amount = level - current (kind 1). That currency's curve belongs to the modifier valuation work and is not ported here, so the diplomatic threshold is: value of the modifier step > (1 + w) x 0.02 x E x (1 + diplomatic_spending_cost) x z^-5 / K.

**The saves do not fit the ported stability value alone.** MEASURED, 1668 save, 1789 normal-pattern countries: at stability 60 to 99, 286 of 466 sit at 100 % (93 at 0); at 0 to 10, 131 of 170 sit at 0. Between the 1658 and 1668 saves, 1478 of 1755 normal countries kept the same level for 10 years, including middle levels (40 %: 68, 60 %: 67). With the ported curves a country above T = 0 should walk to 0, and a middle level should not stay. So either stability has more value above 0 than the one ported curve gives (the three unported lambdas, or the target modifier being present), or the scored values are not the ones the ported curves give. The cached path of 0x147f98da0 does not make ties: its lookup 0x147f993f0 keys on (currency, ctx kind, ctx id, time slot) and keeps a list of (amount, value) pairs; an exact amount returns its value, an amount between two cached ones is interpolated (through 0x14286a600), and a near one (within 33 % relative) is extrapolated from the two nearest (read, not run). Whether that cache lives across months, so that stale values are reused, was not read. UNVERIFIED; the p_sliders probe can log the three totals.

**Healthy-and-cash (0x147ee7070), judged:** treasury >= 1.5 x tax base (3 x at war), stability >= 0 when asked, power > 0.55, c+0x45b4 < 1, c+0x7f4 < 1. Confirmed as the review stated.

**Court 50 % pre-check, what the lookup is** (read, not run): the per-government key is a modifier id from the table starting at 0x14f150072: monthly_legitimacy, monthly_republican_tradition (0x14f150074), monthly_devotion (0x14f150076), monthly_horde_unity (0x14f150078), monthly_tribal_cohesion (0x14f15007a) (pointers at 0x14ce2fc28). It is looked up in the country's modifier values (c+0x28b0). So: when the country's monthly gain modifier for its government resource is at most 0 (raw < 1 in 1e5), court is posted at 50 % and the chooser is skipped. DECODED reading; not emulated.

**Saving mode in practice.** The saving-mode stability stepper (0x147ffa3d0) calls 0x14286fb50 directly, and that cost is positive (DECODED: floored at 0). The court stepper uses 0x142f87380, positive by the review's reading and 3 save countries. With positive costs the steppers' budget does the opposite of a budget: `B - current cost + cost(level) < 0` gets easier as the level rises, and the charge `B += cost` raises B for the sliders after it. In practice: in low and high saving, stability investment (stability above the threshold) and court (power 85+) climb in 5 % steps until their growth target is met; the budget only stops them at the first step, when the balance left is below the current spend on that slider (then the slider is not posted and keeps its level). Below the thresholds there is no budget test at all. The sliders after them see a budget raised, not lowered, by that spend. This is what the code does with these inputs; whether it is intended is not ours to say.

**Budget column 9 (court trend).** The fill code of entry 9 in the c+0x31b0 / c+0x3220 caches was not read (scan found 20+ users of c+0x31b0). The use sites agree: the court stepper compares 0x14277e350(c, 9) with the AI_SAVING_MODE_*_GOVERNMENT_POWER_GROWTH defines. UNVERIFIED (from use, not from the fill).

**Round 3 checks** (`rk -t eu5-1.4.9 judge fn`, kernels in Deep Research/work/night-2026-11-23/sliders/kern/):

| Function | Kernel | Result | Mutants killed |
|---|---|---|---|
| 0x147f98da0 valuation entry (core, current value, cache stubbed) | k_147f98da0.py | PASS 2000/2000 | 139/196; the port lines (to_fx, valuation_entry, run) 69/78: survivors are the to_fx saturation edges, the amount == 0 shortcut, one cache-store slot and the currency sign extension; the other 48 are in the TLS setup, the descriptor table generator and the core stub's mark (shared by stub and expectation) |
| 0x148253d80 gold low-margin curve | k_148253d80.py | PASS 2000/2000 | 52/95 (survivors in the fxdiv branch edges and constants) |
| 0x147ee7070 healthy-and-cash | k_147ee7070.py | PASS 3000/3000 | 57/82 (survivors in fxmul edges and the guard constants) |
| 0x147ff8940 diplomatic chooser, end to end (real gate, scorer, valuation entry, wrapper) | k_147ff8940.py | PASS 1500/1500 and 300/300 | 67/177; outside the harness (TLS setup, value_core, stubs) 37/66: survivors are equivalent edits (entry kind 1 -> 2, both mean kind != 0), +-1 byte offsets on the gate's qword reads, and fixed-point edge branches |
| 0x147ff8ef0 stability chooser, end to end (real reserve, scorer, valuation entry, wrapper) | k_147ff8ef0m.py (k_147ff8ef0.py with the TLS helper moved to h_tls.py) | PASS 1500/1500 and 300/300 | 57/121; 45 of the 64 survivors are in the harness model (lv table index, value_core, the move stub), which the stub and the expectation share; outside it 57/76, survivors in fixed-point overflow branches the cases do not reach (fxmul split, cdiv sign, to_fx, war buffer split) and one equivalent (amount == 0 shortcut) |
| 0x147ffa7b0 IO payment poster (saving modes) | k_147ffa7b0.py | PASS 1000/1000 and 300/300 | 59/159; the port itself 17/18 (one survivor, the 12-post record cap); the rest are case-generator and stub lines |

A first diplomatic mutant run reported 60/60 and then 177/177: void, because the kernel loaded its helper by a path built from `__file__`, which the mutant copies do not have, so every mutant failed to import. Fixed (absolute path) before the numbers above. What these rest on: in both chooser runs the valuation core 0x147f9a010 is the SUL engine port (gold curves bit-exact; stability = the one ported curve; diplomatic = a linear stand-in), and the cost and gain functions are tables. So the plumbing (reserve, negation, gate, candidate order, tie rule) is proven; the stability and diplomatic benefit values are not. Not run: the bureaucracy chooser 0x147ff9650 (UNVERIFIED).

## Plain answer

Keywords: AI sliders, budget mode, maintenance, court spending, diplomatic spending, monthly, summary
Related: [3. Economic sliders: when and why the AI moves them](overview.md#3-economic-sliders-when-and-why-the-ai-moves-them), [Round 3 plain answer (2026-11-23): what the gold and the stability are worth](#round-3-plain-answer-2026-11-23-what-the-gold-and-the-stability-are-worth), [Normal mode (round 2)](#normal-mode-round-2)

The AI revisits its sliders once a month: each country on its own day, set by its country id. First it picks one of three budget modes: normal (where about 87 % of countries are in the 1668 save), low saving or high saving. Then it sets every slider for that mode. Whatever it posts, the game stores army, navy and fort at 50 % or more and upkeep at 100 % (the command clamp, below).

**How the scorer decides (normal mode, the "why").** For stability investment, diplomatic spending and the bureaucracy sliders, the AI looks at three levels: where the slider is now, one step down and one step up (20 % steps; 10 % for bureaucracies). For each level it adds up what that level is worth in its internal currency valuation (0x147f98da0, the same valuation the AI uses for modifiers: 2^30 fixed point, time 1.0):
- the gold it costs per month at that level, valued as gold;
- what it buys, valued in the currency of that benefit (stability, or the diplomatic static modifier). It keeps the level with the highest total. A tie keeps the current level, so the slider only moves when a step is strictly better. It moves at most one step per month. DECODED and emulated (0x147ffd250, 0x147ffcbc0).

**Per slider**

| Slider | Normal mode | Low saving | High saving | At war (or preparing for war) |
|---|---|---|---|---|
| Stability investment | Scorer, one 20 % step from the current level: gold value of the cost vs stability value of the gain. Before scoring it sets aside 3 x tax base of gold (6 x at war) | 5 % steps from 0 until stability growth passes 0 (stability > 0, budget-capped) or +0.1 (stability <= 0, cost ignored) | same as low | normal mode doubles the gold set aside; saving rules unchanged |
| Diplomatic | 0 unless healthy-and-cash (below); then scorer, one 20 % step: gold value of the cost vs the AI value of `diplomatic_maintenance_mod` at that level | 0 | 0 | the cash bar is 3 x tax base instead of 1.5 x |
| Court | AI-run countries: plus or minus 5 % a month. Up when last month's balance was positive; otherwise up if the country's government power is falling (column 9 of the resource change table; read 2026-11-23 review), down if not. Before that, 50 % when the country's monthly gain modifier for its government resource (monthly_legitimacy, monthly_republican_tradition, monthly_devotion, monthly_horde_unity or monthly_tribal_cohesion) is at most 0 (round 3, read) | 5 % steps from 0 until government power growth passes a target (+0.3 under 40 power, +0.15 under 85, +0.05 at 85+ and budget-capped) | same as low | no war term |
| Army, Navy | 0 posted, stored as 50 % | same | same | 100 % |
| Fort | 0 posted, stored as 50 % | same | same | 100 % (also when 3+ hostile subunits are near the border) |
| Cultural | 0 | 25 % if a 60-month debt repayment fits, else 0 | 0 | the 100 % army, navy, fort costs are charged first in low saving |
| Colonial, Exploration | 100 % | 50 % if the repayment fits, else 0, cut if the balance would go negative | 0 | as cultural |
| Food | 100 % | 100 % | 80 % of the remaining budget, at least 10 % | |
| Upkeep (buildings) | 100 % | not posted | not posted | always stored as 100 % |
| Index 10, bureaucracies | Scorer per bureaucracy, 10 % steps: gold cost vs the bureaucracy's currency | scorer, 10 % steps | 10 % a month toward 0 | |
| Index 10, IO payments | not posted by this pass | `ai_maintenance_value` (default 0.5) only if the payment ignores saving, else 0 | same as low | |

Healthy-and-cash check (0x147ee7070(c, 1)), all of: stability >= 0; government power > 0.54999 (c+0x68 > 54999 in 1e5 fixed point, so almost always true: 2588 of 2612 countries in the 1668 save are above 0.55); c+0x45b4 < 1 and c+0x7f4 < 1; treasury >= 1.5 x tax base (3 x at war).

**Budget mode** (stored at country+0x4e20 -> +0xd18; 0 normal, 1 low, 2 high):
- To **high saving** when debt is over 10 x tax base, or the country went bankrupt in the last 60 months.
- To **low saving** from normal when the median monthly balance of the last 12 months is negative.
- High drops to low once debt is under 1 and the bankruptcy window is over.
- Low returns to normal only when debt is 0 and the 12-month median balance is at least 0.00001 gold.
- Country +0x3f64 is not a saving flag: it is the size of an int list at +0x3f58, read as "at war".

## Call chain and frequency (DECODED)

Keywords: AI economy tick, daily, monthly, call order, exe trace
Related: [Plain answer](#plain-answer), [3. Economic sliders: when and why the AI moves them](overview.md#3-economic-sliders-when-and-why-the-ai-moves-them)

- CTickTask_AIEconomyDaily, then 0x1440f8b50 per country, then **0x147ef36a0**.
- Gate at 0x147ef4d05: the code runs only when day-of-month index % days_in_month == country_id(c+0x10) % days_in_month.
  - The month length table is at 0x14c4ead8c.
  - So the pass runs once a month per country, staggered by id.
- 0x147ef36a0 then calls 0x147ea45c0 and 0x147ff5320(ai, 0), then the mode decision, then 0x147ff5320(ai, 1).
  - The tax pass 0x147f01880 and the slider pass **0x147ef70a0** run only if `*param_1 + 0x4de0 != 0`.
  - That flag probably means "the AI runs the budget" (UNVERIFIED).
- The game date is the int at `[[0x14fb1f2b0]+8]`, in hours from an epoch 43800000 hours (5000 years) back.

## Budget mode decision (DECODED, 0x147ef36a0 decompile L824-944)

Keywords: budget mode, saving mode, normal mode, AI economy, exe trace
Related: [Plain answer](#plain-answer), [3. Economic sliders: when and why the AI moves them](overview.md#3-economic-sliders-when-and-why-the-ai-moves-them)

Inputs:
- current mode: `*(c+0x4e20) + 0xd18`, one pointer (corrected 2026-11-23, review: was written `*(*(c+0x4e20)) + 0xd18`; L827-828 `lVar31 = *param_2` is the country, then `*(int *)(*(longlong *)(lVar31 + 20000) + 0xd18)`)
- debt: c+0x4550 (eco+0x150, total_debt)
- thr: AI_HIGH_DEBT_RATIO_TO_TAX_BASE (10, 0x14fb5dd18) x tax base (c+0x3080)
- over: date(c+0x4520) + BANKRUPTCY_DURATION_IN_MONTHS (60, 0x14fb5dcf8) <= today
- med: 0x142f8ace0(eco+8), the median of the last BALANCE_STATISTICS_IN_MONTHS (12, int at 0x14fb5dd24) entries of recent_balance

Transitions:

| from | condition | to |
|---|---|---|
| 2 | debt < 1 and over | 1 (otherwise no write) |
| 1 | debt > thr, or not over | 2 |
| 1 | med >= 1 and debt <= 0 | 0 (otherwise stays) |
| 0 | debt > thr, or not over | 2 |
| 0 | med < 0 | 1 (otherwise stays) |

- The decision is written as pending to ai+0x2f8 (value) and +0x2fc (has-value) at 0x147ef5122.
- The slider pass reads the pending value first.
- The persistent field +0xd18 is written by 0x14809f3c0 from [r12+0x2d0] when [r12+0x2d4]==1, at 0x1480a0392. That r12+0x2d0 is the same slot as ai+0x2f8 is UNVERIFIED.
- Median rounding (even count): sum s of the middle pair; q = trunc(s/1e5)*1e5; k = trunc(q/2e5); result = trunc((s-q)/2) + ((q-k*2e5) >> 1) + k*1e5. DECODED and emulated.

## Slider index (DECODED from maintenance_history order and the court cost call)

Keywords: slider list, maintenance history, slider order
Related: [Plain answer](#plain-answer), [3. Economic sliders: when and why the AI moves them](overview.md#3-economic-sliders-when-and-why-the-ai-moves-them)

| Index | Slider |
|---|---|
| 0 | Court |
| 1 | Army |
| 2 | Navy |
| 3 | Fort |
| 4 | Cultural |
| 5 | Diplomatic |
| 6 | Food |
| 7 | Colonial |
| 8 | Exploration |
| 9 | Upkeep |
| 10 | Per-object maintenance: bureaucracies ((c+0x33e0)+0x2a0) and IO payments (c+0x44f8), posted through
0x148287d70 with the object id at +4 (see Normal mode) |

- Slider posts: index in a command at +0, value at +0x1d0, posted through 0x143d89230.
- Stability investment is posted separately, at the shared exit 0x147eff876.

## The budget the sliders are tested against

Keywords: AI budget, balance, income, slider cost
Related: [Plain answer](#plain-answer), [3. Economic sliders: when and why the AI moves them](overview.md#3-economic-sliders-when-and-why-the-ai-moves-them)

- **B** (pppppuStack_258) starts as the last entry of recent_balance (eco+8, data c+0x4408, count c+0x4414), at L1074-1079. DECODED.
- In the saving modes, 0x147ff9fd0 first re-bases B for idx 0..8: B = B - cost(i, current level eco+0xa8+8i) + cost(i, 0).
  - It also fills map808[i] = cost(i, 0).
  - So B is "the balance if every slider were at 0". DECODED reading; the stability part of 0x147ff9fd0 is not fully read.
- map c08[i] = cost at 100 % for i = 5, 7, 8, 4, 6 (L1168-1182).
- Costs come from 0x142f87380(eco, &out, idx, level, 0) and 0x14286fb50 (stability). Both evaluate script breakdowns.
- **Sign** (UNVERIFIED): the steppers only make sense if a cost is a balance contribution, negative for an expense.
  - `B -= current cost` frees the current spend.
  - `B + cost(level) < 0` means "cannot afford".
  - 0x147ee7390 (allowed building maintenance for the build AI, not the slider pass) subtracts the same costs from income as if they were positive.
  - Not yet checked in a live game.
  - Review 2026-11-23, new evidence for 0x142f87380 (the slider cost; not 0x14286fb50):
    - It returns entry 2 of the cache at c+0x3220 (0x143a93850 / 0x14277f110), filtered by the slider's category (table 0x14ca29340[idx]) at the given level. 0x142759750 reads the same cache and returns cache_0x31b0[col] - cache_0x3220[col], so that cache is the loss side and its entries are subtracted: read as positive magnitudes. UNVERIFIED (read).
    - Saves: high-saving food is min(1, 0.8 x B / E6) floored at 10 %, E6 = 0x142f87380(eco, 6, 100 %). With E6 < 0 every level would be 10 %. The 1668 save has 2 high-pattern countries at 0.187 and 0.245, the 1658 save one more at 0.669, all with a positive last balance. So E6 > 0 there: food cost is positive. MEASURED (3 countries; food could also be set by script, so light).
    - If slider costs are positive, the saving steppers' budget test `B - cur_cost + cost(level) < 0` gets easier as the level rises and the charge `B += cost` raises B: the budget caps of the saving-mode court stepper (power >= 85 branch), the stability stepper (stability > 0 branch) and the fixed-value setter would almost never bind. That is what the code does with positive inputs; whether the game intends it is not ours to say. The court scorer branch negates 0x142866f30 before valuing it as gold, which fits a positive cost; the stability (0x14286fb50) and diplomatic (0x142868980) entries are not negated, and their sign is still open. p_sliders T and K rows settle all of it.
    - Round 3 correction: both entries are negated (wrapper 0x147ffc810 -> op 0x14828b270, 0 - inner), and both costs are positive (0x14286fb50 and 0x142868980 floor at 0). DECODED, and run in the chooser kernels.
- Low saving debt repayment (L2751-2815): B -= debt / max(1e5, AI_SAVING_MODE_MONTHS_TO_REPAY_DEBT = 60), using the 1e5 division idiom.
  - If B > 0 is left: Diplomatic 0, Colonial 0.5, Exploration 0.5, Cultural 0.25, each through 0x147ffac30.
  - Otherwise all four are 0.
  - At war or war-prep, the fort, army and navy costs at 100 % are charged first.
- Normal mode has no B test except the stability buffer: 0x147ff8ef0 reserves AI_BUFFER_TAX_BASE_FACTOR (3, 0x14fb81a80) x tax base, x2 at war, via 0x147ebe160(-buffer), and gives it back after scoring.
- 0x147ee7390, allowed building maintenance (DECODED, read only):
  - inc = max(c+0x5200, 0) + c+0x3070; if inc <= 0, the result is 0.
  - a = AI_ALLOWED_BUILDING_MAINTENANCE (0.25) x inc.
  - spare = inc - (stability cost at 100 % + court cost at 100 %) - 50.
  - If spare > 0, a += spare / 4.

## Mode rules in 0x147ef70a0 (DECODED unless tagged)

Keywords: budget mode, saving mode, slider rules, exe trace
Related: [Plain answer](#plain-answer), [3. Economic sliders: when and why the AI moves them](overview.md#3-economic-sliders-when-and-why-the-ai-moves-them)

The mode is read at the top: ai+0x2f8 if byte +0x2fc == 1, else the persistent value. Branches: `uVar5 == 2` at L1187, `== 1` at L2218, `== 0` at L3259. Flag names:
- war = c+0x3f64 != 0
- prep = 0x147f3c910 and 0x147ee7070(c, 1)
- border = hostile-border loop, L246-1048, using AI_HOSTILE_BORDER_MIN_SUBUNITS

| Slider | Normal (0) | Low saving (1) | High saving (2) |
|---|---|---|---|
| Army, Navy | 1 if war or prep, else 0 | same | same |
| Fort | 1 if border, war or prep, else 0 | same | same |
| Court | 0x147ff7f00 (see Normal mode); 50 % when the government's monthly resource modifier (c+0x28b0, key from 0x14f150072) is < 1 raw (round 3, read) | stepper 0x147ffa5d0 | stepper 0x147ffa5d0 |
| Stability inv. | 0x147ff8ef0: buffer, then scored candidates 20 % around current (c+0x4518) | stepper 0x147ffa3d0 | stepper 0x147ffa3d0 |
| Diplomatic | 0x147ff8940: 0 unless 0x147ee7070(c, 1), else scored 20 % around current (c+0x44d0) | 0 | 0 |
| Cultural | 0 | 0.25 if repay fits, else 0 | 0 |
| Colonial, Exploration | 1 | 0.5 if repay fits, else 0 | 0 |
| Food | 1 | 1 | food rule |
| Upkeep | 1 | not set | not set |
| Index 10 bureaucracies | 0x147ff9650 scored, 10 % steps | 0x147ff9650 scored | -10 % per month toward 0 |
| Index 10 IO payments | not posted | 0x147ffa7b0 | 0x147ffa7b0 |

- Food rule in high saving (read, not emulated):
  - If E6 = c08[6] = 0: 100 %.
  - Else min(100 %, 0.8 x max(B, 0) / E6), floored at 10 %.
  - Then B += E6 x level.
- In the saving branches, 0x147ffa7b0 posts the IO payment list through 0x148287d70.
- Saving modes run 0x147ff9fd0, then stability 0x147ffa3d0, then court 0x147ffa5d0.

Normal-mode court, candidates and the scorer: see the Normal mode section.

**Stability stepper, 0x147ffa3d0(ctx, cur_cost, &B)** (DECODED, emulated):
- Setup:
  - stab = c+0x38.
  - target = stab > THRESHOLD (0) ? HIGH_STABILITY_GROWTH (0) : LOW_STABILITY_GROWTH (0.1).
  - B -= cur_cost.
- Above the threshold:
  - lvl = 0, 5000, ...
  - c = cost(lvl), or 0 if the country vcall says invalid.
  - If B + c < 0: stop and charge the previous cost.
  - Otherwise out = lvl. If growth(lvl) > target, stop and charge c.
  - The loop also stops once lvl reaches 95001 or more.
- At or below the threshold: the same without the budget test, against LOW_STABILITY_GROWTH.
- Finally B += charged cost.

**Court stepper, 0x147ffa5d0(&c, &eco, cur_cost, &B, &out)** (DECODED, emulated):
- Setup:
  - power = c+0x68.
  - low = power < CRITICAL (40) ? VERY_LOW (0.3) : LOW (0.15).
  - hi = power >= THRESHOLD (85) ? HIGH (0.05) : low.
  - B -= cur_cost.
  - base = 0x14277e350(c, &t, 9) - growth(current court eco+0xa8).
- Power < 85: climb from 0 until growth(lvl) + base > low; no budget test.
- Power >= 85:
  - If B + cost(0) < 0: out is left alone and nothing is charged.
  - Otherwise climb until growth + base > hi, or until the next step's cost makes B negative.
- Finally B += the charged cost.

**Fixed-value setter, 0x147ffac30(ctx, idx, value)**:
- ctx = {&B, target, map808, mapc08}; m_a = map808[idx], m_b = mapc08[idx]. A miss reads 0x14c8343d8.
- If B < 1: post 0.
- Else need = (m_b - m_a) x value / 1e5 - m_a.
  - If B < need: post (m_a + B) x 1e5 / max(1e5, m_a - m_b).
  - Else post value.
- This matches the define comment "or lower if it would mean a negative balance".
- The budget charge after the post and the sign of the maps are UNVERIFIED.

## Normal mode (round 2)

Keywords: normal mode, slider scorer, maintenance value, court, exe trace
Related: [3. Economic sliders: when and why the AI moves them](overview.md#3-economic-sliders-when-and-why-the-ai-moves-them), [Plain answer](#plain-answer), [Round 3 plain answer (2026-11-23): what the gold and the stability are worth](#round-3-plain-answer-2026-11-23-what-the-gold-and-the-stability-are-worth)

**Scorer 0x147ffd250(c_holder, &out, ai, entries, cands, log)** (DECODED, emulated 20000/20000):
- Count 0: out = 0. Count 1: out = that candidate.
- Otherwise for each candidate in list order: sum = 0; for each entry {kind +0, currency id +4, functor +0x40} (stride 0x48):
  - amount = functor(candidate) (vtable +0x10).
  - kind != 0: amount -= *0x147fa3ef0(valuer, currency, ctx), the currency's current value.
  - sum += 0x147f98da0(valuer = 0x147ebea70(ai), &res, currency, ctx{8, country id c+0x10}, amount, 0x40000000, log, 0, 0). 0x147f98da0 is the entry to the currency value engine; it calls 0x147fa3ef0 and the recursive value 0x147f9a010 (ported in engine.py as currency_value_fx; that port is not re-checked here).
  - best starts at 0x8000000000000000; `if best < sum` picks, so ties keep the earlier candidate.
- Port: `sliders.scorer_pick`. The valuation itself is stubbed in the check; the selection rule is what is proven.
- Defines read by the scorer: none. The two globals it reads (0x14fc01140, 0x14fc0be88) are the currency name table for the log.

**Candidates 0x147ffcbc0(out, cur, step)** (DECODED, emulated 20000/20000), in order:
- cur < 1: {clamp(cur), 2 x step, step}.
- 1 <= cur < 1e5: {cur, max(cur - step, 0), min(cur + step, 1e5)}.
- cur >= 1e5: {1e5, 1e5 - step, 1e5 - 2 x step}.
- The current level is always first, so a tie keeps it. Port: `sliders.candidates`.

**Stability investment, 0x147ff8ef0** (entries DECODED from the build calls; values of the lambdas UNVERIFIED):
- Buffer: 0x147ebe160(valuer, gold id, ..., -buffer) before scoring and +buffer after, buffer = AI_BUFFER_TAX_BASE_FACTOR (3) x tax base (c+0x3080), x2 when c+0x3f64 != 0 (at war). This lowers the gold the valuer sees as available while the step is scored; that it makes gold dearer is the expected effect, not proven.
- Candidates 0x147ffcbc0(c+0x4518, 20000).
- E1: kind 0, gold (registry+0x40), functor 0x1427a87e0 -> 0x14286fb50(out, c, base, level, flags): the stability investment cost (strings STABILITY_SLIDER_BASE, STABILITY_INVESTMENT_EFFICIENCY_PERCENT). Not negated, so 0x14286fb50 returns a balance delta (negative for a cost). UNVERIFIED sign. Round 3 correction: 0x14286fb50 returns max(0, ...), a positive cost, and the entry is built through the negating wrapper 0x147ffc810, so the scorer values -cost. DECODED.
- E2: kind 0, stability (registry+0x44), functor 0x142793750: the stability gain from the slider (game_stability_expense_setting_struct, INVEST_FROM_SLIDER).

**Diplomatic, 0x147ff8940**:
- out = 0 unless 0x147ee7070(c, 1).
- Candidates 0x147ffcbc0(c+0x44d0, 20000).
- E1: kind 0, gold, functor 0x1427a8770 -> 0x142868980 (DIPLOMATIC_COST_BREAKDOWN, DIPLOMATIC_MAINTENANCE). Not negated (same sign reading as stability).
- E2: kind 1, currency = registry+200 map[static modifier at cache+0x7f0], identity functor (vtable 0x14ce1f468, call 0x14828c210: amount = level). The static modifier cache 0x1449e0090 stores `diplomatic_maintenance_mod` at +0x7f0 (0x1449e1b05, name string 0x14ca8b95e). DECODED. So E2 = AI value of moving that modifier's strength from its current value to the candidate level. At 100 % the modifier gives monthly_diplomats 0.4, max_diplomats 3, subject_loyalty 30, annexation_speed_base 0.5, diplomatic_reputation 3, counter_espionage 0.5 (main_menu/common/static_modifiers/country.txt). Missing from the map: currency id 0xffffffff.

**Court, 0x147ff7f00** (branch choice and trend rule DECODED and emulated 20000/20000; scorer entries DECODED):
- Before the chooser (0x147ef70a0 L3270-3299): a 16-bit key from the per-government table 0x14f150072 (index (c+0x33e0)+0x178 -> +0xb8, 1..4; filled at load) is looked up in the c+0x28b0 map; if the value is < 1 the court is posted at 50 % and the chooser is skipped. The same key table is read by the court cost 0x142866f30 and the legitimacy gain 0x142794680, so it is the government's power currency; what the map value means is UNVERIFIED. Round 3: the keys are modifier ids (monthly_legitimacy 0x14f150072, then monthly_republican_tradition, monthly_devotion, monthly_horde_unity, monthly_tribal_cohesion) and c+0x28b0 is the country's modifier value table, so the value is that modifier's total. Read, not emulated.
- Bytes (named from the console command 0x14977fec0, which toggles the same predicate and prints "AI enabled for " / "AI disabled for "):
  - c+0x627c: AI brain dead (console "AI brain dead").
  - c+0x626e: console override present; c+0x626d: console override value (AI on).
  - c+0x626c: AI controls this country (default; 0 for a human player).
  - c+0x33d8 & ~1 == 2: country type check used with the override.
- AI-run = 0x627c == 0 and (0x626e == 1 ? 0x626d != 0 and type check : 0x626c == 1). AI-run: trend rule. Otherwise 0x626c == 0 runs the scorer branch, else keep c+0x44a8. Port: `sliders.court_branch`.
- Trend rule (0x147ff838d), cur = c+0x44a8: if recent_balance has entries and the last is > 0: up. Otherwise x = 0x142759750(c, &x, 9, 0) = income[9] - expense[9] of the budget breakdown; x < 0: up, else down. Column 9 (review 2026-11-23): 0x142759750 returns cache_0x31b0[col] - cache_0x3220[col], the gain and loss sides of the country's per-resource change table (0x142f87380 reads the slider gold cost as entry 2 of the loss side). The saving-mode court stepper calls 0x14277e350(c, &t, 9) on the same c+0x31b0 cache with the same index 9 as "total government power growth". So x is the net monthly government power change, and the rule reads: court up when last month's gold balance was positive, or when government power is falling; down only when the balance was not positive and power is steady or rising. Branch directions checked in the disassembly (0x147ff83aa `jg` up, 0x147ff83ca `js` up, else down). Column 9 = government power: UNVERIFIED (read, shared index; no check). Up = min(cur, 95000) + 5000; down = max(cur, 5000) - 5000. Port: `sliders.court_trend_step`.
- Scorer branch (human countries or AI off): candidates 0..100 % in 10 % steps; E1 kind 0 gold, functor wrapper 0x14828b5f0 = inner(level) x captured -1e5 (fx_mul, emulated 20000/20000), inner 0x142643ea0 -> 0x142866f30 (COURT_COST_BREAKDOWN): so the court cost is negated before valuing, unlike the stability and diplomatic costs; E2 kind 0, currency registry+0x5c, functor 0x142794680 (legitimacy expense setting, the government power gain).

**Bureaucracies, index 10, 0x147ff9650** (normal branch L4579; low saving L3161): for each bureaucracy in (c+0x33e0)+0x2a0 (CBureaucracy, lookup 0x141115660) that passes two vtable checks:
- candidates 0x147ffcbc0(bureaucracy+0x20[byte +0x30], 10000);
- E1 kind 0 gold, functor 0x14ce1f328 over a cost summed from 21 breakdown lines (0x14257e260);
- E2 kind 1, currency = registry map at +0x168 keyed by bureaucracy+0x18, identity functor.
- High saving instead posts level - 10 % toward 0 (L2109-2135).
- Entry details beyond this are UNVERIFIED.

**IO payments, index 10, 0x147ffa7b0** (called only in the saving branches, L2101, L2804, L3153):
- for each international organization in c+0x44f8 (CInternationalOrganization, lookup 0x1401e0d70) and each payment object: post 0x144b0d4b0(payment) if payment+0x3d8 == 1, else 0.
- 0x144b0d4b0: payment+0x3c4 == 0 -> AI_DEFAULT_IO_MAINETANCE_VALUE (0.5, 0x14fb831c8); else the script value at payment+0x318 (`ai_maintenance_value`, root country).
- The readme (in_game/common/international_organization_payments/readme.txt) says `ai_maintenance_value` is the AI slider value and `ai_maintenance_ignore_saving` keeps it in saving mode. So +0x3d8 is ai_maintenance_ignore_saving (UNVERIFIED by field read; fits the call sites).

**Index 10 identity** (DECODED): index 10 is not a country slider. It is the per-object maintenance post for bureaucracies and international organization payments; the object id rides in the command (+4).

**Where 0 becomes 0.5: CChangeMaintenanceCommand execute 0x1427d6670** (vtable 0x14c84d3e8, called from 0x1427d6600 with eco = c+0x4400; DECODED, emulated 20000/20000):
- For each posted entry with idx <= 9: upkeep (9) is forced to 100 %; army, navy, fort (1..3) are clamped to 50..100 %; the rest to 0..100 %; stored at eco+0xa8+8 x idx. idx > 9 is not stored by this loop.
- 0x147ffac30 (setter) and 0x143d89230 / 0x148287d70 (posters) have no floor: the setter posts 0 when B < 1 and a budget-capped value otherwise; the posters only append to the command list.
- 0x1427d6600 also writes stability investment c+0x4518 from the command (+0x28) with no clamp.

**Pending mode to stored mode** (partly DECODED): 0x14809f3c0(delta, c) applies an AI strategy result to the AI state [c+0x4e20]: each field is copied only when its has-value byte is 1; the mode goes delta+0x2d0 -> +0xd18 when delta+0x2d4 == 1 (0x1480a038a). Its callers: a country command InternalExecute (0x1427c9f50, country_commands.cpp), RecalcAiStrategy (0x14300cef0, gamestate.cpp) and YearlyRunForCountry (0x143eacac0 via 0x148066540, ai_strategy.cpp). So the stored mode changes when an AI strategy result is applied, not inside the monthly slider pass. That the monthly decision's ai+0x2f8/+0x2fc is this delta's +0x2d0/+0x2d4 (a 0x28 base offset) is UNVERIFIED.

**Units** (MEASURED on the 1668 save, plus the define scale):
- Government power c+0x68: 1e5 per point (define 85 is stored as 8500000 and compared with it in 0x147ffa5d0). Saves show government_power 0.047 to 100. So `> 54999` in 0x147ee7070 means power > 0.55 points: true for 2588 of 2612 countries. It reads like a 0..1 literal left in a 0..100 scale; that intent is UNVERIFIED.
- Stability c+0x38: 1e5 per point; saves show -100 to 100. The thresholds (0) are in the same scale.

## Defines read (vanilla 1.4.9 values)

Keywords: defines, NAI, NEconomy, vanilla values
Related: [Plain answer](#plain-answer), [3. Economic sliders: when and why the AI moves them](overview.md#3-economic-sliders-when-and-why-the-ai-moves-them)

| Define | Value | Address |
|---|---|---|
| AI_HIGH_DEBT_RATIO_TO_TAX_BASE | 10 | 0x14fb5dd18 |
| BANKRUPTCY_DURATION_IN_MONTHS | 60 | 0x14fb5dcf8 |
| BALANCE_STATISTICS_IN_MONTHS | 12 | 0x14fb5dd24 |
| AI_BUFFER_TAX_BASE_FACTOR | 3 | 0x14fb81a80 |
| AI_SAVING_MODE_MONTHS_TO_REPAY_DEBT | 60 | 0x14fb81a98 |
| AI_SAVING_MODE_COLONIAL_MAINTENANCE | 0.5 | 0x14fb81aa0 |
| AI_SAVING_MODE_EXPLORATION_MAINTENANCE | 0.5 | 0x14fb81aa8 |
| AI_SAVING_MODE_CULTURAL_MAINTENANCE | 0.25 | 0x14fb81ab0 |
| AI_SAVING_MODE_STABILITY_THRESHOLD | 0 | 0x14fb82440 |
| AI_SAVING_MODE_HIGH_STABILITY_GROWTH | 0 | 0x14fb82448 |
| AI_SAVING_MODE_LOW_STABILITY_GROWTH | 0.1 | 0x14fb82450 |
| AI_SAVING_MODE_GOVERNMENT_POWER_THRESHOLD | 85 | 0x14fb82458 |
| AI_SAVING_MODE_HIGH_GOVERNMENT_POWER_GROWTH | 0.05 | 0x14fb82460 |
| AI_SAVING_MODE_GOVERNMENT_CRITICAL_POWER_THRESHOLD | 40 | 0x14fb82468 |
| AI_SAVING_MODE_LOW_GOVERNMENT_POWER_GROWTH | 0.15 | 0x14fb82470 |
| AI_SAVING_MODE_VERY_LOW_GOVERNMENT_POWER_GROWTH | 0.3 | 0x14fb82478 |
| AI_ALLOWED_BUILDING_MAINTENANCE | 0.25 | 0x14fb81ed8 |
| AI_HOSTILE_BORDER_MIN_SUBUNITS | 3 | 0x14fb7f5e0 |
| AI_DEFAULT_IO_MAINETANCE_VALUE | 0.5 | 0x14fb831c8 |
| AI_DEFAULT_BUREAUCRACY_MAINETANCE_VALUE | 1.0 | 0x14fb63368 (only accessor refs found; readers not traced) |
| AI_SAVING_BUREAUCRACY_MAINETANCE_VALUE | 0.7 | 0x14fb63380 (only accessor refs found; readers not traced) |

Values come from game/loading_screen/common/defines/00_defines.txt: the exe image holds 0 at every one of these addresses (filled at load). Fixed-point defines are stored x 1e5. File: work/night-2026-11-23/sliders/ defines_values.json.

## Saving mode and buildings (AI building manager)

Keywords: saving mode, building manager, close buildings, reopen buildings, maintenance, AI budget
Related: [Plain answer](#plain-answer), [3. Economic sliders: when and why the AI moves them](overview.md#3-economic-sliders-when-and-why-the-ai-moves-them)

The stored or pending mode is also read outside the slider pass, in the building manager (f_147ea4a50.ann.c L6536-7010, read only, UNVERIFIED):
- mode = ai+0x2f8 if ai+0x2fc == 1, else *(country+0x4e20)+0xd18 (the same two-step read as the slider pass).
- r = last_months_building_maintenance (c+0x52b0) x 1e5 / allowed (0x147ee7390), only when allowed > 0.
- Close (CCloseBuildingCommand via 0x147ee6230): when r > AI_BUILDING_MAINTENANCE_LEEWAY (1.2), or when mode == 2 (high saving) and c+0x45b4 >= 6 and r > 1.00001. It closes open (+0x69 = 1), owned buildings whose type makes no goods (+0xd94 = 0) and has +0xdd2 = 0, adding each one's upkeep until the excess is covered.
- Reopen (COpenBuildingCommand via 0x147ee66d0): when r < 1 and c+0x45b4 == 0, on closed non-producing buildings.
- So high saving (with the counter at 6+) closes modifier buildings at 100 % of the allowed budget instead of 120 %.

## AI Loan Repayment (exe trace, 1.4.9, 2026-12-11)

Keywords: loan repayment, debt, reserve, auto-pay, bonds, CRepayLoanCommand, AI_LOAN_CHECK_DAYS, AI_REDEEM_BONDS_UPDATE_MONTHS, float debt
Related: [Plain answer](#plain-answer), [3. Economic sliders: when and why the AI moves them](overview.md#3-economic-sliders-when-and-why-the-ai-moves-them), [Defines read (vanilla 1.4.9 values)](#defines-read-vanilla-149-values)

Traced in `eu5.exe` (`0x147efc880` AI loan tick, `0x147f219d0` credit automation / repayment pass, `0x1480aa910` treasury deduction): when monthly balance >= 0, the AI is hardcoded to greedily repay loans as soon as it can afford them, keeping zero cash reserve.

- Cadence (`0x147efc968`): `0x147efc880` gates on `NAI::AI_LOAN_CHECK_DAYS` (`0x14fb8ed50`, modulo day + country offset) and requires active loans (`[country+0x45cc] > 0`).
- Positive balance (`0x147efca2a` / `0x147f21a04`): loads raw available treasury (`[ai_ctx+0x358]`) with no reserve subtracted, iterates active loans (`[country+0x45c0]`), skips bonds (`[loan+0x30] != 0`), computes `payoff_cost = principal + (principal * interest / 12) * max(remaining_months, 0)`, and tests only `payoff_cost <= available_gold` (`0x147efcc78` / `0x147f21d16`).
- Whenever `payoff_cost <= available_gold`, `0x1480aa910` checks `available_gold - payoff_cost >= 0`, deducts `payoff_cost`, and queues `CRepayLoanCommand` (`vtable 0x14c857b68`), repeating until no remaining loan fits and draining the treasury down to just under the smallest loan.
- No define, gold utility curve (`AI_MAX_GOLD_UTILITY_TAX_BASE_MONTHS`), `gold_importance_modifier`, or currency bias (`AddAiCurrencyAmountBias`) is read in the positive-balance repayment loop, so you cannot teach the AI to float debt while keeping a treasury reserve.
- Negative balance (`0x147efcf87` / `0x147f21a3d`): skips the greedy loop and checks deficit runway (`treasury / -balance`) and grace/coverage months (`LOAN_REPAY_GRACE_PERIOD_IN_MONTHS` / `CREDIT_AUTOMATION_LOAN_COVERAGE_MONTHS`) before paying.
- Bonds (`[loan+0x30] == 1`): handled separately in `0x147f21f56` on `NAI::AI_REDEEM_BONDS_UPDATE_MONTHS`, which also redeems greedily whenever `available_gold >= bond_principal` with no reserve.
