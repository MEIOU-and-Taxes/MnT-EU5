# Pops

## Pop caps, promotion and demotion (exe 1.4.9 and game, 2026-12-04)

Keywords: pop cap, promotion, demotion, desired pop, employment, exe trace
Related: [Pop growth (exe 1.4.9, static, 2026-12-06)](#pop-growth-exe-149-static-2026-12-06), [Pop promotion (exe 1.4.9, static, 2026-12-06)](#pop-promotion-exe-149-static-2026-12-06), [Pop migration (exe 1.4.9, static, 2026-12-06)](#pop-migration-exe-149-static-2026-12-06), [Modifiers That Scale for Free](../script/modifiers.md#modifiers-that-scale-for-free)

Decoded in the monthly location pass `0x143395e70`. Checked on Florence in the v0.3.0 fix run, April 1595.

**The cap**
- Each pop type with `has_cap = yes` (nobles, clergy, burghers, laborers in MnT) has a cap per location. `[Location.GetPopCap(GetPopTypeByName('burghers'))]` reads it in script text; `GetPopCapTooltip` lists the sources.
- Every level of a building whose `pop_type` is the capped type adds its full `employment_size` to the cap. This holds while the building hires nobody, whether it is unprofitable or closed: Florence's open, unprofitable 13-level Tailors' Guild hired 0 burghers and still added 1,300. Riga's cap of 11,130 equals the sum of full job sizes only when its closed 1-level Gunsmith adds 100, and partly hiring buildings (Winery 280 of 400) add their full size (game).
- Other sources: `local_burghers_desired_pop` (city rank 1.0 = 1,000), the scaled modifiers per population, societal values, advances.

**Promotion** (`0x143395e70`, promotion block)
- For each pop of at least `MIN_SIZE_TO_BLOCK_PROMOTION` (peasants always), the amount is promotion speed times a factor. The factor (`0x143135cd0`) is 1 for every pop type except tribesmen.
- Each `promote_to` target gets that amount times its weight. A capped target receives at most its headroom under the cap, and nothing at or over the cap.
- Jobs and unemployment are not read.

**Demotion** (`0x143395e70`, demotion block)
- Speed = `local_pop_demotion_speed` and modifiers, global included, floored at 0. MnT's `MnT_pop_demote_fix.txt` sets it to twice the promotion speed.
- For each pop type over its cap: demote min(amount over the cap, speed, size of the largest pop of that type). The pops go to the first pop already in the location whose type is in the demoting type's target list (history reason "became peasants having lost social status").
- A pop type at or under its cap never demotes. Jobs and unemployment are not read.

**Hiring** (game and exe 1.4.9)
- Decoded (exe 1.4.9, save-checked on 1338-05): each month the market pass computes a building's possible profit at full employment: level x access x fill x (output x (1 + production efficiency) x price - input cost), at the prices of its own market. Wages, upkeep and owner cuts are not in it. A line with input fill 0 adds 0, so a building with every line empty counts as profitable.
- If the possible profit is below 0 and the building is not subsidized, its hiring target (`employment_requirement`, percent of level x `employment_size`) drops by `UNPROFITABLE_BUILDING_WORKERS_LAID_OFF_PERCENTAGE` (10) points, status `LayingOff`. Otherwise a target under 100 rises by `PROFITABLE_BUILDING_WORKERS_REHIRED_PERCENTAGE` (10) points, status `Rehiring`. So a losing building reaches 0 jobs after at most 10 months.
- Hiring runs once a month, after the market pass (task 980). Where a location has more pops of a type than full jobs, every building gets level x size x target. Otherwise buildings fill in the owner's employment system priority order, capped by the unemployed of that type. MnT keeps vanilla `first_come_first_serve`. There is no daily hiring step.
- Hiring order, decoded (exe 1.4.9 `0x143154d40`, 1.4.10 `0x143158060`; Frida replay matched 18,828 of 18,828 location, pop type and month groups, 2026-12-13): each location has one pool per pop type, holding every pop of that type there. The raw-material RGO takes from it first (slaves first if the owner has `allow_rgo_slave_demand`), then buildings. MnT has RGO size 0, so the RGO takes nobody. Peasants and slaves always take the rationed path. Every open building gets the owner's employment system `priority` value, evaluated in building scope on every monthly pass, and the highest is served first. Each takes level x `employment_size` x hiring target, up to what is left. Equal values share a shortfall in proportion. No category, `always_add_demands` or market center rule applies besides the priority value.
- The default employment system is hard-coded by key: after the database loads, the engine looks up `first_come_first_serve` by name and keeps it as the default (exe 1.4.9 `0x144c104a0`, stored at +0xf70; 1.4.10 `0x144c15510`). There is no default flag in the employment system files, and setup files do not set the system. To change what countries start with, change the `first_come_first_serve` entry itself or set the system by script.
- `building_index` is the building's slot in its location's building list, counted from 0, not the build date or the building id. A new building goes to the end. When a building is removed, the last building in the list moves into its slot (measured on 397 changes). So `first_come_first_serve` (`-building_index`, +10000 `military_category`, +20000 `rgo_enhancement_category`) serves the lowest slot first.
- Result in MnT: farms are `rgo_building_category` and get no bonus, so they compete with market villages by slot alone. Setup creates the market village first, so it hires before the farms of its location. In a 3-month test, a market village employed peasants while a same-location farm was short in 270 of 270 pairs, always from the lower slot. In the 1437 save of a 100-year run, 1,392 locations had a farm with no workers next to a fully staffed market village.
- The market pass of month M uses the employment and the unemployed peasants set in month M-1. So laid-off peasants raise base production one month later.
- A building whose possible profit is below 0 shows employment size 0 and hires nobody, while it stays open. Every Florence burgher building with negative possible profit hired 0.
- `building_employment_size_amount` (building scope) is the jobs the building offers now: `employment_size` × level for an open building, 0 for an open building with input access 0 or potential profit below 0. A closed building (`is_opened = no`) still reads its full jobs while it hires nobody (Florence 1837: closed Mason offer 4.5, hired 0). So jobs the cap counts but no building offers = full size − (offered if open, else 0) (game, 1.4.9, 2026-12-05).
- `local_<type>_desired_pop = -1` sized N takes N × 1,000 pops off the cap, the same unit as `employment_size`: size 2.48 showed -2,480 in Florence's burgher cap tooltip (game, 2026-12-05).
- `unemployed_pops_of_pop_type_in_location` and the census "Unemployed <type>" columns go negative when the location has unfilled jobs of that type. A negative value is the number of open jobs (user, 2026-12-05).
- The jobs of a building level count as filled as soon as its construction starts. `unemployed_pops_of_pop_type_in_location` falls by the level's `employment_size` at once, in the same effect (measured over 619 starts, 2026-12-18).

**Result:** buildings that do not hire still hold the cap up, so their pops stay as unemployed pops at the cap. Florence had 21,828 burghers at a cap of 21,821, 9,530 burgher jobs and 12,298 unemployed burghers. 94 burgher building levels hired nobody and held 9,400 of the cap.

**Building `modifier` and `raw_modifier` scaling (game, 1.4.9, 2026-12-04):** a building's `modifier` block scales by level × input goods access (`Building.GetInputGoodsAccess`) × the share of its jobs it offers. Sivas Potters' Guild offering 40 of 100 jobs at access 0.94 gave +37 `local_burghers_desired_pop` from 0.1. `raw_modifier` scales by level × input goods access: Larnaca Winery at access 0.50 gave -50 from -0.1. A building that hires nobody reads input access 0.00, so both blocks give nothing; buildings without input goods (rubble) always read 1. Checked in Florence 1597: removing one level of a Tannery that hired 0 at access 0 lowered the burgher cap by its full 100 job slots, so its -0.1 raw line had applied nothing. The building tooltip (`GetLocationModifiers`) shows the raw value per level unscaled, which hides this.

**Cap formula (exe 1.4.9, `0x1433b3d80`, 2026-12-04).** One function computes the cap and builds `GetPopCapTooltip`, so the tooltip matches the real cap. `0x143197c40` stores it per location; the monthly pop pass refreshes it first each month.
- Flat part = `global_X_desired_pop` + `local_X_desired_pop` + the country city or rural variant + the building term.
- Building term = employment_size × level for every building whose type's `pop_type` matches. It reads nothing else: not open or closed, hired workers, profit or input access.
- For pop types with a flag (likely `upper = yes`: nobles, clergy, burghers), the flat part, building term included, is multiplied by 1 + `local_upper_class_capacity_modifier` + `global_upper_class_capacity_modifier`. `province_starving` sets the local one to -0.5.
- Scaled part = population × (`local_X_desired_pop_scaled` + `global_X_desired_pop_scaled` + city or rural variant). The upper-class factor does not apply to it.
- Cap = max(0, flat + scaled - levies of that pop type raised).
- No define enters the cap. `POP_JOB_SURPLUS_SCALE_CAP`, `MIN_SIZE_TO_BLOCK_PROMOTION`, `LONG_TIME_TO_FILL_EMPLOYEES_FROM_PROMOTES` and the `NEconomy` layoff and rehire defines are not read by it. Not confirmed: the flag is `upper`, and which branch is city.

## Pop growth (exe 1.4.9, static, 2026-12-06)

Keywords: pop growth, population growth, food, exe trace
Related: [Pop caps, promotion and demotion (exe 1.4.9 and game, 2026-12-04)](#pop-caps-promotion-and-demotion-exe-149-and-game-2026-12-04), [Pop promotion (exe 1.4.9, static, 2026-12-06)](#pop-promotion-exe-149-static-2026-12-06), [Pop migration (exe 1.4.9, static, 2026-12-06)](#pop-migration-exe-149-static-2026-12-06), [Modifiers That Scale for Free](../script/modifiers.md#modifiers-that-scale-for-free)

Decoded from Ghidra only; not yet checked on a live game.

**Growth rate** (`0x14273f5c0`, also builds the `GetPopGrowthInfo` tooltip). The rate is yearly.
- rate = food bonus + `local_population_growth` + `global_population_growth`. No multiplier modifier applies.
- If the location has `cap_maximum_population_growth_at_zero` above 0, the rate is min(rate, 0).
- Food bonus = `FOOD_SURPLUS_POP_GROWTH` × surplus factor + `FOOD_STORAGE_POP_GROWTH` × storage factor. It applies only while the province has food capacity, has stored food, and is not about to run out this month.
- Surplus factor (`0x14335bf80`) = clamp(monthly food balance / monthly consumption / (`GROWTH_FROM_FOOD_SURPLUS_THRESHOLD` − 1), 0, 1). With the vanilla 1.25, a surplus of 25% of consumption gives the full bonus.
- Storage factor = min(stored food / yearly consumption, `GROWTH_FROM_FOOD_MULTIPLIER_MAX`) / that max. With the vanilla 2, two years of stored food gives the full bonus.
- Subsistence food (exe 1.4.9, static, 2026-12-12): location food = `local_monthly_food` + `SUBSISTENCE_AGRICULTURE` x a pop count + other terms (`0x143171a70`). The count (`0x143170db0`) reads two pop types only: the default type (world database +0x1008, peasants) and the type at +0xff8 (slaves per the MnT comment), from a per-type record at +0x20 (idle pops per the MnT comment). Tribesmen get no subsistence food. With MnT's `pop_food_consumption = 0` they also eat nothing, so the surplus factor (balance / consumption) ignores them while their births still use it.
- The province food update `0x14335a790` stores both factors at province +0x5f8 and +0x600. Ghidra drops the food bonus from the call to the modifier sum `0x14319a2f0`; the disassembly passes it as the base (stack argument 13, `rdi`).
- Province food factors (exe 1.4.9, static, 2026-12-12). The province food update `0x14335a790` computes both factors in `0x14335b410` before it refreshes the balance, so they use last month's balance (province +0x5d0). Yearly consumption (`0x14335c370`) = 12 x the sum over the province's locations of each pop type's food term (`0x14310d7a0`). Storage factor input = stored food (province +0x5b8, floored at 0) / yearly consumption. Surplus factor input = balance / (yearly consumption / 12). Balance (`0x14286b550`) = sum over locations of `0x143127ca0` minus a province outflow (`0x14335b670`): the larger of this month's and last month's accumulators (+0x5a0, +0x5b0) and a rate at +0x5a8 scaled by the calendar. No script trigger reads that outflow.
- The location term in that balance (`0x143127ca0`, flag off) = food production (`0x14310e600`) + the sum of each pop type's food term (`0x14310d7a0`, negative). Two location-scope script getters, `0x141db51c0` and `0x141db5520`, read the same two functions; tying them to the `food_production` and `food_consumption` trigger names is not decoded yet. The province outflow `0x14335b670` is `Province.GetFoodUsedByUnits`: food that armies and navies take from the province. A script rebuild of the growth rate is therefore exact except where units eat from the province, and except that the engine uses last month's balance.
- Live check (1.4.9, repaired 1737 save, 1737-07-06, all 5,016 provinces): `province_monthly_food_production` is a net figure, not the sum of `food_production`. It can be negative, and its world total was 91,817 against 1,170,523 for the `food_production` sum. It is also not `food_production` + `food_consumption` over the province's locations (world total 183,168): 4,847 provinces differ beyond the fifth decimal, by up to 347.8, and the province figure is always lower. Unowned locations play no part. Stockpile decay explains most of the gap: (owner `global_food_decay` + capital `local_food_decay`, floored at 0) x (1 - capital `local_food_preservation_efficiency_modifier`, floored at 0) x `province_food`. With it, 639 provinces match beyond the fifth decimal and 169 have no gap at all, but the largest rest is 447.9. Full stockpiles do not fit: 338 of 347 provinces at `province_max_food` differ. The decay also uses the stock at the monthly food update, which a later read of `province_food` does not give, and food that units take is not readable from script. So no exact rule exists, and a script cannot use the trigger in place of the location sums.

**Monthly births** (`0x143395e70`, growth block)
- births = location population × rate / 12.
- Rate at or below 0: every pop shrinks by births × its share of the location population. Pop type modifiers and `growth_is_primary_culture` do not apply.
- Rate above 0: eligible pops are all pops, or with `growth_is_primary_culture` only pops whose culture status (pop +0x13c) is below 3. Status values, from the country culture lists in `0x143ccbd50`: 0 primary, 1 accepted, 2 tolerated, 3 no policy, 4 discriminated.
- Each eligible pop grows by births × (pop size / eligible total) × (1 + `local_<type>_pop_growth` + `global_<type>_pop_growth`), floored at 0.
- The pop type factor is not normalized. A +100% type modifier doubles that type's births and raises the location total. A factor at or below 0 stops that type's growth but never shrinks it.
- If no eligible pop exists, or no eligible pop of the default type (world database +0x1008, peasants per the tooltip text) exists, the engine queues a new pop of that type with max(births, 0.001). The type factor does not apply to it.

**Engine-applied static modifiers** (`0x1431b07c0`, location update)
- Population at or below capacity: `approaching_capacity` at scale clamp((population / capacity − `GROWTH_DAMPING_START`) / (1 − `GROWTH_DAMPING_START`), 0, 1). Vanilla 0.6 starts it at 60% of capacity. It does not apply above capacity (rechecked 2026-12-12).
- Population capacity (decoded, exe 1.4.10 `0x1431293a0`; confirmed in game on 19,017 locations, 2026-12-19) = `local_population_capacity` × (1 + `local_population_capacity_modifier` + the owner's `global_population_capacity_modifier`) × (1 + `total_population_capacity_modifier`). So it has three parts that multiply. `total_population_capacity_modifier` is a location modifier; no vanilla file sets it, but it works from static modifiers and vegetation.
- Population above capacity: `overpopulation` at scale (population − capacity) / capacity, and `overpopulation_growth` at scale 1 + that excess.
- Free land (rechecked 2026-12-12): at or below capacity, a location with an owner (+0xbc8) and a nonzero `free_capacity_attracts_pops` gets one of two modifiers, both at scale free share = (capacity − population) / capacity. `abundant_free_land` applies when the free share is at least 0.9 and population is below 10 (10,000 people), so its scale is 0.9 to 1. Otherwise `available_free_land` applies, at scale 0 to 1. The two never stack. There is no other threshold. Every MnT climate sets `free_capacity_attracts_pops`.
- Food price: scale = (market food price - `FOOD_PRICE`) / `FOOD_PRICE`, clamped to -0.5..0.5. Above 0 gives `expensive_food_in_location` at that scale, below 0 gives `cheap_food_in_location` at minus that scale (decoded 1.4.10; economy.md "Market food price").
- Registry slots (`0x1449e0250`): overpopulation +0x430, overpopulation_growth +0x440, looted +0x510, expensive food +0x540, cheap food +0x550, available_free_land +0x690, abundant_free_land +0x6a0, approaching_capacity +0x6b0.

## Pop promotion (exe 1.4.9, static, 2026-12-06)

Keywords: promotion, pop type change, exe trace
Related: [Pop caps, promotion and demotion (exe 1.4.9 and game, 2026-12-04)](#pop-caps-promotion-and-demotion-exe-149-and-game-2026-12-04), [Pop growth (exe 1.4.9, static, 2026-12-06)](#pop-growth-exe-149-static-2026-12-06), [Pop migration (exe 1.4.9, static, 2026-12-06)](#pop-migration-exe-149-static-2026-12-06), [Modifiers That Scale for Free](../script/modifiers.md#modifiers-that-scale-for-free)

Decoded in the monthly pop pass `0x143395e70` (tick task `968_PopsMonthlyUpdate`). Extends the promotion notes under "Pop caps, promotion and demotion".

- Speed = (`local_pop_promotion_speed` + `local_pop_promotion_speed_scaled` × location population + `global_pop_promotion_speed`) × max(0, 1 + `local_pop_promotion_speed_modifier` + `global_pop_promotion_speed_modifier`). The modifier sum `0x14319a2f0` uses this form for every local/global pair.
- Only one pop per pop type promotes each month: the largest pop of each type with `grow = yes` (pop type +0x149).
- A pop smaller than `MIN_SIZE_TO_BLOCK_PROMOTION` (0.5 = 500 people) does not promote, except pops of the default type (peasants).
- Source amount = speed × source factor. The source factor (`0x143135cd0`) is 1, except for `tribal_rules = yes` types (tribesmen):
  - Owner has `block_tribal_promotion`: 0.
  - Otherwise 1 + `local_tribal_promotion` + `global_tribal_promotion`; 1 when both are 0.
  - No owner: 1 if `local_tribal_promotion` is not 0, else 0.
- For each `promote_to` target: amount = source amount × the target type's `promotion_factor`, capped at the source pop's size. The factor of the target, not the source, applies. Default `promotion_factor` is 1.0 (constructor `0x144d02430`).
- A target with `has_cap = yes` (+0x14a) receives at most its headroom under the cap, and nothing at or over the cap.
- The promoted pops join a target pop of the same culture and religion (history reason 6), or the engine queues a new pop.
- The promotion speed is not multiplied by the source pop's size. A pop of 0.6 and a pop of 60 promote the same amount per target.

## Pop migration (exe 1.4.9, static, 2026-12-06)

Keywords: migration, attraction, exe trace
Related: [Pop caps, promotion and demotion (exe 1.4.9 and game, 2026-12-04)](#pop-caps-promotion-and-demotion-exe-149-and-game-2026-12-04), [Pop growth (exe 1.4.9, static, 2026-12-06)](#pop-growth-exe-149-static-2026-12-06), [Pop promotion (exe 1.4.9, static, 2026-12-06)](#pop-promotion-exe-149-static-2026-12-06), [Modifiers That Scale for Free](../script/modifiers.md#modifiers-that-scale-for-free)

Tick task `969_UpdateLocationsForMigration` runs `0x143392220` for every location, right after `968_PopsMonthlyUpdate`. `978_FinalisePopMigration` applies the queued moves later. Cadence is not decoded; game text calls the amounts monthly.

**Attraction** (`0x142dfbd10`): `local_migration_attraction` + the owner's `global_migration_attraction` + the owner's `rural_migration_attraction` (rural location) or `non_rural_migration_attraction` (town or city). The settler pull line in its tooltip is display only; the pull applies in the destination score.

**Market average** (monthly location pass `0x1425d8750`): each market (location +0xd80, `CMarket`) stores the average attraction of its land locations (+0x58), and lists every location above the average as a destination (+0xa1c0).

**Source gates.** A location sends migrants only if:
- its attraction is below its market's average, and its population is at least 1.0 (1,000 people);
- when its own attraction is above 0, it has at least 1.0 peasants;
- speed > 0, where speed = (`local_migration_speed` + `global_migration_speed`) × max(0, 1 + `local_migration_speed_modifier` + `global_migration_speed_modifier`).

**Destination choice.** One destination per source location per run, from the market's above-average list:
- score = (destination attraction − source attraction).
- × 10 if both locations have the same owner. A different owner is skipped when either owner has `disallow_migration_beyond_borders`.
- × settler pull: 1 + `SETTLER_PULL_BASE` × (1 − years since the destination changed owner / `SETTLER_PULL_RAMP_YEARS`), only when the new and old owners have different primary cultures and within the ramp years. `SETTLER_PULL_RAMP_YEARS = 0` turns the pull off and removes its tooltip line; `SETTLER_PULL_BASE = 0` keeps a 1.00x line.
- × distance factor 1 − clamp(map distance, 1, 300) / 600, so 0.5 to 0.998.
- × a random factor 0.5 to 1.5 from a table keyed on the location.
- The highest score wins if it is above 0.009.

**Amount per pop.** For each pop type allowed to migrate (owner `global_<type>_migration_allowed` or location `local_<type>_migration_allowed` above 0):
- A `has_cap` type is skipped when the destination is at or over its cap for that type.
- amount = pop size × speed × the type's `migration_factor` (default 1.0; nobles and clergy set none).
- × `DISCRIMINATION_PUSH_FACTOR` when the pop's culture is discriminated (status 4), or its religion (pop +0x20) is neither the owner's state religion (country +0x43b4) nor the location's dominant religion (+0xcd8).
- A move into another owner's land happens only if the pop's religion is that owner's state religion or the destination's dominant religion.
- At least 0.001 per pop. Queued through `0x143393530`.
- Vanilla and MnT allow nobles, burghers and clergy by default; peasants, laborers, soldiers, tribesmen and slaves need a privilege, `expel_people` or (MnT) `province_starving`.

**Side mechanics (partly decoded)**
- Discriminated emigration (`0x143ccbd50`): for every country, each discriminated culture loses `DISCRIMINATED_EMIGRATION_MONTHLY_RATE` (0.2%) of its size per owned location each month. Emigrants are grouped by market and sent to a location with positive attraction; the destination rules are not fully decoded.
- Post-conquest emigration (`0x142771470`): `POST_CONQUEST_EMIGRATION_FRACTION` over `POST_CONQUEST_EMIGRATION_MONTHS`, blocked by `disallow_migration_beyond_borders`. Read only to the define and modifier level.

**Move path (exe 1.4.9, static, 2026-12-13)**
- Each location has a population object (location +0xd30). The queue call `0x143393530` adds a record (pop, destination location, amount) to the source location's object (+0x200, count +0x20c).
- `978_FinalisePopMigration` runs `0x1433936e0` on every location's object. For each record it calls the pop move wrapper `0x14241af00`.
- The wrapper finds a pop in the destination with the same type, culture and religion, or creates one (`0x143384c90`). It returns no pop only when the destination location has no population object.
- The move `0x1433bb160` takes min(amount, source pop size) from the source pop and adds the same amount to the destination pop. It updates both locations' cached totals. So the 0.001 minimum never moves more people than the pop holds.
- Discriminated emigration uses migration objects (`migration_manager.cpp`). Each month an object picks a random destination from its list and random source pops, and moves min(pop size, amount left) through the same wrapper.
- A destination with another owner is allowed unless that owner has `disallow_migration_beyond_borders`. A location with no owner reads 0 for it, so unowned land in the market is a valid destination.
- 1.4.10 addresses: move `0x1433bdf40`, find or create `0x143387960`, wrapper `0x14241c040`, apply `0x1433964c0`, queue `0x143396310`.

**Migration conserves people (exe 1.4.10, live hook and game, 2026-12-13)**
- A hook on the move `0x1433bdf40` read the source and destination pop sizes before and after each call in a 6-month stress run: births capped at 0, `local_migration_speed_modifier` +20, +30 attraction on a random 20% of locations each month.
- The migration apply path made 162,574 moves (about 163 million people). Every move took from the source exactly what it gave to the destination. 104,747 requests were above the source pop's size and the move clamped them. The destination lookup never returned no pop (302,803 calls).
- With births capped at 0, three 12-month runs lost about the same world population at very different migration volumes: 188k at 357 million moved, 162k at 5.6 million, 221k with migration off (`local_migration_speed_modifier` -100). The loss is war, disease and negative growth, not migration.
- The move is also the engine's general pop size change. A call with no source pop is a birth, death or new pop: the monthly pop pass (`0x143395e70` in 1.4.9), levy losses (`0x1435b4170`, the largest death path in war), mercenary manpower (`0x1432a7570`) and the script effect `add_pop_size` (`0x141e12c30`).
- A global `-100` `global_migration_speed_modifier` does not stop migration where location modifiers add speed (for example `overpopulation` +0.5), because speed uses max(0, 1 + local + global).

**Where population goes besides births (exe 1.4.9 and game, 2026-12-13)**
- The growth tooltip (`GetPopGrowth`) shows births only. Disease, levy losses, occupation, looting and starvation remove people outside it, so realized growth sits below the shown rate wherever those apply.
- Levies: raising a levy takes its size from the location's pops (`0x1435b4170`, × `ARMY_LEVY_SIZE_IMPACT_SUPPORT` 1, navy `NAVY_LEVY_SIZE_IMPACT_SUPPORT`). Disbanding gives back what is left (`0x14240ba30`). So the pop count drops while levies serve, and only casualties are lost.
- `devastation` scales its block by 0 to -1, so a positive value there acts as a penalty. For example, `local_population_growth = 0.015` in the block gives -1.5% a year at full devastation.
- A one-month population change is dominated by disease outbreak timing: in a 1462 test, locations under 80% fill gained between -146k and +162k per month, while the same locations without disease, war or occupation gained 57k to 114k every month.

## Slaves: the Good and the Pops (exe 1.4.10, static, 2026-12-22)

Keywords: slaves, slaves_goods, slave trade, slave market, building_enslavement_power, unemployed_slave_promotion, TRADE_SLAVE_FACTOR, SLAVE_MONTHLY_MAX_DISTRIBUTION, exe trace
Related: [Pop caps, promotion and demotion (exe 1.4.9 and game, 2026-12-04)](#pop-caps-promotion-and-demotion-exe-149-and-game-2026-12-04), [Prices, Demand and Markets](economy.md#prices-demand-and-markets)

Decoded from Ghidra only; not yet checked on a live game.

- The good and the pops are two separate systems. A building makes `slaves_goods` from its inputs and staff, and uses no slave pops for it. A building that consumes `slaves_goods` gets no pops from it. The only link is a trade of the good between two markets, which also moves pops.
- Trade move (`977_SlaveryImports`, `0x143cc0890`): pops moved per month, in thousands = trade volume x backed share x `TRADE_SLAVE_FACTOR` (0.2).
- Backed share (`0x142e097c0`) = min(1, source pops in thousands / total slave export volume of the source market). Source pops are all slave pops, employed ones too, in locations of that market with a building that has a method producing `slaves_goods`. Staff and output of the building are not read. A market with exports but no such building passes on the backed share of its own imports, up to two passes.
- The importing market splits each trade equally between all its locations below their slave cap, and does not read how many slaves each one needs. With no such location, the good arrives and no pops move. Source locations are emptied in list order.
- Move inside a market (`977_SlaveryDistribution`, `0x143cc4550`): slaves over the cap of their location go to locations of the same market under their cap, in any country. No good, trade or slave market is needed. A location receives at most `SLAVE_MONTHLY_MAX_DISTRIBUTION` (0.25 = 250 pops) per month. The largest need goes first, and sources are chosen at random, weighted by surplus.
- Both moves skip locations whose owner has `slavery_blocked`, as receivers. The move inside a market also skips them as sources.
- The slave cap is the job slots of buildings with `pop_type = slaves`. With `allow_rgo_slave_demand`, free RGO jobs count as need too, and each 1,000 free RGO jobs demand 0.2 `slaves_goods`.
- Who has `allow_rgo_slave_demand` in vanilla: the Muslim, folk and tonal religion groups, and colonial nations (`subject_modifier` of `colonial_nation`). Christian, dharmic, buddhist and israelite countries do not have it. `has_slavery` is true for every country at the start, so it does not separate them. Vanilla starts with 29.6 million slaves in 1,783 locations, 20.7 million of them in Delhi (1.4.10 setup files, 2026-12-22).
- Enslavement (`0x143993650`): each building with `building_enslavement_power` converts power x level x employment share (in thousands) per month, at most 1% of the chosen pop. It chooses the largest eligible pop of type peasants, laborers or tribesmen in its own location.
- Eligible, judged against the building's owner: the religion differs, the religion group differs if the owner's group has `allow_slaves_of_same_group = no`, and the culture is not primary or accepted. `any_pop_can_be_slave` lifts all three.
- Captives of war (`0x14318ad60`): the occupier needs `auto_slave_raid`, or `auto_slave_raid_different_religion` and a different religion from the location owner. It takes `ENSLAVE_AT_OCCUPATION` x (1 + `slave_raid_efficiency`) of one pop: the largest eligible peasants, laborers or tribesmen pop. Each location has a cooldown of `ENSLAVE_AT_OCCUPATION_DAY_COOLDOWN` days. Privateers use the same function, with a monthly chance of `MONTHLY_PRIVATEER_SLAVE_CHANCE` in 1000.
- Captive destination (`GetSlaveDestinationForCountry`, `0x14318bc50`), also used for sold prisoners: a random location from the first group that is not empty. (1) Locations the captor owns with a building that can make `slaves_goods`, in the same market as the raided location, if the pop is not of the captor's religion or primary or accepted culture. (2) Any location the captor owns with such a building. (3) Owned locations in the same part of the world as the capital (exact geographic level not decoded). (4) The capital. The search does not read slave jobs, building level or the slave cap. It checks the location's owner, not the building's owner.
- Freeing (monthly pop pass `0x143398c50`): a slave pop that is not eligible for the location owner, or any slave pop under `slavery_blocked`, becomes peasants at once and in full. An exception holds it if it is eligible for a foreign country with an enslaving building in the location. In a month with no such freeing, unemployed slaves x `unemployed_slave_promotion` become peasants.

## Moving Pops Between Countries: add_pop Merges, Destroy Before Copy

Keywords: move pops, add_pop, destroy_pop, merge, transfer pops
Related: [Token Notes](../script/language.md#token-notes), [When Modifiers Take Effect](../script/modifiers.md#when-modifiers-take-effect), [Buildings](economy.md#buildings), [Proximity and Roads](map-and-setup.md#proximity-and-roads), [Country Pop Counts Lag on Day One; change_pop_owner Can Double a Pointer](#country-pop-counts-lag-on-day-one-change_pop_owner-can-double-a-pointer), [More Pop Facts](#more-pop-facts)

`add_pop` merges into any pop in the location with the same culture, religion and type; it does not create a second object. `destroy_pop` removes the object it is pointed at. So "copy then destroy" loses the pop: the copy merges into the original and dies with it. `add_pop` also makes nothing from the game-start pass, and takes the type only as a literal `pop_type:x`, never through a scope. Working pattern (`fum_move_one_sop_pop`): inside `random_pop` save culture and religion as scopes, size, literacy and a type number as locals, `destroy_pop = this`; then back at location scope `add_pop` with a literal type per branch. Nothing can run in the pop's scope after it is destroyed, `prev` included.

## Country Pop Counts Lag on Day One; change_pop_owner Can Double a Pointer

Keywords: pop counts, cached, lag, change_pop_owner, game start
Related: [Moving Pops Between Countries: add_pop Merges, Destroy Before Copy](#moving-pops-between-countries-add_pop-merges-destroy-before-copy), [More Pop Facts](#more-pop-facts)

`num_pop_type_in_country` is a cached aggregate. In the game-start effect it read 0 for countries whose locations held 49,000 tribesmen, so an event gated on it never fired there. Fire such events with `days = 1` instead of gating on locations, which iterates twice. Do not "repair" the count with `change_pop_owner = location.owner` on pops the landowner already holds: the location kept the right pops but the country's pop list and the tribes estate showed each pop twice. Only move a pop's owner when it really belongs to someone else.

## pop_types power_per_pop Takes Only a Number

Keywords: pop types, power_per_pop, political power
Related: [Estate spending (engine, 1.4.9)](government-and-estates.md#estate-spending-engine-149), [Estate buildings](government-and-estates.md#estate-buildings), [Estate shares in a location](government-and-estates.md#estate-shares-in-a-location), [Estates](government-and-estates.md#estates), [More Estate Facts](government-and-estates.md#more-estate-facts), [Unrest (exe trace, 1.4.9, 2026-11-28)](government-and-estates.md#unrest-exe-trace-149-2026-11-28)

`power_per_pop = mnt_wealth_nobles_power_per_pop` logs `Malformed token` at load, and the pop type gets 0 power (tested 1.4.9, 2026-12-03). Script cannot read the value back either: `PopType.GetPoliticalPower` exists only in data binding. A script copy of the values must be kept in sync by hand.

## More Pop Facts

Keywords: pop demand, needs, goods demand, satisfaction, destroy_pop, disease, outbreak
Related: [Prices, Demand and Markets](economy.md#prices-demand-and-markets), [Moving Pops Between Countries: add_pop Merges, Destroy Before Copy](#moving-pops-between-countries-add_pop-merges-destroy-before-copy), [Country Pop Counts Lag on Day One; change_pop_owner Can Double a Pointer](#country-pop-counts-lag-on-day-one-change_pop_owner-can-double-a-pointer)

- Pop demand per pop = `demand_add` x `demand_multiply` x factors (verified in game and in the exe, 1.3.11, 2026-09-29). Development multiplies it by (1 + `DEVELOPMENT_SCALE_ON_DEMAND` x development), with no cap. Price multiplies it by clamp(1 - `DEMAND_ELASTICITY_COEFFICIENT` x (price / default price - 1), `DEMAND_ELASTICITY_FLOOR`, 1). An estate deficit multiplies it by (1 - `POP_DEMAND_DEFICIT_SCALE` x (1 - wealth impact)) when the wealth impact is below 1. `PRODUCED_IN_MARKET_DEMAND` adds to it. The starving and negative-food factors apply only to goods with a food value above 0. All these factors are global defines, and no good can opt out.
- Pop demand in 1.4.9 (decoded 0x1433701b0) adds to the formula above: culture and religion maps (clergy also culture group maps), `literacy_demand_factor` x literacy / 100, `market_unavailability_demand_modifier` when the market does not produce the good, and a location goods factor that carries the winter, region and subcontinent tables. A good is skipped below its `development_threshold` or `wealth_impact_threshold`, or when it is not produced in the market and has `no_demand_if_no_market_availability`.
- Each pop caches its demand factors. The game recomputes about 1/365 of all pops each day (task PopsInitDemand), so a factor reflects prices and wealth from up to a year ago. The monthly take multiplies the cached factor by the current pop size (decoded).
- Pop demand applies only to goods listed in the hardcoded `pop_demand` basket (`goods_demand/pop_demands.txt`). A good's `demand_add` table only scales its weight in that basket, so it does nothing for a good outside it. In one mod, a good with a full `demand_add` table had zero pop consumption for this reason. To give a new good pop demand, INJECT it into `pop_demand`.
- Per-good controls are `wealth_impact_threshold`, the region, climate, winter and topography keys, and `global_<good>_pop_demand` (country scope only). There is no per-good location modifier; `local_pop_demand` changes the demand for every good. For smooth per-market demand ramps on a single good, `add_temporary_demand` on `market` scope supports `scale_with_pop` and `scale`, but registers as market demand (moving price and supply) rather than individual pop needs (no effect on pop satisfaction) (verified 1.4.9, 2026-12-11).
- `add_pop_satisfaction` adds a satisfaction source that slowly decays; it does not set satisfaction to a value. New pops read 1.0.
- Triggers that read cached pop sums (`num_pop_type_in_country`, population totals) update a day late. On the day of a change they still show the old count. Iterating pops is never stale.
- Never run anything in a pop's scope after `destroy_pop`.
- `destroy_building_country` alone does not hand the country's pops to the landowner. The pops stay owned by the building country, so the landowner does not count them. Move the pops before that: `destroy_pop` each one, then `add_pop` it at location scope (see "Moving Pops Between Countries").
- `environmental_infection` works only for endemic diseases of the malaria type, where native pops have full resistance (1.0) and only outsiders get sick. It cannot turn an outbreak disease such as measles, flu or smallpox into an endemic one, because the engine classes the two kinds apart.
- `add_disease_outbreaks` (plural) only seeds endemic zones for environmental diseases; it creates no outbreak for diseases that spread by the outbreak model. `add_disease_outbreak` (singular) creates a real outbreak, with infected and origin parameters. To make an outbreak disease come back, use `monthly_resistance_reduction`: resistance then decays, and the disease spawns again on its own.

## Movements (exe trace, 1.4.9, 2026-12-11)

Keywords: movements, movement_definition, movement_presence, religion, culture, spread, pop demand, pop flags
Related: [More Pop Facts](#more-pop-facts), [Disease Engine Behavior](diseases.md#disease-engine-behavior-exe-1410-2026-12-10)

- Movements (`in_game/common/movements/`, `movement.cpp`, `movement_definition.cpp`) share the disease spread engine (`r0`, `environmental_infection`, `TransferInfectionPercentages`) and expose `movement_presence(<movement>)` on `location` and `sub_unit`.
- `movement_definition.cpp` enforces `"No religion or culture specified for movement {}"`: movements are hardcoded to convert pops to a target `religion` or `culture` and have no custom per-pop effect, pop flag, or goods-demand hook. They cannot be repurposed to flag a fraction of pops with custom goods demand.
