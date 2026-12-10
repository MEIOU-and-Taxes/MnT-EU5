# Characters

## Limbo Characters and Garbage Collection

Keywords: characters, limbo, garbage collection, dead characters, court, immortal, performance
Related: [Events](../script/events-and-on-actions.md#events), [Hooking Into On_Actions](../script/events-and-on-actions.md#hooking-into-on_actions), [Which Override to Use](../script/files-and-overrides.md#which-override-to-use), [Country Formation and Civil Wars](countries-and-diplomacy.md#country-formation-and-civil-wars), [More Country Facts](countries-and-diplomacy.md#more-country-facts), [When Things Fire](../script/events-and-on-actions.md#when-things-fire)

- `create_character` with `create_in_limbo = yes` makes a character outside any court. Limbo characters skip court culling and death events and cost nothing per tick (500,000 added no time). Living court characters cost about 1 to 2 s per 5,000 per monthly tick.
- The engine garbage-collects dead characters. The first sweep is about 22 months after start, then yearly; a character must have been dead for between 10 and 16 months. The sweep removes the character's variables and maps and every map entry that names it as key or value. `is_immortal` does not prevent this, and neither does dynasty membership.
