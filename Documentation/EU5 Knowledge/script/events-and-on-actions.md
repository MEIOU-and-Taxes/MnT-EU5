# Events and On_Actions

## On_Action Scoping

Keywords: on_action scopes, scope:target, root, hardcoded on_actions, events, delay
Related: [On_Action Events Can Be Dropped](#on_action-events-can-be-dropped), [Hooking Into On_Actions](#hooking-into-on_actions), [When Things Fire](#when-things-fire), [Parallelization vs Serial Execution](../performance.md#parallelization-vs-serial-execution), [Country Formation and Civil Wars](../systems/countries-and-diplomacy.md#country-formation-and-civil-wars)

On_actions expose scopes relevant to their context. Vanilla hardcoded on_actions (`in_game/common/on_action/_hardcoded.txt`) have comments listing available scopes.

`on_location_occupied` is country-scoped (root = occupier, location = `scope:target`). `on_location_changed_owner` is location-scoped.

There is no location id trigger. Location identification must be set up manually with variables.

Inside one on_action the `effect` block and the `events` list have no defined order between them. Entries within one block run in order. Put steps that depend on each other in the same block. A `delay = { days = N }` entry in the events list delays every event listed after it, so the events list is the place for anything that must wait; a delayed event only fires if its trigger passes both when queued and when due.

Scripted effects must live in `common/scripted_effects`. A block defined in an on_action file is read as an on_action, every call to it logs `Unknown effect`, and the effect block containing the call is dropped. Proven on 2026-09-06 when the civil war hooks went dead for a whole run.

## On_Action Events Can Be Dropped

Keywords: dropped events, delayed events, unreliable, on_action events
Related: [On_Action Scoping](#on_action-scoping), [Hooking Into On_Actions](#hooking-into-on_actions), [When Things Fire](#when-things-fire), [Parallelization vs Serial Execution](../performance.md#parallelization-vs-serial-execution), [Country Formation and Civil Wars](../systems/countries-and-diplomacy.md#country-formation-and-civil-wars)

Events queued through an on_action `events = { delay = { days = N } ... }` block are sometimes dropped by the engine (~8% failure rate on `on_civil_war_won`, tested 2026-11-26 over ~490 civil war resolutions). Events queued with `trigger_event_silently` on the same country never dropped (0 failures in ~700 events). Use `trigger_event_silently` for delayed events that must fire reliably.

## Hooking Into On_Actions

Keywords: on_action hook, merge, override on_action, hardcoded on_actions, mod compatibility
Related: [On_Action Scoping](#on_action-scoping), [On_Action Events Can Be Dropped](#on_action-events-can-be-dropped), [When Things Fire](#when-things-fire), [Parallelization vs Serial Execution](../performance.md#parallelization-vs-serial-execution), [Country Formation and Civil Wars](../systems/countries-and-diplomacy.md#country-formation-and-civil-wars), [Events](#events), [Limbo Characters and Garbage Collection](../systems/characters.md#limbo-characters-and-garbage-collection), [Which Override to Use](files-and-overrides.md#which-override-to-use)

- Hook a mod into an engine on_action through its `on_actions = { }` list, pointing at an on_action the mod defines. The engine does not merge `effect` blocks from mods into hardcoded on_actions; only the `on_actions` list and `random_events` merge. The singular `on_action =` fails too.
- Check the exact name: it is `weather_monthly_pulse`, not `monthly_weather_pulse`.
- Engine on_actions fire from code. They appear in vanilla script only when something hooks them, so absence from vanilla files proves nothing.
- Within one on_action, the `effect` block and the `events` list can run in either order. Entries inside one block keep their order. Parallel behavior is on the performance page.

## When Things Fire

Keywords: on_action timing, game start, monthly pulse, yearly pulse, battle, war end, peace, occupation, siege, owner change, revolt, civil war, roads, international organization
Related: [On_Action Scoping](#on_action-scoping), [On_Action Events Can Be Dropped](#on_action-events-can-be-dropped), [Hooking Into On_Actions](#hooking-into-on_actions), [Parallelization vs Serial Execution](../performance.md#parallelization-vs-serial-execution), [Country Formation and Civil Wars](../systems/countries-and-diplomacy.md#country-formation-and-civil-wars), [More Country Facts](../systems/countries-and-diplomacy.md#more-country-facts), [Limbo Characters and Garbage Collection](../systems/characters.md#limbo-characters-and-garbage-collection), [AI peace deals (exe 1.4.9, static, 2026-12-06)](../ai/diplomacy-and-peace.md#ai-peace-deals-exe-149-static-2026-12-06), [1. What the AI values, and what it is blind to](../ai/overview.md#1-what-the-ai-values-and-what-it-is-blind-to)

- `on_game_start` fires only for new games, never on save load.
- `monthly_country_pulse` fires for each country each month. Its `trigger` is evaluated at none scope and gates the whole on_action. `weather_monthly_pulse` fires once a month, globally, after `monthly_country_pulse`.
- An event scheduled with `trigger_event_silently = { id = X days = N }` fires reliably. An event scheduled on a country that dies first never fires. `trigger_event_silently = { on_action = X days = 1 }` makes a self-repeating daily on_action.
- `in_battle` fires every tick for each supreme commander, in character scope. A battle with no commander on either side never fires it. From there, `location > combat > combat_attacker / combat_defender`.
- `on_pre_winning_war`, `on_pre_losing_war` and `on_pre_ending_war` fire before peace terms run. A war that ends with no peace treaty never reaches `on_ending_war`. There is no peace on_action and no `is_white_peace` trigger.
- `on_siege_won` (forted) and `on_location_occupied` (not forted) fire with root = occupier and `scope:target` = location. `on_location_changed_owner` fires on a real owner change (root = location, `scope:loser`, `scope:winner`). It and `on_revolt_started` fire for revolts.
- Revolts are civil wars. At a civil war end the engine fires `on_civil_war_annex` (root = winner, `scope:target` = loser), then `on_civil_war_won` or `on_civil_war_lost`, all before land moves. A day later the winner holds the loser's variable maps. Plain variables and variable lists stay with their object. When rebels win, the rebel object takes the original tag.
- Road types take `on_construction_started`, `on_construction_ended` and `on_built` (root = country, `scope:from`, `scope:to`, `scope:road_type`).
- International organization `monthly_effect`, `auto_disband`, `join` and `on_joined` run with the organization as root. Destroying an organization inside its own `monthly_effect` is unsafe; let `auto_disband_trigger` remove it.

## Events

Keywords: events, event id, disasters, situations, limbo characters
Related: [Hooking Into On_Actions](#hooking-into-on_actions), [Limbo Characters and Garbage Collection](../systems/characters.md#limbo-characters-and-garbage-collection), [Which Override to Use](files-and-overrides.md#which-override-to-use)

- Event index 0 (`namespace.0`) is invalid. The engine logs "can't be <= 0" and the event never fires.
- Disasters cannot be started or ended by script. Control them through their triggers and `monthly_spawn_chance`.
- Situations live in `in_game/common/situations/`. Script uses `activate_situation = situation:key` and `end_situation`. Each key is a single instance with no participant list; track roles with country variables or international organizations.
- Vanilla `dynastic.1` (option A) and `personality_events.35` (option B) leave characters in limbo that are never removed.
