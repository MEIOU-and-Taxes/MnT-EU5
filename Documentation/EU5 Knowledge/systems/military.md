# Military

## Units

Keywords: units, unit stats, copy_from, inheritance, ships, navy, combat power, crash
Related: [Military Strength](#military-strength), [1. What the AI values, and what it is blind to](../ai/overview.md#1-what-the-ai-values-and-what-it-is-blind-to)

- Unit stats add along `copy_from` chains: category + template + unit. A stat on a unit is a change on top of what it inherits, not a replacement. Levy `morale_damage_done` values were found to be the exact negatives of their template values, which makes sense only if stats add. So a change to a template reaches every unit that copies it, including units with their own value for that stat.
- Numeric unit stats take raw numbers, such as `maritime_presence = 1.60`. Named values like `ship_giant_maritime = 0.4` are only convenience script values; they are not required and do not cap the stat.
- A negative INJECT on a unit category (`transport_capacity = -0.05` on `navy_galley`) freezes the game on the first tick after unpause, with no error logged. INJECT cannot subtract a category stat. To remove or zero a vanilla category stat, REPLACE the whole category and leave the field out.
- One mod that changed ships had to REPLACE every vanilla ship *(user)*. Its REPLACE of the navy templates and categories broke every vanilla ship it did not also replace, so `copy_from` alone was not enough. The list covers the age templates, the standard line ships and all unique ships, and new vanilla ships from patches must be added too.
- Combat power modifiers by type are `army_infantry_power`, `army_cavalry_power`, `army_artillery_power` and `army_auxiliary_power`.

## Military Strength

Keywords: military strength, levies, knights, regulars, navy strength, AI appraisal
Related: [Units](#units), [1. What the AI values, and what it is blind to](../ai/overview.md#1-what-the-ai-values-and-what-it-is-blind-to)

- The levy part of a country's `military_strength` for each stack is a product of two damage-taken factors: K x (1 - q x morale damage taken) x (1 - q x strength damage taken). K grows with men and combat power, and q is about 1.93 for light infantry. Strength damage taken weighs about 1.3 times as much as morale damage taken. This predicted a test result to within 0.6% (2026-07-09). Large damage-taken totals can make the levy strength negative; one mod fixed this by keeping every land unit's damage-taken totals at 0 or below.
- Values that apply only in battle do not count toward military strength. Knights count as levies. Regulars count one to one with their men.
- There is no script trigger for navy strength: `Country.GetNavyStrength` exists only in the GUI, and `navy_strength` does not exist. `navy_size` exists, but it is a raw ship count with no weight for ship quality.

## How the AI merges armies, and which army defines are dead (exe 1.4.10, static, with save checks, 2026-12-22)

Keywords: AI army, merge, consolidate, stack, scatter, AI_LAND_ARMY_MERGE_THRESHOLD, AI_CARPET_SIEGE_MAX_ARMIES_FACTOR, HUNT_ARMIES, dead defines, fleet, exe trace
Related: [Military Strength](#military-strength)

- DECODED (`0x1480dbb40`): the AI sorts its idle armies into two lists. Armies with less battle frontage filled than `AI_LAND_ARMY_MERGE_THRESHOLD` (0.80) are small, the others are large.
- A small army merges only into a large army of the same country in the same location that has room for all of its frontage. Two small armies never merge with each other.
- So a lower threshold gives small armies more partners, but fewer armies count as small.
- The rule skips fleets. No define for merging fleets was found, and script has no effect that merges units.
- `AI_CARPET_SIEGE_MAX_ARMIES_FACTOR` (0.1) x locations to siege is an upper limit for the number of siege armies (`0x14811b950`). `CARPET_SIEGE_MAX_ARMIES` (10) is also read by the siege code.
- No code reads these defines except the define loader: `HUNT_ARMIES_MAX_RADIUS`, `_STAY_PRIO`, `_CONFRONT_FACTOR`, `_WIN_CHANCE_SPLIT`, `_MAX_SPLINTERS`, all `HUNT_ARMIES_AI_*`, `AVOID_BATTLES_PATHFIND_CONFRONT_FACTOR`, `BATTLE_WIN_CHANCE_ENEMY_BIAS`, `CARPET_SIEGE_REQUIRED_WIN_CHANCE`, `AI_ENEMY_STRENGTH_NO_SUPPORT_ARMIES_FACTOR`, `MAX_RECRUIT_DISTANCE`, `RELEVANT_NAVY_MIN_RAW_STRENGTH`.
- MEASURED in MnT saves: the smaller side had under 1,000 men in 160 of 320 recorded battles in 1737 and in 58 of 225 in 1837. A fleet shared its location with another fleet of its country 89 times in 1737 and 42 times in 1837.
