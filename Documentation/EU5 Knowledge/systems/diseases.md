# Diseases

## Disease Engine Behavior (exe 1.4.10, 2026-12-10)

Keywords: diseases, plague, black death, great pestilence, mortality_rate, r0, stagnation, spread, disease_resistance, impact modifier, specific_pop_type_effect, outbreak, retire disease, 19_diseases
Related: [Setup Files](map-and-setup.md#setup-files), [More Pop Facts](pops.md#more-pop-facts), [Which Override to Use](../script/files-and-overrides.md#which-override-to-use), [Defining Modifiers](../script/modifiers.md#defining-modifiers)

Traced in `eu5.exe` (`spreadable.cpp` and `disease_outbreak_manager.cpp`, 1.4.10, 2026-12-10) and verified in headless runs.

- `local_<disease>_impact_modifier` is dead code in the engine: `CDisease::GetImpactModifier` (`0x144b779f0`, reading `[rbx+0x1098]`) has zero callers and zero vtable slots in `eu5.exe` (1.4.10), so setting it does not change pop mortality.
- `mortality_rate` evaluates with only `scope:disease` and has no location scope (confirmed in `eu5.exe` and `diseases/readme.txt`), so a single disease cannot have different mortality rates by continent or region.
- `r0`, `location_stagnation_chance`, `location_spread_threshold`, and `environmental_infection` all evaluate with `root = location`, so they can gate organically on `continent`, `"disease_resistance(scope:disease)"`, terrain, or active situations.
- `local_<disease>_resistance_modifier` / `national_<disease>_resistance_modifier` (`+0x109a`/`+0x109c`) and `local_<disease>_growth_modifier` / `national_<disease>_growth_modifier` (`+0x109e`/`+0x10a0`) are live and read by the engine.
- Spread inside one location (exe 1.4.9, static, 2026-12-12, not checked live). Each calc interval: new infected = G x min(infected, susceptible), with susceptible = population − resistant − infected, and infected capped at population − resistant (`0x1451185a0`). G = `r0` (root = location) x (1 + growth modifiers), floored at 0 (`0x144bc6b60`, cached per location). There is no density term. So whenever G is above the fate share (`percentage_to_meet_their_fate_on_calc`, 0.25 in MnT), the outbreak infects every non-resistant person in the location. Deaths there = `mortality_rate` x (1 − resistance share). A growth modifier only changes the speed unless it pushes G below the fate share. Resistance lowers deaths in direct proportion.
- In 1.4.9 the disease modifier ids sit at disease +0x1098 `local_<tag>_impact_modifier`, +0x109a `global_<tag>_resistance_modifier`, +0x109c `national_<tag>_resistance_modifier`, +0x109e `local_<tag>_resistance_modifier`, +0x10a0 `global_<tag>_growth_modifier`, +0x10a2 `national_<tag>_growth_modifier`, +0x10a4 `local_<tag>_growth_modifier` (name builder `0x144b6b8c0`). The resistance getter `0x144b707c0` sums national and local; the growth getter is `0x144b70600`. The 1.4.10 offsets in the line above differ.
- `specific_pop_type_effect` (`0x144b77af0`, `vtable+0x00`) is live and multiplies disease impact on pops matching `pop_type`, `religion`, `religion_group`, `culture`, `language`, or `language_family`.
- To retire a vanilla disease referenced by `19_diseases.txt` setup or existing saves without shadowing setup files or causing load errors, keep the disease key as a dormant zero-spawn stub (`spawn = { always = no }`, `r0 = 0`) instead of deleting it (tested 1.4.10, 2026-12-10).
