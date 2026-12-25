# Performance

## Parallelization vs Serial Execution

Keywords: performance, parallel, multithreading, CPU cores, serial, on_action, events, profiler, while cap
Related: [On_Action Scoping](script/events-and-on-actions.md#on_action-scoping), [On_Action Events Can Be Dropped](script/events-and-on-actions.md#on_action-events-can-be-dropped), [Hooking Into On_Actions](script/events-and-on-actions.md#hooking-into-on_actions), [When Things Fire](script/events-and-on-actions.md#when-things-fire), [Country Formation and Civil Wars](systems/countries-and-diplomacy.md#country-formation-and-civil-wars), [Reading the Script Profiler](#reading-the-script-profiler), [Tick Task Profiling](#tick-task-profiling), [Costs Worth Knowing](#costs-worth-knowing), [Headless Runs](testing-and-debugging.md#headless-runs)

How EU5 runs modded script across CPU cores, and what that means for heavy systems. Measured in the live game (MnT Parallel Probe, August 2026; pdx-game retests with the script profiler and per-process CPU, 2026-09-25). These are measurements, not engine documentation.

### The short version

- **Effects always run on one thread.** Every effect we measured runs serially: scripted effects, on_action effects, event immediates, loops of independent iterations. How you dispatch the work (events, on_actions, loops) does not change that.
- **Event triggers listed directly in an engine hook's `events = { }` run in parallel.** A heavy trigger in `monthly_country_pulse = { events = { } }` ran about 10x faster in wall time than the same evaluations in an effect, on a 16-thread machine. The same event reached through a nested mod on_action loses this.
- **Engine-evaluated contexts run in parallel:** AI lists, auto_modifiers, building types, scripted relations, unit types, and script values that modifiers read (8 to 14x in the profiler).
- **Constant script values are cheap.** A script value with no variable or game read cost about 1/14 of the same math on a variable. This, not threading, is what the August probe measured as its "16 to 17x" loop speedup.

### What was measured

**Dispatch (August probe): serial.** One burn unit per country through each country's event, versus the same total work as one loop on a single country, took the same wall time (about 22 s per month either way), with no shared state between countries.

**Inner loops (2026-09-25 retest): serial.** 5M steps on one country, each variant run twice, eu5 CPU sampled every second:

| Loop body | Time | eu5 CPU over idle |
|---|---|---|
| constant expression (the August "independent" loop) | ~1 s | none |
| independent: reads a variable the loop never writes | 14 s | about 0.7 core |
| dependent: reads the variable it writes | 16 to 18 s | about 0.7 core |
| the dependent loop's ops on a literal constant | ~1 s | none |

The independent loop was not faster than the dependent one in any way that threads would explain. The August result compared a constant against a variable chain and read the difference as 16 threads.

**Event triggers (2026-09-25): parallel.** `prbx.1` in `monthly_country_pulse = { events = { } }` with a trigger that evaluates a value summing over all 1429 countries (so it always fails, and no immediate runs). Control: the same value evaluated once per country from a `weather_monthly_pulse` effect.

| | Evaluations | Thread time | Wall (Bottleneck) | Ratio |
|---|---|---|---|---|
| event trigger on the engine hook | 22,336 | 137.4 s | 8.6 s | 15.9x |
| same value in an effect | 11,126 | 44.7 s | 44.7 s | 1.0x |

Wall cost per evaluation: 0.39 ms in the trigger, 4.0 ms in the effect. Game speed agreed: baseline 3.8 s per month, trigger phase 4.4 s, effect phase 10.4 s. eu5 CPU in the trigger phase peaked above the baseline maximum (p90 1168% vs 858%). An event that passes its trigger is checked again serially before its immediate runs, and the immediate is serial.

**Order inside one on_action (2026-10-05): serial, fixed.** `monthly_country_pulse` limited to 3 countries, with an `effect`, three listed `events` and a nested on_action (effect plus event). Each part logged a global sequence number on entry and exit around a burn loop. In 5 pulses no part interleaved with another, and the order never changed:

1. The hook `effect` runs for every country.
2. The nested `on_actions` run per country: the child effect, then its events.
3. The hook `events` run in list order. Each event runs for every country before the next event starts.

### Rules that follow

1. **Do not fan effect work out to get threads.** Events, on_actions and loops all run effects one after another. The levers are less work per call, sharding work across days or months, and caching anything stable.
   - A generic action's `ai_will_do` runs on worker threads, and its `effect` runs on the main thread. So an effect that rolls a chance and often does nothing wastes main-thread time. Put the roll in `ai_will_do`: an effect draws random numbers into global variables each month, and a script value mixes them with a number of the actor and a number of the target. In one mod this cut the commands of one action from 2,339 to 399 a month, with nearly the same number of outcomes (2026-12-18).
2. **Use triggers as parallel filters.** Put the expensive check for sparse work in the trigger of an event listed on the engine hook. A trigger that fails for most scopes costs almost nothing in wall time. An event that usually passes pays its trigger twice, once serially, so keep that trigger small.
3. **Move pure computation into engine-evaluated contexts where the design allows it:** script values read by modifiers, auto_modifiers, building definitions.
4. **Prefer constants where a value does not need to vary.** A constant script value is much cheaper than one that reads state.
5. **Worker threads can store results themselves, but only under strict rules. Multiplayer safety is not proven yet.** An effect in `ai_interaction_source_list` runs on a worker thread, and `set_variable` and `add_to_variable_map` work there (tested 2026-12-21, 1.4.10, headless single-player: about 19,000 locations, 4 rounds, 0 wrong values). The source list may stay empty, so no command follows. No lock protects the write (decoded: variables 0x140f33b40, maps 0x140f34d40 and 0x14101d580).
   - Write only to variables that already exist. A new variable or a new map key can move the storage and free the old one, and any thread that reads the same scope then reads freed memory. Create them on the main thread first. Do not clear or remove them on a worker thread.
   - The interface can read at the same moment. The first step of `999_AIGenericActionDaily` releases the game state, so the screen keeps drawing tooltips and map modes while the workers run (decoded: 0x1435e1b20 creates a `CScopedGameStateRelease` for a step with flag 2). Headless tests cannot show a crash from this.
   - No other AI action may read what a worker writes on that day. The reader gets the old or the new number, and the timing of the threads decides which one. Two machines can then decide differently, and a multiplayer game goes out of sync. Write to variables that only the main thread reads later.
   - Only one worker thread may write to one scope. When several countries added to one global variable, 20 of 3,072 additions were lost.
   - Do not set modifiers on a worker thread. The engine appends to the location's modifier array without a lock, and other countries' workers see the new value in the middle of the phase (decoded: 0x1423f1200).
   - Keep the value type. A number that replaces a number is one 8-byte store. If the type changes, a reader can combine the new type with the old value.
   - Let the worker skip a scope that already holds this period's result, so a second evaluation of the list changes nothing.
   - The engine uses `ai_interaction_source_list` only when the acting country is AI-controlled; otherwise it uses `interaction_source_list` (decoded: 0x142e5d9d0).
   - The multiplayer sync check does not see script variables, so a mistake here stays hidden until it changes a random draw. See testing-and-debugging.md, Out of Sync Check.

### Measuring script performance

- **Script profiler first.** `Script.Profiling.Start`, `Stop`, `DumpAll` (pdx-game `profile start|stop`) write `logs/profiling_roots.csv`. Total Time adds all threads; Bottleneck Time is the wall-clock share. Total / Bottleneck is the parallel factor for rows that run inside the game tick.
- **Profiler times are not real time (2026-11-01).** The profiler adds a cost to every step it records. For cheap steps that run millions of times, its ms read about 40x the real cost: an 8x burn loop read 19.6 s per game month in the dump, but a timed game year without the profiler showed about 0.46 s per month. Use the profiler to find and rank hot spots. Size real savings with timed A/B years (fresh launch, `run-to` an exact date, then time a year; noise is about 0.2 s per month). Bottleneck Time is inflated the same way.
- **Profiler cost per recorded call (2026-11-24, 1.4.9, Ghidra + console A/B).** Each recorded trigger, effect or script value runs enter (`0x140f3d190`: hash of file and line, map find-or-insert, stack push), two clock reads, the work, then record (`0x140f3d3b0`: second lookup, total/min/max, stack pop, insert into a parent-child map). Flag byte `0x14fb3e02a`. Test: a nested `while` of `change_local_variable`, 3 records per iteration (trigger, effect, script value). 60M iterations: profiler off under 0.5 s, on about 13 s more. So the wall cost is about 70 ns per record. A leaf row reads about 20 ns per call in the dump. Each child record adds about 65 ns to its parent's self time, because the child's bookkeeping runs inside the parent's timed window. Real work was under 8 ns per iteration.
- **Profiler cost in a real game (2026-11-24, 1.4.9).** The cost per child is not fixed: it depends on the cache state. Time stamp counter stubs at all 63 enter and record call sites gave about 124 ns per child in the first month of a game. Hot rows of a 24-month game read 70 to 95 ns per child, including their own work. The leaf floor was 14 to 20 ns per call. pdx-profiling now calibrates both costs from each dump's fastest rows and subtracts them. In the 24-month wealth dump the profiler was 37% of dump self time. Exact child counts come from a Frida hook on the edge insert (`FUN_141041ce0`, called at `0x140f3d970`); that hook adds about 500 ns per record, so a counting run gives counts only, never times. The text estimate of child counts was 2.1% off the exact counts on a full month.
- **Console calls include a description pass (2026-11-01, 1.4.6, found with Frida).** `pdx-game effect` runs script through the console `run` command. The console first builds a full text description of the script (the tooltip code). That pass walks every loop and evaluates every `if` limit for every target. It applies `set_local_variable`, but skips `change_local_variable`, `round_variable` and remove effects, so later limits can read stale locals and describe the wrong branch. It keeps all descriptions in one list, and each append copies the list, so a description inside a big loop costs quadratic time. Normal on_action and event ticks do not run this pass. So a console wall time is description + run + about 80 ms. Example: the SUL urbanization step read 125 ms per month by console timing, but ran in about 3 ms; the rest was the description pass (SUL pdx-maint note 517).
- **Real cost of one script block: Frida-timed console call (2026-11-01).** Time the console command and the description pass inside the engine with Frida, and subtract both the description and the time of a trivial command. This reads the engine's high-resolution timer, so about 1 s of work per call is enough. Tools and RVAs: SUL `tools/frida_bench/README.md`. Plain wall-clock timing of `pdx-game effect` (subtract an empty call, about 3.9 s, in 0.5 s steps) includes the description pass and is not reliable for script with loops.
- **Location modifier write costs are unverified (2026-11-01).** A console test gave, per location with a 17-line modifier: `add_location_modifier` with `mode = replace` 133 us, remove then add 309 us, `change_location_modifier_size` 40 us. Those calls also ran the console description pass, and modifier effects add description records, so these numbers are likely too high. Measure again with the Frida method before you use them.
- **Profiler vs real run time, SUL systems (2026-11-01).** Frida-timed run time was 1.6 to 10 times below the profiler's ms per month for all 21 systems tested; none cost more than its profiler number (SUL pdx-maint note 517).
- **Engine-evaluated values did not block (2026-11-01).** A burn worth about 0.8 to 0.9 s per month of one-thread work, added to an AI build weight value and to a skill value read by building potentials, changed timed years by no more than the noise. SUL pdx-maint note 499 has the numbers.
- **The dump is cumulative.** Stop pauses collection and Start (and `Script.Profiling.Restart`) resumes it; nothing resets until the game restarts. Take a dump before and after a phase and subtract.
- **Cross-check ratios with CPU.** Effects run from the console (`run` files) showed Total / Bottleneck of 1.91 while provably single-threaded. Confirm a parallel claim with `typeperf "\Process(eu5)\% Processor Time"`.

- **Log after the work, not before.** There is no reliable way to fire a marker before a pulse: cross-on_action ordering is not something to lean on, and a marker inside the pulse cannot run before the pulse's own work. Log once per tick after the work, take the tick-to-tick difference, and subtract a no-work baseline tick to remove the rest of the game's per-tick cost.
- **Reading values in a log:** globals silently fail in `debug_log` interpolation. Copy the value into a local first, then `[SCOPE.GetLocalVariable('x').GetValue|0]`. See script/language.md.
- **debug.log timestamps are second-resolution.** Make the measured work run for several seconds or the difference is lost in rounding.
- **CPU cross-check:** read the per-process eu5 CPU (typeperf, or Task Manager's overall utilization), not the per-core tiles. One thread maxes at 100% of one logical processor (about 6% of a 16-thread box) no matter how large the work; the scheduler migrates that one thread across cores, so the per-core tiles light up everywhere and mislead. Serial work sits at one core; genuine multi-core work exceeds it.

### The 1000-iteration while cap

The cap applies only to a `while` with a `limit` and **no** `count`. Such a loop stops after 1000 iterations and logs `while loop with no specified max aborted after executing 1000 times`. A `while` with a `count` has a specified max and is **not** capped: it runs the full count, however large.

**To iterate more than 1000 times, give the `while` a `count`.** `count` accepts a dynamic script value, so it can be a variable computed at runtime:

```
random_country = {
    while = {
        count = { value = local_var:num_countries }   # ~2166, well over 1000
        do_work = yes
    }
}
```

Confirmed with the Parallel Probe (`count = num_countries`, ~2164): zero abort warnings, and serial wall-clock matched the full-work run (a silent cap at 1000 would have roughly halved it). `count` is re-evaluated on each `while` entry, so it tracks a live total (e.g. as tags die) without a manual counter.

Do **not** use the old nested-limit workaround (an inner `limit` loop that runs to the 1000 cap and an outer that re-enters it on a shared counter). It works, but it does the same total work while spamming one abort warning per re-entry and needs a hand-managed reps variable. The single `count` loop is exact, silent, and simpler. Reach for nesting only if you ever hit a case where a `count` loop is itself capped, which the probe did not.

## Reading the Script Profiler

Keywords: profiler, profiling, script cost, timing, benchmark, A/B test, overhead
Related: [Parallelization vs Serial Execution](#parallelization-vs-serial-execution), [Tick Task Profiling](#tick-task-profiling), [Costs Worth Knowing](#costs-worth-knowing), [Headless Runs](testing-and-debugging.md#headless-runs)

- The script profiler is cumulative for the whole game session. `Script.Profiling.Stop` pauses it, `Script.Profiling.Start` and `Script.Profiling.Restart` resume it, and nothing resets it until the game restarts. To measure one phase, dump with `Script.Profiling.DumpAll` before and after it and subtract the rows (verified 2026-09-25). A new dump rotates older ones to `profiling_roots.N.csv`, so copy the baseline dump out of `logs/` first.
- Each statement the profiler records costs about 0.14 µs, whatever it does (2026-09-02). A scripted effect call is no different: about 0.13 µs on the calling line plus 0.12 µs on the callee's definition line. So the cost of a script is statements per run, times runs per month, times 0.14 µs. Cut statements to save time; inlining effect calls saves almost nothing, and inlining three calls saved under 1 µs of a 20 µs pass.
- On 1.4.9, most of that 0.14 µs is the profiler itself (2026-11-24). It adds about 70 ns of wall time per recorded call, and a leaf row reads at least 14 to 20 ns per call. Each child call adds 65 to 124 ns to its parent's self time, because the child's bookkeeping runs inside the parent's timed window. The child cost depends on the cache state: about 124 ns in a game's first month, and 70 to 95 ns on hot rows later. Real work in a trivial statement is under 8 ns. In one 24-month dump, the profiler was 37% of all self time.
- So profiler milliseconds overstate cheap steps that run many times, by up to about 40x (2026-11-01). Use the profiler to find and rank hot spots, and size real savings with timed A/B game years.
- Self time excludes callees, so file totals count nothing twice. The call count on a definition's own row is its number of runs. The call count of a monthly row gives the number of months in the dump.
- Inside scripted effects, scripted triggers and script values, a row number is not the file line. It is the definition line plus the count of code lines up to the statement, with blank and comment lines skipped. In one file, row 10 was real line 12. Definition lines, on_action files and event files are exact. Confirm a mapping with call counts: a call row's count equals the count on the callee's definition row. All expansions of one `$PARAM$` share one row. Two equal rows on one line are a scope plus a call, so count them once; unequal rows are different roots, so add them. Operators inside a value block, such as `pow` or `multiply`, get their own rows only sometimes. A row read against the wrong line once pinned a 728 ms cost on the wrong statement.
- The profiler charges a vanilla on_action block that merged with a mod's block to the mod's file. In one mod, vanilla's `monthly_country_pulse` work showed on the row of the mod's hook file, so read that row as partly vanilla cost.
- Two observer runs of the same code differ by 3 to 10% per call; vanilla self time alone moved 3.5% between two runs (2026-09-25). So file self totals hide changes of 5 to 20 ms per month. To compare two versions, find each changed effect's row by its call count, and compare Total Time divided by Call Count. In one rewrite an effect went from 88.9 to 71.8 µs per call, while its file's self total moved only 3.6 ms per month.
- An effect run from the console also runs a tooltip description pass over the whole script, which on_actions and events do not run (2026-11-01). That pass skips `change_local_variable`, and inside a big loop its cost grows quadratically. So console wall time is no measure of script cost.

## Tick Task Profiling

Keywords: profiler, tick tasks, engine timing, launch flags, benchmark
Related: [Parallelization vs Serial Execution](#parallelization-vs-serial-execution), [Reading the Script Profiler](#reading-the-script-profiler), [Costs Worth Knowing](#costs-worth-knowing), [Headless Runs](testing-and-debugging.md#headless-runs)

- The launch flag `-profile_ticktasks` times every engine tick task, such as `993_TickTriggerEvents` (on_action and event script), `966_LocationsDailyUpdate` and `941_TradePathMonthlyUpdate`. The game writes the table (name, rate, count, avg_ms, total_ms, peak_lock_ms) to `<user dir>/docs/ticktask_profiling.tsv` only when it closes gracefully. Close it with `taskkill /PID <pid>` without `/F`; a forced kill loses the table. Tables from repeat runs agree within 1 to 2%. The flag itself adds about 20 s of wall time per game year.
- The console command `log_ticktask_performance` says "enabled" but writes no file in 1.4 (1.4.9, 2026-12-08). In a game started with `-profile_ticktasks`, the command toggles the logging off instead (2026-10-07).
- Every monthly engine task runs on the 1st of the month. The game writes no per-day timing log, so per-day engine time has to come from comparing runs over different date ranges. For per-day script time, run `Script.Profiling.Stop`, `Script.Profiling.DumpAll` and `Script.Profiling.Start` once per game day. Each dump is cumulative, and its times are in seconds.
- A minimized game window throttles the game, so wall-clock timings taken while it is minimized are wrong.

## Costs Worth Knowing

Keywords: performance, cost, optimization, loops, iterators, hot path
Related: [pow of Zero Returns 1, and Small Quotients Lose Precision](script/language.md#pow-of-zero-returns-1-and-small-quotients-lose-precision), [Script Values and Math](script/language.md#script-values-and-math), [Parallelization vs Serial Execution](#parallelization-vs-serial-execution), [Reading the Script Profiler](#reading-the-script-profiler), [Tick Task Profiling](#tick-task-profiling), [Headless Runs](testing-and-debugging.md#headless-runs)

- `pow` costs about 0.02 µs per call (measured with `pow = 0.415`, 2026-09-25). Reading a cached result from a global memo costs about 1.75 µs. So compute `pow` where you need it instead of caching it. Measured profiles like this one override older speed rules such as "avoid `pow`".
- Time of one script read, from a headless stopwatch without the profiler (1788 save, 2026-12-18): `modifier:` 0.1 µs, `building_level` 0.2 µs, map read or write 0.2 µs, `building_efficiency` 0.3 µs, `set_variable` 0.3 µs, `building_potential_profit` 0.6 µs, `building_profit` 0.8 µs, `goods_output` 2.0 µs, `food_production` 4.0 µs. The engine computes `goods_output` and `food_production` on each read, so read them once per location.
- When several estates or countries weigh the same buildings in one location, weigh each building once and keep the result in a local map (2026-12-18). Clear the map when a building starts, because a new level changes weights and prices.
- An empty pulse still costs its firing on every location or country it runs for. So when a custom pulse has no work left, comment it out and remove its entry from the engine hook (2026-09-25). Do not leave it empty.
- A `modifier:` check is a direct engine lookup, while a scripted trigger also pays for scope resolution and trigger evaluation. So in hot paths, such as effects and triggers that run per location or per tick, prefer `modifier:` checks. In an on_action that fires for every character or location, put the rare-case filter first. Order the other gates from cheapest: a scope link, a map key lookup, a scope comparison. Then wide checks, such as a 50-way `OR` or a list iteration, run only on the rare path. In one mod, ungated refreshes ran about 25,000 times in 3 years and changed nothing.
- `every_ownable_location = { limit = { has_owner = yes } }` iterates locations once and reads each owner. `every_country` > `every_owned_location` iterates every country and then its locations. The flat form wins only when most ownable locations have an owner. Early in the game the nested form won (2026-11-01). It visited 1,599 countries and 13,590 locations a month, at 35.1 ms. The flat form visited 62,679 locations to find 13,588 owned ones, at 42.7 ms. Also keep the nested form where the country loop caches something on the owner before the location loop.
- `ordered_owned_location` sorts all locations again every time it is called, so a Dijkstra search built on it is O(n²). In one mod it took 0.140 ms per call, while a binary heap stored in variable maps took 0.010 ms.
- Zoom the map fully out for long battle tests *(user)*. Unit and battle icons then stop rendering, and the run goes much faster.
- Prefer `ordered_owned_non_rural_location` over filtering `ordered_owned_location` for urban buildings, banks, and depots, and hoist loop-invariant country or specialization checks outside per-host and per-location loops; in MnT-EU5 profiler runs, switching urban loops to `ordered_owned_non_rural_location` and hoisting 40-way spec checks contributed to ~15 to 22 s/yr CPU savings (measured 1.4.10, 2026-12-08).
- In heavy GUI panels such as `production_lateralview.gui`, replacing a virtualized `fixedgridbox` with non-virtualized `vbox` lists and leaving inactive tabs/modes (`cards`, location-filtered `lists`, `foreign`, `estate`) with ungated `datamodel`s instantiates hundreds of hidden widgets every frame; gate inactive datamodels to 0 items via `DataModelFirst(..., Select_int32(<cond>, '(int32)9999', '(int32)0'))` and replace per-row `is_target_in_global_variable_list` `scripted_gui` scans with O(1) `has_tag` checks on `building_type` `custom_tags` (tested 1.4.9, 2026-12-11).
