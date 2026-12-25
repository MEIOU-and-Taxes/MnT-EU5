# AI: Diplomacy and Peace Deals

## AI peace deals (exe 1.4.9, static, 2026-12-06)

Keywords: AI peace, peace treaty, war score, demands, surrender, defeat, win chance, defines, exe trace
Related: [When Things Fire](../script/events-and-on-actions.md#when-things-fire), [1. What the AI values, and what it is blind to](overview.md#1-what-the-ai-values-and-what-it-is-blind-to)

How an AI country builds the peace deal it demands. Static decode only; no in-game test yet.

**1. Budget: how much warscore the AI wants** (`0x148053390`). The AI uses its win chance (`0x147fefac0`, `WAR_WIN_CHANCE_SENSITIVITY`) and its war enthusiasm (`0x142acef50`):
- Win chance above 80%: 100.
- 60% to 80%: 53.5 + 25 × war enthusiasm.
- 40% to 60%: (current warscore + 16.5 + 33 × war enthusiasm) / 2.
- Below 40%: 0, or the current warscore when that is negative.
- The budget is never below the current warscore. Then × (1 + `expected_warscore_modifier`).
- In the first `EARLY_PEACE_TIME_MONTHS` (4) the AI asks for (budget + `EARLY_PEACE_TIME_BASE`) × `EARLY_PEACE_TIME_FACTOR`, clamped to 0..100. After those months the budget is 0 when warscore is below `MINIMUM_WAR_SCORE_TO_CONSIDER_DEFEAT` or win chance below `MINIMUM_WIN_CHANCE_TO_CONSIDER_DEFEAT`; the early months skip this check, so a losing AI also demands land then (`0x14805c400`, 1.4.10).
- Below `MIN_WARSCORE_TO_DEMAND` (10) the AI demands nothing.

**2. Score of each possible item** (builder `0x14804c4d0`, score `0x1481ab400`). Every treaty the AI could demand gets a cost and a score. Score = desire × reach × integration × geography × loser share. All factors multiply, so any factor of 0 removes the item. Scripted treaties use only their `ai_desire`; the other four factors are 1.

**Desire of a location** (cede location, `0x142c67750`):
- (war worth × `AI_CONQUER_LOCATION_TREATY_WAR_WORTH_FACTOR` 0.5 + `AI_CONQUER_LOCATION_TREATY_BASE_SCORE` 3)
- × (1 + `AI_CONQUER_TREATY_DESIRE_LOCATION_DISTANCE_FACTOR` × min(distance from the taker's capital, `..._DISTANCE_MAX` 1500) / `..._DISTANCE_DIVIDER` 250), so 1.0 down to 0.4.
- × conquer desire / 100. Conquer desire is the 0 to 100 number from `0x14806f860`, built from the `CONQUER_DESIRE_*` defines. Their define comments match the code. The map tooltip `LocationMapTooltip_ai_conquer_desire` shows its breakdown.
- × `AI_CONQUER_TREATY_DESIRE_FROM_WORTH_MULT` (5).
- × war goal factor: 1 + `AI_CONQUER_TREATY_DESIRE_WARGOAL_BASE` = 3 inside the war goal, `AI_CONQUER_TREATY_DESIRE_NOT_WARGOAL_MULT` 0.5 outside it, 1 if the war has no goal area.
- + the war CB's `ai_cede_location_desire` script value (root = taker, scope:location, scope:war). Vanilla sets -1000 on CBs that must not take land.

**Reach** (`0x142c697a0`, same code in 1.4.10 at `0x142c6bef0`): 1 or 0. The location gets 1 when one of these is true:
- A neighbor belongs to the taker, or to any subject below the taker in the overlord chain (`0x1425f8c30`), and has max control above 0 (`0x143108480` is location max control). So the AI can take land that touches only a subject. The geography factor counts such land as bordering too.
- A path search finds a connection. The search can cross locations already offered to the same taker in this deal (cede location and treaty type 0x19). It ends at a taker location with max control above 0.
- The CB has `allow_ports_for_reach_ai = yes` (CB +0xb11), the taker has ports, and the location is coastal. Vanilla sets this only on the crusade CB.
- A taker with no locations uses only the deal's own locations for the search.

**Integration** (`0x142c6aa90`): 0.5 when the deal's new land is over (taker +0x2d4, the cabinet size per the define comment, + `PEACE_DEAL_ADDITIONAL_INTEGRATION_LIMIT`) × `PEACE_DEAL_INTEGRATION_LIMIT_MULTIPLIER`; otherwise 1. It is a score cut, not a block, despite the define comment.

**Geography** (`0x142c6b6b0`). It starts at 1 and compares against the taker's land plus the locations already in the deal:
- Potential bordergore: the loser's locations around this one would no longer connect to each other. × `AI_CONQUER_TREATY_DESIRE_POTENTIAL_BORDERGORE` (0.005, doubled to 0.01 in one sub-case).
- Same province as the taker's land or the deal: × `AI_CONQUER_TREATY_DESIRE_SAME_PROVINCE` (3).
- The loser holds `..._SMALL_AREA_THRESHOLD` (5) or fewer locations in the area: × `..._SMALL_AREA_FACTOR` (1.5).
- Borders the taker or the deal: × `AI_CONQUER_TREATY_DESIRE_ADJECENT` (5). Not bordering: × 1/5.
- Far land: the location does not border the taker, and its straight-line map distance from the taker's capital is over `AI_CONQUER_DESIRE_DISTANCE_BASE` + `_PER_AGE` × age index + `_PER_COUNTRY_SIZE` × taker location count. Inside the war goal, nothing changes. Outside the war goal the factor becomes 0. One exception: a positive entry for that location in an AI per-location table (taker +20000, gated by AI flags +0x626c..+0x627c, not named).
- Enclave bonus: the location borders the taker and no gore was found. With no loser neighbors left, add 10; with one, add 5.
- Neighbor ratio, last: × (0.5 + 0.5 × T / (T + L)). T counts neighbors that belong to the taker or are already in the deal. L counts neighbors that stay with the current owner. A location mostly surrounded by the loser loses up to half its factor.

**Loser share** (`0x142c6e090`): with k loser locations already in the deal out of N, × N / (N - k) once k > N/2 (100 at k = N). The AI pushes toward full annexation once it holds over half.

**3. Selection** (`0x14804c4d0`, add test `0x148050650`, budget test `0x14804f040`):
- Sort all items by score, highest first; equal scores put the cheaper first.
- Go down the list. Add an item if its score is above 0, the deal stays at or under 100 warscore, and the deal cost stays at or under the budget.
- After each land item, the AI scores the rest again against the bigger deal and sorts again (`0x148050cf0`).
- Cost only limits; it never ranks. Any positive-score item that still fits goes in, even at × 0.005.
- `PEACE_KNAPSACK_EXTRAS` (0) extra passes each force one item in first; up to `PEACE_KNAPSACK_EXTRAS_MAX` (3) when the first pass finds nothing. The best total score wins.

**Cost of a location** (`0x142c66cd0` → `0x14289a4c0`):
- Cost = war goal `conquer_cost` (attacker or defender block of the war goal type) × war worth / (1 + efficiency), clamped to 0.1..99.
- A location the taker already owns costs its plain war worth.

**War worth** (`0x1426f8960`), the sum of:
- `WAR_WORTH_BASE` 2
- min(tax base × `_TAX_BASE_SCALE` 0.13, `_TAX_BASE_CAP` 6)
- min(population × `_POPULATION_SCALE` 0.02, `_POPULATION_CAP` 4)
- min(building levels × `_BUILDING_SCALE` 0.025, `_BUILDING_CAP` 10)
- `_PORT` 1 for a port
- `_COUNTRY_CAPITAL` 5 for the owner's capital, `_PROVINCE_CAPITAL` 1 for a province capital
- clamp((development − the taker's average development) × `_DEVELOPMENT_SCALE` 0.05, `_DEVELOPMENT_MIN` -1, `_DEVELOPMENT_MAX` 5)
- RGO size × `WAR_WORTH_DEVELOPMENT_RGO`. This define is engine-registered but absent from the vanilla file, so it is 0.
- Some locations are worth 0 (three location flags, not named).
- `WAR_WORTH_FORT_BASE` and `WAR_WORTH_FORT_LEVEL_SCALE` have no code readers.

**Efficiency** (`0x143172550`), a sum floored at -0.99:
- Revolt war: only `PEACE_COST_EFFICIENCY_FOR_REVOLT_WAR` (5); nothing else counts.
- Loser with no overlord (+0x3a00 = -1): + war worth / loser total war worth (`PEACE_COST_ON_SMALL_NATION`). Plus the size discount: clamp((loser total war worth − `PEACE_COST_SIZE_DISCOUNT_THRESHOLD` 100) × `_PER_UNIT` 0.001, 0, `_MAX` 0.5).
- Fort in the location, controlled by its owner: `_UNOCCUPIED_FORT` -0.15. If no siege was attempted, also `_FORT_NEVER_SIEGED` -0.18.
- Location culture = taker primary culture: `_FOR_SAME_CULTURE` +0.10. Location religion = taker religion: `_FOR_SAME_RELIGION` +0.10.
- (taker `power_projection` − loser `power_projection`) × `_FOR_POWER_PROJECTION_DIFFERENCE` 0.001, floored at -1.
- Loser is the taker's rival: `_VS_RIVAL` +0.33.
- Taker `global_war_score_efficiency` + location `local_war_score_efficiency`.
- Different religions: + taker `war_score_vs_other_religion_efficiency`.
- Taker `lack_of_control_impact_on_warscore` × (1 − location control).
- Loser is not the war target and not the target's overlord: `_FOR_NON_TARGET` -0.5.
- Taker is a defender of the war: `_FOR_DECISIVE_DEFENDER` +0.25.

**When the AI sends peace** (`0x147fad390`), checked for each AI and enemy:
- Cadence: the check runs when the day number matches a per-pair offset modulo `AI_PEACE_CHECK_DAYS` (90) OR modulo `AI_PEACE_CHECK_DAYS_HIGH_WARSCORE` (30). No warscore test gates the second one. 30 divides 90, so every AI checks every 30 days.
- Override: warscore at 100, the AI fully occupied, or some war-state flags. With an override, the two holds below do not apply.
- Hold 1: war enthusiasm (`0x142acee40`) over `PEACE_OFFER_ALLY_LEAVE_WAR_ENTHUSIASM` (0.25) and enemy occupation at or under `PEACE_OFFER_OCCUPATION_PERCENTAGE_THRESHOLD` (0.25): no offer.
- Hold 2: the war is younger than 60 months (`0x14251be60` counts months), the war goal has not hit `WARGOAL_MAX_TICKING_WAR_SCORE` (`0x142cc8770`), and enthusiasm is over `PEACE_OFFER_WAR_ENTHUSIASM_THRESHOLD` (0.6): no offer.
- Small deal: occupation is under 0.25 and the built deal costs under `PEACE_OFFER_WARSCORE_PERCENTAGE_THRESHOLD` (0.33) of warscore. Then the AI sends only when enthusiasm is at or under `PEACE_OFFER_WAR_ENTHUSIASM_STALE_WAR` (0.5). When required treaties are missing, it compares strengths × `PEACE_OFFER_MISSING_IMPORTANT_TREATIES_STRENGTH_COMPARISON_MULT` (0.1) instead.
- The CB trigger `ai_wait_with_sending_peace` (vanilla CB readme) also holds the offer until the war stalls.

**Ally shares** (`0x148051de0`). When the leader builds a deal for its side, it splits the budget:
- Fairness = clamp(`PEACE_OFFER_ALLY_DEFAULT_FAIRNESS` 0.40 + leader `peace_offer_fairness`, 0, 1).
- Promised allies first: each gets participation × `PEACE_DEAL_PROMISED_LAND_GUARANTEED_PARTICIPATION` (0.75) off the top. P is the sum of these; R = 1 − P.
- Weight of the leader: participation × `PEACE_DEAL_CONTRIBUTION_PARTICIPATION_FACTOR`.
- Weight of an ally: (`PEACE_DEAL_BASE_CONTRIBUTION` + participation × `_PARTICIPATION_FACTOR`) × (`_BASE_MODIFIER` 1 + side tax base share × `_TAX_BASE_FACTOR` 0.25 + ally `peace_offer_negotiation_power` × `_NEGOTIATION_POWER_FACTOR` 1 + opinion / `OPINION_MAX` × `_OPINION_FACTOR` 0.5).
- Each share = R × fairness × weight / total weight. The leader also gets R × (1 − fairness).
- A non-promised ally under `PEACE_OFFER_ALLY_NOT_ENOUGH_TO_CARE_THRESHOLD` (0.03) gets 0.

**Defines no code reads in 1.4.9** (only the define loader and the console dump touch them): `PEACE_CEDE_CITY_BASE_MULTIPLIER`, `PEACE_CEDE_PROVINCE_ALLY_DESIRE_BASE`, `IDEAL_WARSCORE_DIFFERENCE_THRESHOLD_TO_CONSIDER_PEACE`, `EXPECTED_WAR_SCORE_BASE`, `PEACE_OFFER_WAR_SCORE_THRESHOLD`, `PEACE_TREATY_PROVINCE_BONUS`, `PEACE_OFFER_SEND_PEACE_ENEMY_STRENGTH_FACTOR`, `PEACE_OFFER_ACCEPTANCE_THRESHOLD`, `PEACE_OFFER_TOO_MUCH_ALLY_WARSCORE_THRESHOLD`, `TRANSFER_OCCUPATION_*`, `WAR_WORTH_FORT_BASE`, `WAR_WORTH_FORT_LEVEL_SCALE`. Changing them does nothing.

**Why scattered deals still happen.** Selection fills leftover budget with whatever still fits, in score order. A non-bordering or gore location scores low but stays positive, so it goes in when nothing better fits. The levers:
- Make gore impossible, not just low: the CB's `ai_cede_location_desire` can subtract 1000 for locations that do not border the taker. Script sees current ownership only, so it also blocks chains of new land inside one deal.
- Set `AI_CONQUER_TREATY_DESIRE_POTENTIAL_BORDERGORE = 0`. Gore locations then score 0, and the AI never adds them. Any value above 0 only lowers them.
- Raise `AI_CONQUER_TREATY_DESIRE_ADJECENT` to widen the gap between bordering land (× value) and other land (× 1/value). Do not set it to 0: the code then uses a huge factor for non-bordering land.
- Lower `expected_warscore_modifier` or the budget defines so less budget is left over.
- Raise the war goal's `conquer_cost` so each location eats more budget. This also makes the deal smaller for players.
- The war goal's `allowed_locations` trigger makes a location an invalid demand for everyone, the AI included.
- Far land outside the war goal already scores 0. Lower `AI_CONQUER_DESIRE_DISTANCE_*` to apply that to nearer land.

## When the AI looks for a war of conquest (exe 1.4.10, static, 2026-12-19)

Keywords: AI war, expansion, aggressiveness_modifier, personality, conquest, months between wars, defines, exe trace
Related: [AI peace deals](#ai-peace-deals-exe-149-static-2026-12-06), [1. What the AI values, and what it is blind to](overview.md#1-what-the-ai-values-and-what-it-is-blind-to)

Function `0x147fc8320`. Each month the AI rolls once to look for conquest targets. No roll, no new conquest plan.

- Chance = `DEFAULT_CHANCE_OF_EXPANSION` (0.30) × (1 + `CHANCE_OF_EXPANSION_AGGRESSIVENESS_SCALE` (10) × `aggressiveness_modifier`) − `AI_WAR_EXHAUSTION_EXPANSION_PENALTY` (0.1) × war exhaustion.
- So at `aggressiveness_modifier` −0.1 the chance is 0, and below that it is negative. The vanilla personalities friendly (−0.1), cautious (−0.15), defensive (−0.2) and isolationist (−0.25) do not roll a conquest unless traits or other modifiers raise the sum.
- The chance is then divided by 1 to 3: a low country rank divides by more, the highest ranks by 1.
- With `aggressiveness_modifier` at 1 or below, unintegrated land lowers it: × (1 − unintegrated share × `AI_UNINTEGRATED_LAND_EXPANSION_PENALTY` × (1 + `unintegrated_land_expansion_penalty_modifier`)), once more than `AI_UNINTEGRATED_LAND_EXPANSION_PENALTY_MINIMUM` locations are unintegrated.
- A parliament in session multiplies it by `PARLIAMENT_IN_SESSION_EXPANSION_CHECK_MULTIPLIER` (5).
- The wait of `ai_months_between_wars` applies only when `aggressiveness_modifier` is 0 or below.
- MEASURED in a 500-year MnT run, 1737 to 1837: an average aggressive country declared 0.68 wars in those 100 years, about one war every 150 years. The others: expansionist 0.57, opportunistic 0.52, balanced 0.38, friendly 0.13, cautious 0.10 (one war in 1,000 years), defensive 0.09, isolationist 0.09.

## When the AI may start a second war (exe 1.4.10, static, with save checks, 2026-12-22)

Keywords: AI war, multiple wars, second war, at war, expansion plan, ExpandAgainstObjective, saving mode, SAFE_AMOUNT_OF_WAR_EXHAUSTION, exe trace
Related: When the AI looks for a war of conquest, How the AI scores a conquest target

- The AI does not start a war of conquest while it is in a normal war, whether it attacks or defends. No define changes this. DECODED: the check of a war plan (`0x147fda2f0`) reads the war list of the country (+0x3f7c, the same field as the `at_war` trigger) and ends the plan with status 0.
- A country whose wars all have one of two war flags (+0x70, +0x71) gets status 3 instead. INFERRED: the flags are civil war and revolt, and status 3 means that the plan waits.
- War exhaustion above `SAFE_AMOUNT_OF_WAR_EXHAUSTION` (5) also gives status 3.
- A country in high saving mode finds no new conquest targets. DECODED: `0x147fc8320` leaves at once when the budget mode is 2.
- MEASURED in five saves of two 500-year MnT runs (1587 to 1837): 41 running wars that are not revolts had 41 different attack leaders.
- `can_declare_war_on` is false while the declaring country has raised levies (vanilla rule, text `NO_WAR_WITH_LEVIES`). Script can test this with `has_raised_levies`. It also refuses for close rebels, a truce, an opinion that is too high, low stability, a shared side in another war, and rules of international organizations. DECODED: function `0x142bc0fd0` in 1.4.10; one country kind, value 3 at offset `0x33e8`, is exempt from the levies rule and was not identified. MEASURED in MnT, 1837 to 1842: 115 of 2,190 neighbors of countries at war passed the target checks, against 2,168 of 8,543 for countries at peace.
- So a second war needs script, such as a country interaction with `ai_will_do` that calls `declare_war_with_cb`.

## How the AI scores a conquest target (exe 1.4.10, static, 2026-12-20)

Keywords: AI war, conquest target, carefulness_modifier, win_war_chance_threshold, win_war_chance_lower_limit, aggressiveness_modifier, DEFAULT_AGGRESSIVENESS, POWER_BALANCE_AGGRESSIVENESS_FACTOR, exe trace
Related: When the AI looks for a war of conquest

Function `0x147fcdc60`. It is the only code that reads `carefulness_modifier`.

- Gate: the target scores 0 when the AI's win chance against it is below the larger of `win_war_chance_lower_limit` and `win_war_chance_threshold`. Base values are 0.5 and 0.6, so a target needs a win chance of 60%.
- Personalities and traits add to the threshold: balanced +0.05, defensive +0.075, cautious and isolationist +0.15, the careful ruler trait +0.05. A cautious AI needs 75%.
- Score factor = (1 + `aggressiveness_modifier`) × (`DEFAULT_AGGRESSIVENESS` (-1.05) × (1 + carefulness) + `POWER_BALANCE_AGGRESSIVENESS_FACTOR` (20) × (min(win chance, 0.75) − 0.45) / (1 + carefulness)).
- Carefulness makes the negative part larger and the win-chance part smaller. The factor turns positive above a win chance of 50% at carefulness 0, and above 54% at 0.3. Both are below the 60% gate, so carefulness lowers the score of a valid target but does not decide which targets are valid.
- Example at a 70% win chance: the bracket is 3.95 at carefulness 0 and 2.48 at 0.3.
- At `aggressiveness_modifier` -1 or below the factor is 0 or negative, so no target scores.
- UNVERIFIED: the -1.05 value is `DEFAULT_AGGRESSIVENESS`, matched by its place in the define table between `AI_USE_CONQUER_CB_FACTOR` and `POWER_BALANCE_AGGRESSIVENESS_FACTOR`.

## How the AI picks conquest targets and judges its win chance (exe 1.4.10, static, 2026-12-20)

Keywords: AI war, conquest target, win chance, WAR_WIN_CHANCE_SENSITIVITY, WAR_BALANCE, AI_NUM_EXPANSION_TARGETS, EXPANSION_TARGET_SCORE_NEEDED_TO_PICK, SAFE_AMOUNT_OF_ANTAGONISM, POTENTIAL_COALITION_MAX_SAFE_RELATIVE_STRENGTH, alliances, exe trace
Related: When the AI looks for a war of conquest, How the AI scores a conquest target

After a successful monthly roll, function `0x147fc8320` builds a list of candidate countries and ranks them by conquest desire. Conquest desire is stored per country in the save as `ai_conquer_desires`.

- Only the top `AI_NUM_EXPANSION_TARGETS` (20) candidates get the full score in `0x147fcdc60`. A candidate with a score above `EXPANSION_TARGET_SCORE_NEEDED_TO_PICK` (20) becomes a target. A valid 21st candidate is never checked.
- Coalition gate: the AI adds up the strength of every country whose antagonism toward it is above `SAFE_AMOUNT_OF_ANTAGONISM` (30). If that sum is more than `POTENTIAL_COALITION_MAX_SAFE_RELATIVE_STRENGTH` (0.75) × its own strength, it trims its target list, and it stops if nothing is left. Which targets it trims is not traced.
- Once a target is chosen, the AI waits up to `MONTHS_TO_WAIT_FOR_CASUS_BELLI` (24) months for a casus belli.

Win chance, function `0x147ff8b00`:

- The AI builds a test war against the target with the same code that a real declaration uses (`0x142bfc480`). Each ally on either side is added if it would accept the call to arms (`0x142c00280`). Members that join without a call are always added. Each one counts at full strength. No code reads `WAR_PLANNER_CAN_CALL_DEFENDER_FACTOR` or `WAR_PLANNER_CAN_CALL_ATTACKER_FACTOR` except the define loader.
- Strength of one country (`0x1427b8610`) = (manpower × `WAR_BALANCE_MANPOWER_IMPORTANCE` 0.5 + tax base × `WAR_BALANCE_TAXBASE_IMPORTANCE` 0.05 + regulars × `WAR_BALANCE_REGULARS_IMPORTANCE` 3 + levies × `WAR_BALANCE_LEVIES_IMPORTANCE` 1) × (1 + `land_morale_modifier`) × (1 + `discipline`). Subjects add their own strength. The army part alone (regulars and levies) is a second figure.
- Win chance = 1 / (1 + e^(−`WAR_WIN_CHANCE_SENSITIVITY` (8) × (us − them) / (us + them))). The AI computes this for the total figure and for the army figure, and keeps the lower one.
- Script can rebuild the total figure of this formula: the triggers `offensive_alliance_strength` (`0x141b2c370`), `defensive_alliance_strength` and `country_strength` (`0x141b2c870`) call the same strength function (`0x1427b7830`) and return the total, not the army part. They count every ally that can be called in, without the check that the ally accepts.
- So a 60% win chance needs about 11% more strength than the other side, 65% needs 17% more and 75% needs 32% more.
- A third ratio, from naval strength, is also returned. If the AI has under half of the naval strength, a target must border the AI or one of its subjects, or the score is 0. A bordering target gets × `AI_BORDERING_CONQUEST_FACTOR` (5).
- Other score factors: × `AI_USE_CONQUER_CB_FACTOR` (25) with a casus belli; × `ALLIANCE_CONQUEST_FACTOR` (0) for an ally; × `GUARANTEEING_CONQUEST_FACTOR` (0) for a country it guarantees; × `ROYAL_MARRIAGE_CONQUEST_FACTOR` (0.1); × `RIVAL_CONQUEST_FACTOR` (1.25); × (1 − opinion × `EXPANSION_SCORE_OPINION_FACTOR`); × `AI_VERY_SMALL_TARGET_MULTIPLIER` (0.33) for a target under 5% of the AI's tax base.
- MEASURED in the 1837 save of a 500-year MnT run (balance3-500y): most AI countries had a conquest desire of 20 or more for some country, but only 155 of 799 had any expansion target. By personality: opportunistic 27%, aggressive 25%, balanced and expansionist 20%, friendly 10%, defensive 8%, isolationist 4%, cautious 3%.

## When the AI annexes a subject (exe 1.4.10, static, with save checks, 2026-12-19)

Keywords: AI annexation, integrate subject, vassal, fiefdom, border control, AI_ANNEX_SUBJECT_BORDERING_CONTROL_NEEDED, consolidation, defines, exe trace
Related: When the AI looks for a war of conquest

- The AI diplomacy function (`0x147fddab0`) starts an annexation only while fewer than two run, unless the subject is on the AI's wanted list.
- The "want" check (`0x147fb3f40`) comes first. It passes at once with modifier `ai_force_annexation_modifier` above 0 and the subject in range or bordering.
- Otherwise the straight distance between the capitals must be below `AI_CONQUER_DESIRE_DISTANCE_BASE` + the per-age define × age + the per-size define × overlord locations.
- A subject that touches the overlord then needs one neighboring overlord location with control of at least `AI_ANNEX_SUBJECT_BORDERING_CONTROL_NEEDED` (0.35).
- A subject that does not touch the overlord needs ports on both sides and a path within `AI_ANNEX_SUBJECT_DISTANCE_THRESHOLD` (50) to an overlord location with that control.
- After the want check come the normal action rules (minimum years, loyalty, war, civil war). With opinion below `annexation_min_opinion`, the AI improves relations instead.
- MEASURED in MnT saves of 1587 and 1837: of 69 touching subjects with border control of 0.35 or more, 24 were being annexed. Of 365 touching subjects below 0.35, one was.

## When the AI releases its own land as a subject (exe 1.4.10, static, with save checks, 2026-12-19)

Keywords: AI release subject, new vassal, unintegrated provinces, cabinet, AI_MAX_PROVINCES_TO_INTEGRATE_PER_CABINET_MEMBER, annex and release cycle, defines, exe trace
Related: When the AI annexes a subject

- The AI release function (`0x147fb0160`) has two routes. The first one counts the unintegrated provinces of the country and subtracts cabinet size × `AI_MAX_PROVINCES_TO_INTEGRATE_PER_CABINET_MEMBER` (4).
- First route, over that limit: it looks for areas where the country owns at least `AI_RELEASE_SUBJECT_AREA_MINIMUM_SIZE` (6) locations and releases a subject there.
- Second route, at or under the limit: it chooses one random area where the country owns land. It needs the same 6 locations there, unless one of its subjects has its capital in the area.
- The second route releases land in that area that is not a core, not integrated, and at least `AI_ANNEX_SUBJECT_DISTANCE_THRESHOLD` (50) away from the other land of the country.
- A country that is itself a subject never releases land this way. Neither does a country with `ai_force_annexation_modifier` above 0.
- Only this function reads the first two defines. A very high per-cabinet value turns off the first route only: in 10-year tests from 1437, it cut releases from 19 to 10.
- The search skips land that is a core of the country or is integrated. When a country annexes a subject, the cores and integrated land of the subject arrive as integrated, so that land does not count toward the limit.
- MEASURED in a 500-year MnT run: of 382 peaceful annexations of a vassal or fiefdom, 17 had land given out again as a vassal or fiefdom within 10 years. The same country came back in 4.

## ai_force_annexation_modifier (exe 1.4.10, static, with test runs, 2026-12-19)

Keywords: ai_force_annexation_modifier, ai_force_annexation, forced annexation, is_great_power, is_regional_power, consolidation, vassal, release subject, subjugation, exe trace
Related: When the AI annexes a subject; When the AI releases its own land as a subject

- A numeric country modifier that only AI code reads. Sources add up, and the code only tests for a total above 0, so the size has no effect.
- It stops the AI release function.
- It makes the AI want every subject that borders it or is in range, with no need for border control.
- In the AI function that finds countries to subjugate by diplomacy (`0x147fd00d0`), it skips the monthly roll of `AI_SUBJUGATION_OBJECTIVE_MONTHLY_CHANCE` (0.083). It also limits the targets to countries that pass the annexation want check.
- `AI_SUBJUGATION_OBJECTIVE_MAX_ALLOWED` (2) still applies. The normal annexation rules (years, loyalty, opinion, war) also still apply.
- Vanilla gives it to the Ottomans through the static modifier `ai_force_annexation`, together with `aggressiveness_modifier = 2.5`.
- The engine applies the static modifiers `is_great_power` and `is_regional_power` by itself, so an `INJECT:` there gives it to those ranks only.
- MEASURED, 10 years from 1437, every AI country has it: 117 peaceful annexations and 3 releases, against 21 and 19 without it. Conquest did not change (166 and 164).
- MEASURED, 100 years from 1637, great and regional powers have it: 949 countries, against 1056 without it. Vassals and fiefdoms: 278, against 396. Detached pieces of land: 362, against 327.
- MEASURED in the same run: 2 of 162 annexed subjects had land given out again within 10 years, so it causes no cycle of annexation and release.

## Which country evaluates a relation's wants_to_keep (test runs, 2026-12-21)

Keywords: scripted relation, wants_to_keep, wants_to_give, scope:actor, scope:recipient, alliance, break alliance, conquer_desire, RECIPIENTS_DESIRES_ACTORS_LOCATIONS, ACTOR_DESIRES_RECIPIENTS_LOCATIONS
Related: How the AI picks conquest targets and judges its win chance

- In `wants_to_keep`, `scope:actor` is the AI country that decides whether to keep the relation. `scope:recipient` is its partner. This is the reverse of `wants_to_give`, where `scope:recipient` decides.
- MEASURED: 12 AI countries with one ally each got a variable. A test line added -100000 to `wants_to_keep` when `scope:actor` had the variable, and +100000 when `scope:recipient` had it. In 6 months, 9 of the 12 alliances ended, and the country with the variable broke each one.
- In `cancel_effect`, `scope:actor` is the country that breaks the relation.
- So a line such as `"scope:actor.conquer_desire(scope:recipient)"` in `wants_to_keep` is the deciding country's own wish for its partner's land. Its matching label is `ACTOR_DESIRES_RECIPIENTS_LOCATIONS`. Vanilla defines that key but uses it nowhere.
