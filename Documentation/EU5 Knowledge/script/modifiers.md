# Modifiers

## Reading modifiers on characters and units (tested 1.4.9, 2026-12-03)

Keywords: modifier read, character modifiers, unit modifiers, traits, recalculate
Related: [When Modifiers Take Effect](#when-modifiers-take-effect), [Auto Modifier scales_with Rejects if](#auto-modifier-scales_with-rejects-if), [Defining Modifiers](#defining-modifiers), [Modifiers That Scale for Free](#modifiers-that-scale-for-free)

- `modifier:X` on a country reads the country's modifiers, auto modifiers such as army tradition included. The game recalculates it monthly.
- `modifier:X` on a unit reads only modifiers given to that unit with `add_unit_modifier`. The country's unit modifiers and the general's traits do not appear.
- `modifier:X` on a character reads modifiers given with `add_character_modifier` (after `change_character_modifier_size` with `recalculate_immediately = yes`, or the next recalculation).
- Script cannot read trait modifiers on any scope. A test general trait with a country, a character and a unit modifier read 0 on the unit, the general and the owner, a month after `add_trait`, with both forced refreshes. To use a general's traits in script, check `has_trait`.
- `has_trait = name` takes the bare key. `add_trait = trait:name` needs the prefix.

## Auto Modifier scales_with Rejects `if`

Keywords: auto modifiers, scales_with, if, script value
Related: [Reading modifiers on characters and units (tested 1.4.9, 2026-12-03)](#reading-modifiers-on-characters-and-units-tested-149-2026-12-03), [When Modifiers Take Effect](#when-modifiers-take-effect), [Defining Modifiers](#defining-modifiers), [Modifiers That Scale for Free](#modifiers-that-scale-for-free)

The auto modifier reader does not accept `if` inside an inline `scales_with` block. `scales_with = { if = { limit = { has_variable = x } value = var:x } }` logs `Unexpected token: if` in error.log at load. The engine then ignores the scale, so do not trust the modifier values. Vanilla 1.4 uses only `scales_with = <script value name>` or a plain math block such as `scales_with = { value = some_value divide = 10 }`. Put the conditional in a named script value in `common/script_values/` and write `scales_with = <name>`. EPBM uses this pattern with no errors. Seen 2026-10-01 on 1.4.0-beta with `noicthy_auto_modifiers.txt`.

A test with sizes of 1.0 cannot show whether the scale works, because full size and scaled size give the same value. Verify a scale with a partial size (0.1 to 0.9) against the engine breakdown, for example `GetCountry('TAG').GetDescriptionFor('<modifier>')`.

## When Modifiers Take Effect

Keywords: modifier timing, month tick, recalculate_immediately, stale value, size, duration, decay, hidden modifier
Related: [Token Notes](language.md#token-notes), [Buildings](../systems/economy.md#buildings), [Proximity and Roads](../systems/map-and-setup.md#proximity-and-roads), [Moving Pops Between Countries: add_pop Merges, Destroy Before Copy](../systems/pops.md#moving-pops-between-countries-add_pop-merges-destroy-before-copy), [Reading modifiers on characters and units (tested 1.4.9, 2026-12-03)](#reading-modifiers-on-characters-and-units-tested-149-2026-12-03), [Auto Modifier scales_with Rejects if](#auto-modifier-scales_with-rejects-if), [Defining Modifiers](#defining-modifiers), [Modifiers That Scale for Free](#modifiers-that-scale-for-free)

- By default, a modifier that script adds or resizes takes effect at the next month tick. Until then, `modifier:` reads and tooltips return the old value, so a check right after the effect sees stale numbers. In one mod, a building cap that read such a modifier at game start logged 375 "building above max level" warnings.
- Sometimes a value must be seen before the tick, as in a game-start cap or setup check. Then record the size in a variable when you apply the modifier, and read that variable. A modifier size stored this way is available at once *(user, 2026-09-27)*.
- `add_location_modifier` with `size = N` sets the strength. To make it live at once, follow it with `change_location_modifier_size = { value = N recalculate_immediately = yes }`. The new modifier starts at size 1 and the change adds N. To reach a wanted size, change by the wanted size minus 1 (tested 2026-10-06).
- `change_location_modifier_size` with `value = 0` does not recalculate, even with `recalculate_immediately = yes`, so the modifier still waits for the month tick. A modifier added at size 1 with no change therefore stays missing until the tick. Boolean flag modifiers have no size to change and cannot use this method.
- `add_unit_modifier` without the flag leaves the unit's value at 0 until a recalculation; `mode = replace` and `remove_unit_modifier` also keep the old value. In battle the change acts one combat day late. `add_unit_modifier` and `change_unit_modifier_size` both accept `recalculate_immediately = yes`, which the docs do not list, and update at once (tested 2026-10-07).
- One unit recalculation recomputes every modifier on the unit, so it also applies earlier removals. Put `recalculate_immediately = yes` on the last add of a batch. After removals, re-add a permanent unit modifier with the flag to force the recalculation.
- Auto modifiers do not refresh when their variable changes, and they do not all refresh on the 1st. The engine refreshes about 1/30 of the countries on each day. Each country has its own fixed interval of 30 to 59 days, counted from the load. An auto modifier that scales with a variable can therefore lag that variable by up to two months (headless game, 1788, 1,313 countries read every day for 56 days, 2026-12-18).
- `days = -1` makes a timed modifier permanent.
- `add_country_modifier` with `mode = add_and_extend` adds the given size to the existing modifier and extends its duration by the given time. `change_country_modifier_size = { modifier = X value = Y }` adds Y to the current size, and negative values work. Script can read a country modifier's current size *(user, 2026-09-27)*.
- A timed modifier whose definition has `game_data = { decaying = yes }` fades linearly to zero over its remaining duration *(user, 2026-09-27)*.
- `hidden = yes` on `add_location_modifier` does not hide anything in 1.4. A Paradox developer said on the forum (2026-10-01) that it hides the location window entry. A test on 2026-10-06 still showed the modifier there. Breakdown tooltips show it either way. `change_location_modifier_size` has no `hidden` field and keeps the flag.

## Defining Modifiers

Keywords: modifier types, naming, global_, base values, boolean, efficiency, clamp, removed modifiers, literacy, development
Related: [Reading modifiers on characters and units (tested 1.4.9, 2026-12-03)](#reading-modifiers-on-characters-and-units-tested-149-2026-12-03), [When Modifiers Take Effect](#when-modifiers-take-effect), [Auto Modifier scales_with Rejects if](#auto-modifier-scales_with-rejects-if), [Modifiers That Scale for Free](#modifiers-that-scale-for-free)

- Every modifier at country scope is named `global_...`, never `country_...`. This matches vanilla everywhere and holds for mod-defined types too. The prefix follows the scope the modifier sits on, not the system it affects, so pair mod types as `<prefix>_local_<thing>` and `<prefix>_global_<thing>`.
- An unset modifier reads as 0, or `no` for a boolean. A custom modifier therefore needs no zero line in `country_base_values` or `location_base_values` *(user, 2026-10-01)*. Add a base value only when it is not zero.
- A location modifier that script adds still needs a definition, even an empty one with no effect. When a mod stops defining a modifier, the engine drops that modifier by itself. Old saves need no empty stub or removal effect.
- `can_build_ships_in_this_location` is a boolean, even though the game's modifier list shows `is_boolean: No` for it.
- Auto modifiers work at country scope only. The game loads `type = location` auto modifiers without an error but never applies them. A live game test on 1.4.9 (2026-12-10, year 1344) checked this. No location out of 13,291 had a nonzero `local_credit_output_modifier` from the enfranchisement auto modifier. Locations with +20% promotion speed had +0% from the demotion sync. The country version doubled promotion into demotion as written (+130% promotion gave +260% demotion). For a location effect that scales, use a static modifier with a size from script, or an engine-scaled static modifier.
- Efficiency modifiers follow `cost = base / (1 + efficiency)`, and the engine clamps the divisor at 0.5, so the penalty caps at double the cost. Without the clamp, efficiency at -100% would divide by zero. The tooltip still shows the full stack (for example -129.30%), but only the floor applies.
- To rebuild an efficiency-adjusted cost in script, apply the same clamp: `divide = { value = 1 add = "modifier:XXX_efficiency" min = 0.5 }`. A location with -129.30% court spending efficiency matched this: base 52.58 / 0.5 = 105.16 against an expense of 105.15.
- `local_monthly_development_modifier` stacks additively from all sources, and existing sources already reach -95% (devastation -50%, siege -20%, looted -25%). A new negative source, local or global, can push a location below -100%, where development moves the wrong way *(user)*. To slow development, use a flat `local_monthly_development` instead.
- `power_projection` accepts negative values with no clamp at 0. In a test on 2026-09-27, an auto modifier fed -1000 gave a power projection of -989.88, and both `power_projection` and `modifier:power_projection` read negative.
- `stability_cost` was removed in 1.3.0, and `stability_cost_efficiency` replaced it; old lines that use `stability_cost` do nothing. As an efficiency modifier, a negative `stability_cost_efficiency` is a penalty. `building_upkeep_costs` was removed in 1.3, and `building_upkeep_efficiency` and `building_upkeep_multiplier` replaced it.
- `local_build_buildings_efficiency` does not change the gold that `construct_estate_building` charges (1.4.9).
- `local_monthly_literacy`: each pop's monthly rate is local plus global monthly literacy. Pops below their literacy cap grow toward it and stop at the cap.
- In a modifier type, `decimals = 1` lets the value show halves, such as +0.5.
- A vegetation `location_modifier` applies mod-defined location modifier types too. Tested 1.4.10, 2026-12-14: 15 English forest locations with `mnt_rgo_lumber_size = 4` in `forest` read `modifier:mnt_rgo_lumber_size` as 60 in total.

## Modifiers That Scale for Free

Keywords: scaling modifiers, static modifiers, per level, per pop, rank_modifier, pop_percentage_impact, estate power modifiers
Related: [Reading modifiers on characters and units (tested 1.4.9, 2026-12-03)](#reading-modifiers-on-characters-and-units-tested-149-2026-12-03), [When Modifiers Take Effect](#when-modifiers-take-effect), [Auto Modifier scales_with Rejects if](#auto-modifier-scales_with-rejects-if), [Defining Modifiers](#defining-modifiers), [Pop caps, promotion and demotion (exe 1.4.9 and game, 2026-12-04)](../systems/pops.md#pop-caps-promotion-and-demotion-exe-149-and-game-2026-12-04), [Pop growth (exe 1.4.9, static, 2026-12-06)](../systems/pops.md#pop-growth-exe-149-static-2026-12-06), [Pop promotion (exe 1.4.9, static, 2026-12-06)](../systems/pops.md#pop-promotion-exe-149-static-2026-12-06), [Pop migration (exe 1.4.9, static, 2026-12-06)](../systems/pops.md#pop-migration-exe-149-static-2026-12-06), [Ranks](../systems/map-and-setup.md#ranks), [More AI Building Facts](../ai/building-choice.md#more-ai-building-facts)

- The engine scales some static modifiers by itself: `total_population` scales per thousand pops and `building_levels` per building level, both per location. Each rank's `rank_modifier` block applies on its own. A modifier that should grow with any of these needs one line in that block, not script, a sized modifier, or an auto modifier. Auto modifiers are country scope only, and a script-sized modifier costs monthly runtime for a number the engine already computes.
- `total_population` exists only as this static modifier name. In script, a location's population is the trigger and value `population`.
- A nested INJECT into a building's `modifier` block or a rank's `rank_modifier` block works. A mod can add one line there without replacing the whole definition.
- A pop type's `pop_percentage_impact = { local_pop_promotion_speed = X }` scales its modifier by that pop type's share of the location's population. Before writing script that sizes a modifier, check for blocks like this, for `_scaled` modifiers, and for `raw_modifier`.
- Script can read estate power modifiers: `owner.modifier:global_X_estate_power` at country scope and `modifier:local_X_estate_power` at location scope. These are only the modifiers. The estate power value itself (`"local_estate_power(estate_type:X_estate)"`) uses each estate's `power_per_pop`, not its `tax_per_pop`.
