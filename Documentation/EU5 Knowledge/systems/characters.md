# Characters

## Limbo Characters and Garbage Collection

Keywords: characters, limbo, garbage collection, dead characters, court, immortal, performance
Related: [Events](../script/events-and-on-actions.md#events), [Hooking Into On_Actions](../script/events-and-on-actions.md#hooking-into-on_actions), [Which Override to Use](../script/files-and-overrides.md#which-override-to-use), [Country Formation and Civil Wars](countries-and-diplomacy.md#country-formation-and-civil-wars), [More Country Facts](countries-and-diplomacy.md#more-country-facts), [When Things Fire](../script/events-and-on-actions.md#when-things-fire)

- `create_character` with `create_in_limbo = yes` makes a character outside any court (tested 2026-06-17). Limbo characters skip court culling and death events, and they cost nothing per tick: 500,000 of them added no time to the monthly tick. Living court characters cost about 1 to 2 s per 5,000 per monthly tick.
- A limbo character survives when the country that created it is destroyed, and it survives save and load. Variable maps work on it as on a court character. The creating country does not matter, so `random_country` scope works.
- Two vanilla events leak limbo characters, so their count grows over a long game. `dynastic.1` option A creates a limbo character as a child's mother and never removes it. `personality_events.35` creates a limbo explorer and leaves it in limbo when option B is chosen.
- The engine garbage-collects dead characters (tested 2026-06-17). The first sweep comes about 22 months after start, then one each year. A character must have been dead for between 10 and 16 months. The sweep removes the character's variables and maps, and every map entry that names it as key or value. Dynasty membership does not prevent this. So never keep data on, or keyed by, a character that can die.
- `is_immortal` gives no protection either. Court culling still killed 8 to 13 characters a year that had `is_immortal = yes` in a static modifier, and the character trigger read `immortal=0` for them.
