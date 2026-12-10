# Modifiers

## Reading modifiers on characters and units (tested 1.4.9, 2026-12-03)

Keywords: modifier read, character modifiers, unit modifiers, traits, recalculate
Related: [When Modifiers Take Effect](#when-modifiers-take-effect), [Auto Modifier scales_with Rejects if](#auto-modifier-scales_with-rejects-if), [Defining Modifiers](#defining-modifiers), [Modifiers That Scale for Free](#modifiers-that-scale-for-free)

- `modifier:X` on a country reads the country's modifiers, auto modifiers such as army tradition included. The game recalculates it monthly.
- `modifier:X` on a unit reads only modifiers given to that unit with `add_unit_modifier`. The country's unit modifiers and the general's traits do not appear.
- `modifier:X` on a character reads modifiers given with `add_character_modifier` (after `change_character_modifier_size` with `recalculate_immediately = yes`, or the next recalculation).
- Trait modifiers do not appear to script on any scope. A test general trait with a country, a character and a unit modifier read 0 on the unit, the general and the owner, a month after `add_trait`, with both forced refreshes. To use a general's traits in script, check `has_trait`.
- `has_trait = name` takes the bare key. `add_trait = trait:name` needs the prefix.

## Auto Modifier scales_with Rejects `if`

Keywords: auto modifiers, scales_with, if, script value
Related: [Reading modifiers on characters and units (tested 1.4.9, 2026-12-03)](#reading-modifiers-on-characters-and-units-tested-149-2026-12-03), [When Modifiers Take Effect](#when-modifiers-take-effect), [Defining Modifiers](#defining-modifiers), [Modifiers That Scale for Free](#modifiers-that-scale-for-free)

The auto modifier reader does not accept `if` inside an inline `scales_with` block. `scales_with = { if = { limit = { has_variable = x } value = var:x } }` logs `Unexpected token: if` in error.log at load. The engine then ignores the scale, so do not trust the modifier values. Vanilla 1.4 uses only `scales_with = <script value name>` or a plain math block such as `scales_with = { value = some_value divide = 10 }`. Put the conditional in a named script value in `common/script_values/` and write `scales_with = <name>`. EPBM uses this pattern with no errors. Seen 2026-10-01 on 1.4.0-beta with `noicthy_auto_modifiers.txt`.

A test with sizes of 1.0 cannot show whether the scale works, because full size and scaled size give the same value. Verify a scale with a partial size (0.1 to 0.9) against the engine breakdown, for example `GetCountry('TAG').GetDescriptionFor('<modifier>')`.

## When Modifiers Take Effect

Keywords: modifier timing, month tick, recalculate_immediately, stale value, size, duration, decay, hidden modifier
Related: [Token Notes](language.md#token-notes), [Buildings](../systems/economy.md#buildings), [Proximity and Roads](../systems/map-and-setup.md#proximity-and-roads), [Moving Pops Between Countries: add_pop Merges, Destroy Before Copy](../systems/pops.md#moving-pops-between-countries-add_pop-merges-destroy-before-copy), [Reading modifiers on characters and units (tested 1.4.9, 2026-12-03)](#reading-modifiers-on-characters-and-units-tested-149-2026-12-03), [Auto Modifier scales_with Rejects if](#auto-modifier-scales_with-rejects-if), [Defining Modifiers](#defining-modifiers), [Modifiers That Scale for Free](#modifiers-that-scale-for-free)

- A modifier added by script applies at the next month tick. `modifier:` reads in the same tick return the old value.
- `add_location_modifier` with `size = N` sets the strength. To make it live at once, follow with `change_location_modifier_size = { value = N recalculate_immediately = yes }`; the new modifier starts at size 1 and the change adds N. With `value = 0` it still waits for the month tick.
- `add_unit_modifier` without the flag leaves the value at 0 until a recalculation, and in battle the change acts one combat day late. It accepts `recalculate_immediately = yes` (not in the docs), and so does `change_unit_modifier_size`.
- Auto modifiers refresh at the month tick and can lag a variable they scale with by up to a month.
- `days = -1` makes a timed modifier permanent.
- `add_country_modifier` with `mode = add_and_extend` adds the size and extends the duration. `change_country_modifier_size = { modifier = X value = Y }` adds Y (negatives work). A timed modifier whose definition has `game_data = { decaying = yes }` fades linearly to zero.
- `hidden = yes` on `add_location_modifier`: a Paradox developer said it hides the location window entry (2026-10-05); a test the next day still showed the modifier there. Breakdown tooltips show it either way. `change_location_modifier_size` has no `hidden` field and keeps the flag.

## Defining Modifiers

Keywords: modifier types, naming, global_, base values, boolean, efficiency, clamp, removed modifiers, literacy, development
Related: [Reading modifiers on characters and units (tested 1.4.9, 2026-12-03)](#reading-modifiers-on-characters-and-units-tested-149-2026-12-03), [When Modifiers Take Effect](#when-modifiers-take-effect), [Auto Modifier scales_with Rejects if](#auto-modifier-scales_with-rejects-if), [Modifiers That Scale for Free](#modifiers-that-scale-for-free)

- Every modifier at country scope is named `global_...`, never `country_...`. This holds for mod-defined types too.
- An unset modifier reads as 0 (or `no` for booleans). A custom modifier needs no zero line in base values. A location modifier added by script still needs a definition, even an empty one.
- `can_build_ships_in_this_location` is boolean even though its line says `is_boolean: No`.
- Auto modifiers work at country scope only.
- Efficiency modifiers follow `cost = base / (1 + efficiency)`, with the divisor clamped at 0.5, so the penalty caps at double. The tooltip shows the full stack (for example -129.30%) but only the floor applies.
- `local_monthly_development_modifier` stacks from all sources. Below -100% development moves the wrong way.
- `power_projection` accepts negative values with no clamp.
- `stability_cost` was removed in 1.3.0; `stability_cost_efficiency` replaced it. `building_upkeep_costs` was removed in 1.3; `building_upkeep_efficiency` and `building_upkeep_multiplier` replaced it.
- `local_build_buildings_efficiency` does not change the `construct_estate_building` charge (1.4.9).
- `local_monthly_literacy`: each pop's rate is local plus global monthly literacy. Pops below their cap grow and stop at the cap.
- In a modifier type, `decimals = 1` shows halves.

## Modifiers That Scale for Free

Keywords: scaling modifiers, static modifiers, per level, per pop, rank_modifier, pop_percentage_impact, estate power modifiers
Related: [Reading modifiers on characters and units (tested 1.4.9, 2026-12-03)](#reading-modifiers-on-characters-and-units-tested-149-2026-12-03), [When Modifiers Take Effect](#when-modifiers-take-effect), [Auto Modifier scales_with Rejects if](#auto-modifier-scales_with-rejects-if), [Defining Modifiers](#defining-modifiers), [Pop caps, promotion and demotion (exe 1.4.9 and game, 2026-12-04)](../systems/pops.md#pop-caps-promotion-and-demotion-exe-149-and-game-2026-12-04), [Pop growth (exe 1.4.9, static, 2026-12-06)](../systems/pops.md#pop-growth-exe-149-static-2026-12-06), [Pop promotion (exe 1.4.9, static, 2026-12-06)](../systems/pops.md#pop-promotion-exe-149-static-2026-12-06), [Pop migration (exe 1.4.9, static, 2026-12-06)](../systems/pops.md#pop-migration-exe-149-static-2026-12-06), [Ranks](../systems/map-and-setup.md#ranks), [More AI Building Facts](../ai/building-choice.md#more-ai-building-facts)

- The engine scales some static modifiers by itself: `total_population` (per thousand pops) and `building_levels` (per level). Each rank's `rank_modifier` applies on its own. Nested INJECT into a building's `modifier` block or a rank's `rank_modifier` works.
- A pop type's `pop_percentage_impact = { local_pop_promotion_speed = X }` scales by the pop's share. Check for blocks like this, `_scaled` modifiers and `raw_modifier` before writing script that sizes a modifier.
- Readable estate power modifiers: `owner.modifier:global_X_estate_power` (country) and `modifier:local_X_estate_power` (location).
