# Government, Estates, Control and Unrest

## Cabinet Actions

Keywords: cabinet actions, control, government, player knowledge
Related: [Proximity and Roads](map-and-setup.md#proximity-and-roads)

Source: `game/in_game/common/cabinet_actions/*.txt` (field reference in `readme.txt` there). Vanilla UI name: Cabinet Action. Use this name. Do not call them seats, director tasks or councillor actions.

### General rules (files)

- Each cabinet member can run one Cabinet Action at a time.
- `potential` decides if the action exists for the country at all (research, government, modifiers). `allow` decides if it can start now. A mod list should hide an action whose `potential` fails.
- `allow_multiple = yes` lets more than one member run the action, each on a different target.
- `ability` (adm, dip, mil) is the stat the action uses. Modifiers scale by `1 + (effective ability + cabinet efficiency) * CABINET_ACTION_SKILL_MODIFIER` (0.005).
- `is_finished` ends the action by itself. Actions with no `is_finished` run until a player removes them.
- `years`, `months`, `days` give a build-up time. Modifiers scale with the part of the time done.
- `location_modifier`, `province_modifier`, `country_modifier` apply only while the action runs.
- `forbid_for_automation = yes` stops the vanilla cabinet automation from using the action (example: `change_societal_values`).
- To disable a vanilla action with `REPLACE`/`TRY_REPLACE`, set `potential` and `allow` to `always = no`, but keep every `select_trigger` block. The cabinet action scorer still runs for the disabled action. If the override drops the `select_trigger` blocks, the target count no longer matches and the engine logs `Important assertion failed: (Params.GetTargetSize() == Candidate._pAction->GetInteractionTargetChooser().GetSize())` once per process, on day 1. The check is in the cabinet action scorer at `0x147f47460` (1.4.9). MnT fixed this for `integrate_province` and `integrate_area` in commit a4fb6da5.

### Per action (files)

| Action key | Ability | Multi | Target | Effect while it runs | Ends by itself when |
|---|---|---|---|---|---|
| `increase_control_province` | adm | no | province, control < 95% | +10% max control, +1% monthly control | never |
| `increase_control_area` | adm | no | area, control < 95% | +15% max control, +0.5% monthly control | never |
| `send_secret_royal_inspectors` | adm | no | province, a location < 95% control | +30% max control, +2% monthly control, -0.05 unrest | never |
| `integrate_province` | mil | yes | province with a `conquered` location | integration speed +100% | every location is integrated, core or colonized |
| `integrate_area` | mil | yes | area with a `conquered` location | integration speed +100% | no owned location is conquered or colonized |
| `promote_culture` | dip | yes | a culture, then a province | assimilation base rate +40, -15% migration attraction | target culture is 100% (95% with tribesmen) |
| `assimilate_area` | dip | no | a culture, then an area | assimilation base rate +20, -20% migration attraction | never |
| `promote_religion` | mil | yes | a religion, then a province | conversion | target religion is 100% (95% with tribesmen) |
| `encourage_migration` | adm | no | a location | +1 migration attraction there, +50% migration speed | never |
| `direct_domestic_migration` | adm | no | source province, destination province | a migration flow | source has a location under 1 pop |
| `develop_province` | adm | yes | province | +0.0025 monthly development per location | never |
| `pacify_population` | mil | yes | province, satisfaction < 70% | -0.2 unrest, pops join rebels less | never |
| `rebel_crackdown` | mil | yes | a rebel group | -0.25% rebel monthly progress | never |
| `recovery_effort` | dip | yes | province with negative prosperity | devastation recovery, pop growth | every location has prosperity >= 0 |
| `study_institutions` | adm | no | fully cored province that can spawn an institution | +50% institution growth | the province cannot spawn one |
| `expel_people` | mil | no | province | -200% migration attraction, peasants and laborers may leave | never |
| `pop_promote_action` | adm | no | province | pop promotion speed | never |
| `settle_tribesmen` | mil | yes | province with tribesmen | tribal promotion +500% | no tribesmen left |
| `stabilize_country` | mil | no | none | stability investment | never |
| `reduce_inflation` | adm | no | none | -0.025% monthly inflation | never |
| `reduce_war_exhaustion` | dip | no | none, needs war exhaustion > 0 | -0.05 monthly war exhaustion | war exhaustion is 0 |
| `strengthen_government` | mil | no | none | +0.1 monthly legitimacy (or the government's equivalent) | never |
| `diplomatic_endeavors` | dip | no | none | diplomatic reputation, +25% relation gain | never |
| `counter_espionage_action` | dip | no | none | +50% counter espionage | never |
| `alleviate_concerns` | dip | no | none, needs timed antagonism | antagonism decays faster | no timed antagonism left |
| `appease_estate` | dip | no | an estate below 50% satisfaction | estate satisfaction | never |
| `increase_bureaucratic_entrenchment` | adm | no | none | entrenchment speed | never |
| `bolster_bureaucratic_efficiency` | adm | no | none | -5% bureaucracy upkeep | never |
| `merge_culture_group` | adm | no | a culture group, 10 years | centralization | merges at 100% |
| `form_new_culture` | adm | no | none, 10 years | innovative drift | forms the culture at 100% |
| `change_societal_values` | dip | no | a societal value | moves the value | never; vanilla automation does not use it |

Gates worth knowing:
- `integrate_province` exists only before the `integrate_area_advance` research. After it, `integrate_area` replaces it.
- `send_secret_royal_inspectors` replaces both Increase Control actions when the country has `can_send_royal_inspectors`.
- `assimilate_area` needs the `allow_cabinet_assimilate_area` modifier.
- Country-specific actions (Russian prikazy, Prussia, Oman, China and others) exist in the same folder.

### Control (files)

- Location control is `local_control` (0 to 1). Each location has a max control.
- `local_monthly_control` / `global_monthly_control` raise control each month toward the max.
- `local_monthly_control_decline` / `global_monthly_control_decline` lower it. The country base is 0.005 per month (`auto_modifiers/country.txt`). Some advances and laws reduce it.
- Cabinet efficiency is the `country_cabinet_efficiency` and `character_cabinet_efficiency` modifiers.
- Wealth: `location_potential_tax_base` is all the money a location produces ("Location Wealth" map mode). `location_tax_base` is the part we collect. Control scales potential into actual tax base. `province_tax_base` sums it per province. The Increase Control target list sorts by `province_uncontrolled_wealth`.

### Player knowledge

**Control** *(user)*
- Control changes through the monthly control modifier. The max control bonus from Increase Control is temporary: it lasts only while the cabinet member is assigned.
- Cabinet efficiency (a modifier) scales the action's effects.
- Control always trends toward max control. When the member leaves, the location is above its normal max, so control declines back toward it (country base decline: 0.005 per month).
- Cabinet Director rotation: the member moves to the next province when control reaches the raised max (with the action's bonus). The user chose this over the normal max, accepting the later decline.
- A good measure of gain: potential tax base times the control gap. The gap is the max control with the action minus current control.

**Integration** *(user)*
- Integration moves a location from 0 to 100. From 0 to 99.99 the location is conquered. At 100 it is integrated.
- A location becomes a core when more than 50% of its population is of a primary or accepted culture. So assimilation, not integration, makes the last step to core.
- Integrate Province and Integrate Area follow the same rules. Integrate Area replaces the province version after a research advance.

**Assimilation** *(user)*
- Promote Culture (province) and Assimilate Area (area) are the two culture conversion actions. Both follow the same rules; the area one is a derivative.
- `local_pop_assimilation_speed` is a flat base rate, not a percent modifier *(user)*. Promote Culture's 0.04 is a base rate of 40; Assimilate Area's 0.02 is 20. Cabinet efficiency scales both.

**Timed actions** *(user)*
- A timed action (10-year Merge Culture Group and others) is most likely cancelled if its member leaves. So a higher priority must not take its member.

**What players want** *(user)*
- Most actions matter. Players want set-and-forget cycles, for example:
  - Recovery Effort on every province with devastation, moving on until none is left.
  - Increase Control cycling across provinces to keep all of them as high as possible.
  - Integration of every province, moving to the next when one finishes. Useful preferences: highest tax base, or provinces that border our core territory.
- Stability, Strengthen Government, War Exhaustion and religious influence actions need thresholds and priorities.
- Hide actions that do not exist for the country. Give a toggle to show them. A hidden action keeps its place in the player's order.

### Open questions

1. Religious influence: `support_patriarchate` (Orthodox, +0.1 monthly religious influence) is the only generic one. `bolshogo_dvortsa` is a Russian prikaz. Is there another the user means?

## Estate spending (engine, 1.4.9)

Keywords: estate gold, estate spending, estate construction, estate economy, exe trace
Related: [Estate buildings](#estate-buildings), [Estate shares in a location](#estate-shares-in-a-location), [Estates](#estates), [More Estate Facts](#more-estate-facts), [Unrest (exe trace, 1.4.9, 2026-11-28)](#unrest-exe-trace-149-2026-11-28), [pop_types power_per_pop Takes Only a Number](pops.md#pop_types-power_per_pop-takes-only-a-number)

Read from the exe 2026-11-24 (static, not checked live). Estate struct: +0x90 gold, +0x98 monthly balance (save key `balance`), +0xa0 this month's income before tax, +0x130 last month's income before tax (`GetLastMonthsIncomeBeforeTax`), +0x168 last month's tax, +0x170 last month's expense, +0x1f0 target kind (0 none, 1 building, 2 road, 3 RGO level, 4 private regiment; save key `next_spend`).

- Target choice: FUN_142fcd4c0 (estate monthly update, from FUN_14305c7f0). It runs only while the estate has no target. A random roll decides each month whether it looks for one.
- Spend: FUN_14305d090. With a target, the estate spends only when all of these are true:
  - balance > 0;
  - gold > 12 x monthly income before tax x (1 - `estate_enrichment`) (FUN_14274fe00), or gold >= 100 x `country_economical_base` (FUN_142fcd190: comparative wealth = gold / economical base x `COMPARATIVE_WEALTH_POWER_FACTOR`, at `COMPARATIVE_WEALTH_POWER_CAP`);
  - gold > target gold price x `ESTATE_MAX_PRICE_MULTIPLIER` (FUN_142fccd90). The estate then pays that amount at once (FUN_1425a1d90 for buildings). MnT sets the multiplier to 1 (vanilla 4).
  - A target that is no longer valid is cleared (state 0).
- Lending (FUN_142fcd4c0, every month): when balance > 0 and gold > 20 x balance (or the wealth cap above), the estate moves gold into a country pool at country +0x4540, up to (100 x economical base + 1000) x (1 + `total_loan_capacity_modifier`). Per month it moves balance x 0.5 with no target, x 1.0 when it can afford its target, x 0.25 when it cannot.
- MnT save 1352-04 (wealth branch, yearly census): 7,310 estates with gold. Median gold 108 (p25 91, p75 111): the savings goal floor. 2,822 had a building target. Of those, 1,135 failed balance > 0 and 346 failed the reserve. 1,341 passed both and still waited, so the price blocked them: estates with up to 174-199 gold were still waiting for local_shrine, local_estates, noble_courts.
- Building choice (FUN_142fcd4c0, read from the exe 2026-11-26, static):
  1. First, a 33% roll for an RGO level target (state 3). The building search runs only when that roll fails.
  2. The engine makes a list of building types for the estate type. A type stays in the list when the country has its unlock, and it passes two flag checks on the estate.
  3. The engine picks one type from the list at random, with equal weight. There is no score, and `ai_construct_weight` is not read here.
  4. For that type, it checks each candidate location: the country can build it (potential, allow, level < `max_levels`, FUN_1425f3930), `ESTATE_BUILD_MAX_CONTROL_THRESHOLD`, and local control >= 0.2.
  5. When no location passes, the engine removes the type and picks again. The first type with a valid location becomes the target.
  6. Location score: control / (1 + a location count at +0xa94) x a location value, plus a random number from 0 to max(10, score / 4). The highest score wins. The location value is not decoded.
  - Consequence: eligibility is the only lever on the type. Each type that fails `allow` or `max_levels` everywhere moves its share to the others.
- Default building price (FUN_144a1c6c0, building_type.cpp, at load): a building with no `price` and an `estate` gets `small_estate_building` (vanilla 200 gold, the same in every age). Other buildings with no `price` get `p_building_<age>` or, with the expensive flag (+0xdd5), `p_expensive_building_<age>`, from the building's age or the first age. The 1352 save agrees: no estate with gold over 200 was still waiting on price alone. RGO levels cost `expand_rgo_*` (100), roads `build_*_road` (10 to 50).

## Estate buildings

Keywords: estate buildings, ownership, construct_estate_building
Related: [Building Prices, Prices, and Goods Demands](economy.md#building-prices-prices-and-goods-demands), [Prices, Demand and Markets](economy.md#prices-demand-and-markets), [Markets and trade](economy.md#markets-and-trade), [Buildings](economy.md#buildings), [Production Methods](economy.md#production-methods), [Building obsolete](economy.md#building-obsolete), [AI building choice](../ai/building-choice.md#ai-building-choice), [Estate spending (engine, 1.4.9)](#estate-spending-engine-149), [Estate shares in a location](#estate-shares-in-a-location), [Estates](#estates), [More Estate Facts](#more-estate-facts), [Unrest (exe trace, 1.4.9, 2026-11-28)](#unrest-exe-trace-149-2026-11-28), [pop_types power_per_pop Takes Only a Number](pops.md#pop_types-power_per_pop-takes-only-a-number)

- A building is an estate building only when its building type is an estate building. Who pays for it does not change this. (The user, repeated many times; recorded 2026-11-29.)
- `construct_estate_building` makes the estate pay for the construction. It does not make the building estate-owned. A built non-estate building has no estate owner and no `estate_type`.
- The MnT tags `mnt_wealth_<estate>_estate_construction_allowed` only let the wealth system fund a building from estate wealth. They do not make it an estate building.

## Estate shares in a location

Keywords: estate share, wealth, tax, power, enfranchisement
Related: [Estate spending (engine, 1.4.9)](#estate-spending-engine-149), [Estate buildings](#estate-buildings), [Estates](#estates), [More Estate Facts](#more-estate-facts), [Unrest (exe trace, 1.4.9, 2026-11-28)](#unrest-exe-trace-149-2026-11-28), [pop_types power_per_pop Takes Only a Number](pops.md#pop_types-power_per_pop-takes-only-a-number)

- Wealth share (vanilla text, 1.4.9): the location's wealth goes to each estate by its pops times the estate's `tax_per_pop`. Peasant enfranchisement sets the part of the peasant estate's share that it keeps. The nobles get the rest. Enfranchisement does not touch political power.
  - Checked against the MnT save run5_1837 (2026-12-03): the save's `estate_possible_tax` split matches pops x `tax_per_pop` (clergy: median ratio 1.000, 90% of locations within 2%). Local estate power does not change the tax split.
- Local estate power (`local_estate_power`, read from the exe 1.4.9, same code in 1.4.10, checked in a live 1.4.10 game, 2026-12-17): raw power x (1 + `base_<estate>_estate_power_modifier`) x (1 + local part + country part). Each product is cut to five decimals and cannot go below 0.
  - Raw power is the sum over the estate's pops of pop size times the pop type's `power_per_pop`. The engine keeps it per location and estate, but no trigger reads it.
  - The local part is `local_<estate>_estate_power`.
  - The country part is the same in every location of the country: `global_<estate>_estate_power`, plus the terms for estate wealth, culture status, religious tolerance, unit commands and cabinet seats. Script cannot read this sum.
- Relative estate power (`local_relative_estate_power`): the estate's local estate power divided by the sum of it over all estate types in the location.
  - The engine caches the local and country parts and does not refresh them when a modifier changes. So `modifier:local_<estate>_estate_power` can differ from the value inside `local_estate_power`.
- Do not calculate raw power back from `local_estate_power`. Tested in 1,509 locations: at game start the result was right to about 0.00001, apart from three locations with a stale cache. After 35 days it was wrong by up to 32% for the nobles and 232% for the peasants, because of the cache. Count raw power from `num_pop_type` or from the pops.
- MnT splits its location wealth pool by relative estate power, then moves power between the nobles and the peasants and dhimmi by enfranchisement (`mnt_wealth_cache_apply_enfranchisement`).

## Unrest (exe trace, 1.4.9, 2026-11-28)

Keywords: unrest, satisfaction, rebellion, exe trace
Related: [Estate spending (engine, 1.4.9)](#estate-spending-engine-149), [Estate buildings](#estate-buildings), [Estate shares in a location](#estate-shares-in-a-location), [Estates](#estates), [More Estate Facts](#more-estate-facts), [Separatism (exe trace, 1.4.9, 2026-12-21)](#separatism-exe-trace-149-2026-12-21), [pop_types power_per_pop Takes Only a Number](pops.md#pop_types-power_per_pop-takes-only-a-number)

- Unrest is not a stored value. `local_unrest` and `local_<estate>_estate_unrest` are plain modifiers with no cap, floor or decay.
- The engine subtracts unrest one for one from pop target satisfaction. 0.05 unrest gives -5 points. Negative unrest raises satisfaction.
- `local_unrest` hits every pop in the location. `local_<estate>_estate_unrest` hits only that estate's pops there.
- Each month pop satisfaction is set to the target, clamped to 0..1. It does not move toward the target gradually.
- Low satisfaction does not raise unrest. No feedback loop exists between them.
- Pops join rebels below the join threshold (0.20 at 0 stability, 0.30 at -100, 0.10 at +100) and leave above the leave threshold (0.35 at 0 stability).
- Low average location satisfaction lowers prosperity and max control through the vanilla static modifier `average_satisfaction_inverted`.
- No engine code reads unrest for control, tax, production, migration or estate power. Its only effects go through satisfaction, fort loyalty on rebel spawn, and the AI.
- An unrest of u equals a goods access loss of 2u in the lack-of-goods penalty (-0.5 x (1 - access)).

## Separatism (exe trace, 1.4.9, 2026-12-21)

Keywords: separatism, local_separatism, global_separatism, satisfaction, integration, cores, location rank
Related: [Unrest (exe trace, 1.4.9, 2026-11-28)](#unrest-exe-trace-149-2026-11-28)

- Separatism is not a stored value. The engine adds `local_separatism` and `global_separatism` into one total.
- The engine subtracts the total one for one from pop target satisfaction, like unrest. 0.25 separatism gives -25 points.
- The engine floors the total at 0. Negative separatism cancels positive separatism but never raises satisfaction.
- Separatism hits only pops whose culture is not the owner's primary culture. Accepted and tolerated culture pops still take it.
- Separatism applies only when at least one country holds a core on the location. With no cores there, the modifier does nothing.
- Separatism does not apply when the owner's integration level for the location is core.
- The magnitude comes only from modifiers. In vanilla the main sources are `integration_conquered` (0.5) and `integration_integrated` (0.1).
- A town or city cannot be downgraded in rank while the separatism total is above 0, unless the owner's integration level there is core. This check ignores pop culture and cores.
- No engine code reads separatism for control, rebels, fort loyalty or the AI. The rebel tooltip lists it only as a satisfaction cause.
- Compared with unrest: unrest hits every pop, needs no cores, can go negative to raise satisfaction, and also feeds fort loyalty and the AI.

## Estates

Keywords: estates, iterators, estate power
Related: [Estate spending (engine, 1.4.9)](#estate-spending-engine-149), [Estate buildings](#estate-buildings), [Estate shares in a location](#estate-shares-in-a-location), [More Estate Facts](#more-estate-facts), [Unrest (exe trace, 1.4.9, 2026-11-28)](#unrest-exe-trace-149-2026-11-28), [pop_types power_per_pop Takes Only a Number](pops.md#pop_types-power_per_pop-takes-only-a-number), [Triggers, Iterators and Loops](../script/language.md#triggers-iterators-and-loops)

`every_active_estate` is scopeless and iterates every estate in the game. `every_estate` is country-scoped. Inside `every_active_estate` the link `estate_type = { ... }` is invalid and the block silently does nothing; compare or save the estate through the country's `every_estate` instead, or key on the estate type scopes directly.

`local_relative_estate_power(<estate_type>)` reads zero for every estate in a location on the tick it changes owner, and for a few hundred locations it reads zero all the time. When the total is above zero, the values across a location's estates sum to one, apart from rounding (read from the exe, 2026-12-17; an earlier note said they do not). Anything that uses these as weights must scale them to add up to one itself and fall back to something else when they are all zero.

## More Estate Facts

Keywords: estate power, relative power, tax base, tax weight, estate gold, privileges, AI, complacency
Related: [Estate spending (engine, 1.4.9)](#estate-spending-engine-149), [Estate buildings](#estate-buildings), [Estate shares in a location](#estate-shares-in-a-location), [Estates](#estates), [Unrest (exe trace, 1.4.9, 2026-11-28)](#unrest-exe-trace-149-2026-11-28), [pop_types power_per_pop Takes Only a Number](pops.md#pop_types-power_per_pop-takes-only-a-number)

- `local_estate_power` uses each estate's `power_per_pop` (political weight), but tax shares use `tax_per_pop`. These are different numbers: vanilla nobles have 25 and 100, clergy 10 and 25, burghers 2 and 20, peasants 0.025 and 1. So tax shares cannot be derived from estate power.
- `local_relative_estate_power(estate_type:X)` is the estate's share of local power. It leaves out the crown, so the other estates sum to 1. Use it directly as the share; summing and dividing by the total does nothing.
- `estate_tax_base` is the gold an estate earns after control loss. `tax_weight` x pops is a weight before control, with no control factor. To compare the gold estates actually earn, use `estate_tax_base`. To rebuild the engine's income split before control, use `tax_weight` x pops. Neither stands in for the other.
- A country can have estates that a location lacks, but a location never has an estate its country lacks. A location's estates are always a subset of its country's estates.
- `add_gold_to_estate` takes its value as written: a positive value credits the estate, and a negative value debits it *(user)* (2026-07-10). A 1.2 bug inverted it, but that bug is fixed. So an old `multiply = -1` workaround now flips the flow: in one mod, wages meant for estates were taken from them.
- Estate privileges take an undocumented `ai_weight`, a script value that vanilla `dhimmi_estate.txt` uses *(user)*. A negative value stops the AI from granting the privilege, but it never makes the AI revoke one it already has. For revocation, use the AI-only modifier `revoke_privileges_importance_modifier`.
- `every_estate` > `every_building_owned_by_estate` gives the buildings an estate owns. The engine tracks estate ownership itself, so a mod needs no map of its own for it.
- Complacency is a 0 to 100 engine value (`add_complacency`, `set_complacency`). `complacency_percentage` reads it as a fraction: vanilla `decline_of_empire` starts at `complacency_percentage >= 0.75`.
- Static modifier `relative_subject_power` (exe trace, 1.4.9, same code in 1.4.10, not checked in a live game): the engine scales the block by the sum over subjects of economical base × -`strength_vs_overlord` of the subject type, divided by the overlord's economical base, capped at 1. A type without `strength_vs_overlord` uses `NDiplomacy.SUBJECTS_STRENGTH_SCALE` (-2). At -1, subjects worth 100% of the overlord's base give the full modifier. A country with no subjects gets 0. An overlord with subjects and a base of 0 or less gets 1.

## Government reform phase-in (tested 1.4.9, 2026-12-12)

Keywords: government reform, years, country_modifier, phase-in, modifier strength
Related: [Estates](#estates), [More Estate Facts](#more-estate-facts)

- A reform's `country_modifier` does not apply in full at once. It grows over the reform's `years` value. With `years = 2`, `agricultural_cultivation` gave 10% of its values two days into a new game, 42% in another country one year in, and full values after two years.
- Every line of the reform scales by the same share, so a test of a reform modifier must read it after `years` have passed, or compare it to another line of the same reform.
