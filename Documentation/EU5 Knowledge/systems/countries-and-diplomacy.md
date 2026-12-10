# Countries and Diplomacy

## Country Formation and Civil Wars

Keywords: country formation, civil war, rebels, new country, modifiers read zero
Related: [On_Action Scoping](../script/events-and-on-actions.md#on_action-scoping), [On_Action Events Can Be Dropped](../script/events-and-on-actions.md#on_action-events-can-be-dropped), [Hooking Into On_Actions](../script/events-and-on-actions.md#hooking-into-on_actions), [When Things Fire](../script/events-and-on-actions.md#when-things-fire), [Parallelization vs Serial Execution](../performance.md#parallelization-vs-serial-execution), [More Country Facts](#more-country-facts), [Limbo Characters and Garbage Collection](characters.md#limbo-characters-and-garbage-collection)

On the frame a country is formed, its locations, estates and script variables are already populated, but its modifiers read zero. Read modifiers a day later. Measured over 2,784 owner changes on 2026-09-05.

When rebels win a civil war the engine fires `on_civil_war_annex` first, with root the rebel country still holding its own variables and `is_rebel_country = yes`, then `on_civil_war_lost` with the rebels as `scope:winner`. Only after every hook has run does the survivor receive the original's variable maps: every map, including running counters and national totals, is replaced by the loser's, and scalars are also replaced (tested 2026-11-26). The rebel-held locations are not reported through `on_location_changed_owner` at the swap. The loser still exists afterwards as a country with no locations. Anything that must read the rebel side's maps has to do it in those two hooks; anything that must react to the replaced maps has to wait a day.

`on_pre_winning_war`, `on_pre_losing_war` and `on_pre_ending_war` never fire for a civil war. Proven on 2026-09-06 over a run with 935 ordinary war endings and none for the civil war.

Country scopes are not destroyed when a country dies. `scope:loser` on the transfer hook always exists for land that had an owner.

A dead country keeps its country modifiers. `has_country_modifier` returns true on it, `add_country_modifier` and `remove_country_modifier` work on it, and its modifier values read zero until it holds land again. Handing a dead country a location revives the same record with the same modifiers.

A tag that comes back through a revolt or a release, dynamic tags (AAA, ABA, ACA) included, does not revive the old record. The engine creates a new country record with a new id, fires `on_new_country_formed` on it before it carries any of the old modifiers, and only afterwards copies the dead record's timed country modifiers onto it, each with its original start date. No hook fires at the copy. The copy lands after script has run on the new record (formation effects, and AI generic actions taken while the country has no land yet) and no later than the day the record first holds land; the exact tick is not known. Dead records are purged from the save some time later.

The consequence is that a "has none, so add the default" check at formation always passes, and a set of modifiers meant to be exclusive ends up with two or three on one country, all of them counted. To keep a modifier from following a tag across its death, remove it when the country dies: `on_annexed` and its siblings give the annexed country as `scope:target`. Traced on 2026-12-02 through five saves of a 400 year run (loot stance modifiers): 164 landed records held more than one stance, 160 of them with the script-given stance dated before the record's first land, and 37 matched by date to a dead record of the same tag still in the save. Absorbing another country does not copy its modifiers: 88 countries annexed one with a different stance and kept a single stance.

## More Country Facts

Keywords: hordes, game start, is_real_country, banks, building countries, dynamic countries, treaties, conquest, cores, international organizations, titles, ruler stats, casus belli
Related: [Country Formation and Civil Wars](#country-formation-and-civil-wars), [When Things Fire](../script/events-and-on-actions.md#when-things-fire), [Limbo Characters and Garbage Collection](characters.md#limbo-characters-and-garbage-collection)

- At `on_game_started_after_lobby`, `every_country` skips horde countries (`type = army`) that own land. They appear two days later.
- `is_real_country` is meant to separate settled nations from building-based countries. One test found it filtered mercenaries and pirates but not banks; add `num_provinces >= 1` when you need landed countries only.
- Building-based countries (`country_type = building`) hold buildings in other countries' land.
- Dynamic countries: `create_country_from_location` (the location becomes the capital) plus `define_unique_country_tag`, then `change_country_name`, `adjective`, `color` and `flag` (loc keys only). Move land with `change_location_owner`, `add_core` and `change_integration_level = core`.
- `annul_all_treaties_with` removes all agreements between two countries.
- `auto_conquer_at_war` and `auto_conquer_different_religion_at_war` make the engine move ownership on occupation during a war.
- The engine re-cores land a country still owns.
- International organizations hold variables. `every_international_organization` iterates all of them; filter with `international_organization_type = international_organization_type:X`.
- Titles are dynamic: one province can hold several title capitals.
- Ruler stats run from 0 to 100.
- A casus belli that fails `declare_enabled` is dropped.
