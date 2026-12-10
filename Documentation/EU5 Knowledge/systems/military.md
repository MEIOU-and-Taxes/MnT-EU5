# Military

## Units

Keywords: units, unit stats, copy_from, inheritance, ships, navy, combat power, crash
Related: [Military Strength](#military-strength), [1. What the AI values, and what it is blind to](../ai/overview.md#1-what-the-ai-values-and-what-it-is-blind-to)

- Unit stats add along `copy_from` chains: category + template + unit. A stat on a unit is a change on top of what it inherits.
- Numeric unit stats take raw numbers (`maritime_presence = 1.60`).
- A negative INJECT on a unit category (`transport_capacity = -0.05` on `navy_galley`) crashes the game on unpause.
- One mod that changed ships found it had to REPLACE every vanilla ship; `copy_from` alone was not enough.
- Combat power modifiers by type: `army_infantry_power`, `army_cavalry_power`, `army_artillery_power`, `army_auxiliary_power`.

## Military Strength

Keywords: military strength, levies, knights, regulars, navy strength, AI appraisal
Related: [Units](#units), [1. What the AI values, and what it is blind to](../ai/overview.md#1-what-the-ai-values-and-what-it-is-blind-to)

- The levy part of a country's `military_strength` per stack is multiplicative in the damage-taken totals: K x (1 - q x morale damage taken) x (1 - q x strength damage taken), with K growing with men and combat power and q about 1.93 for light infantry. Large damage-taken modifiers can make it negative.
- Battle-only values do not count toward military strength. Knights count as levies. Regulars count one to one.
- There is no script trigger for navy strength (`Country.GetNavyStrength` is GUI only).
