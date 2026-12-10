# Testing and Debugging

## Headless Runs

Keywords: headless, no graphics, observer, automated runs, launch flags, game rules
Related: [Parallelization vs Serial Execution](performance.md#parallelization-vs-serial-execution), [Reading the Script Profiler](performance.md#reading-the-script-profiler), [Tick Task Profiling](performance.md#tick-task-profiling), [Costs Worth Knowing](performance.md#costs-worth-knowing), [Launching](#launching), [Console](#console), [Hot Reload](#hot-reload)

How to run EU5 with no graphics, as an observer game that runs a set number of months and then exits. Use it for long simulation runs and A/B tests that need no GUI and no script bridge.

Sources: a community note on running EU5 headless (marked **doc claim** below), and one smoke test on 2026-12-09 with `pdx-game headless` (marked **verified**). Game version 1.4.10.

### The short version

```bash
pdx-game headless start --months 120 --seed 101 --save-at 1340 --save-at 1347-04-01
pdx-game wait <job id> --until-done      # as a background command
pdx-game headless list                   # all runs: state, last NEW YEAR line, folder
pdx-game headless show <name>            # saves and logs folder, mount and error checks
pdx-game headless stop <name>            # kill a run's eu5.exe (never the user's game)
pdx-game headless clean --ended          # list ended runs; add --approved to recycle them
```

- Runs go to `Documents/eu5_headless/<name>/` (`--root` or `PDX_HEADLESS_ROOT` changes it).
- The default mod is the deployed `mod/MEIOU and Taxes`. `--mod PATH` takes any folder with `.metadata/metadata.json`, such as a git worktree. It is repeatable, in load order.
- `--extra=-profile_ticktasks` passes one more eu5.exe argument. Write it with `=`.
- Runs allow country change by default, so you can load a save from a run and play any country. `--rule RULE=SETTING` sets one more rule, for example `--rule ai_aggression=ai_high_aggression`. It is repeatable. See Game rules below.
- The bridge, `effect`, `console`, `run-to` and the GUI commands do not apply. A headless run has no bridge.
- A headless run does not block the user's game or its pdx-game jobs. `game_pid` and `probe` skip the pids of headless runs.

### How it works

1. Each run gets its own user folder. pdx-game writes three files into it:
   - `pdx_settings.json`: autosave never, no welcome screen, no save on exit, maximum tick speed, no frame cap.
   - `playsets.json`: one active playset named Headless, with the mod paths (drive letter, forward slashes, trailing `/`) and the DLC list.
   - `player/game_rules/presets.txt`: one `LastAppliedRules` preset with the run's game rules (see Game rules below).
2. pdx-game starts `eu5.exe` directly from the `binaries` folder (PowerShell `Start-Process`), not through Steam, with these arguments:

   ``` -nographics -nosounds -nopopup -force_text_save -seed=101 -timed_handsoff=<months> [-handsoff_save_at_dates=1340|1347.04.01] -userdir=C:\Users\<you>\Documents\eu5_headless\<name>
   ```

3. The job reads `<userdir>/logs/game.log` every 10 s and prints each `NEW YEAR:` line. When eu5.exe exits, it prints the report of `show`.

The real user folder is never touched. A direct start without Steam rewrites the DLC flags in its playsets.json (see below), so the run must have its own.

### Game rules

Verified 2026-12-09 on 1.4.10 with a 1-month run (`rules-test-1`).

- eu5.exe has no command-line argument for game rules. The only rule argument is `-hourly_ticks`.
- The lobby saves the last rules it applied as the preset `LastAppliedRules` in `<userdir>/player/game_rules/presets.txt`. A `-timed_handsoff` start has no lobby, but it still reads that preset.
- The preset lists setting names only, such as `country_change_allowed`. Each setting name belongs to one rule, so the order does not matter. A rule that the preset leaves out keeps its default.
- The test preset held `country_change_allowed ai_high_aggression`. The save had both in its `game_rules={ setting={ ... } }` block. Every other rule had its default value.
- Without the preset, a run uses the vanilla default `country_change_prohibited`. Then you cannot switch country in a save from the run.

The file, as pdx-game writes it (UTF-8 with a BOM, like the game's own):

```
game_rules_preset={
	name="LastAppliedRules"
	setting={ country_change_allowed }
	ironman=no
}
```

### Flags

| Flag | Purpose | Status |
|---|---|---|
| `-nographics -nosounds` | Null renderer and null audio | verified: ran beside the GUI game |
| `-nopopup` | No crash or assert popups | doc claim |
| `-skip_checksum` | Not used. It makes the game report an incorrect DLC checksum and turn every DLC off | verified 2026-12-09 |
| `-timed_handsoff=<months>` | Observer game for N months, then the game exits | verified with 2 months |
| `-handsoff_save_at_dates=A\|B` | Saves on each date into `<userdir>/save games/` | doc claim |
| `-force_text_save` | Plain text saves | doc claim |
| `-seed=<N>` | Fixed random seed for repeatable A/B runs | doc claim |
| `-loadsavehandsoff=<save>` | Continue headless from a save in `<userdir>/save games/` | doc claim; pdx-game has no option for it, pass it with `--extra` |
| `-profile_ticktasks` | Tick-task profiling output | doc claim |
| `-userdir=<path>` | Own logs, saves, settings and playset for each run | verified |

Doc claims, not tested here:

- Each run uses 0 VRAM and about 5 to 7 GB of RAM.
- A run reaches about 2.0 to 3.4 game years a minute, by CPU.
- Leave out `-debug_mode` in long runs. Its file watcher costs time, and a mod file change during the run can stop the game clock.
- On Linux, Proton's `wine` runs the game with no display. Give each parallel run its own Wine prefix, so the `wineserver` locks do not collide.

### Verified in the smoke test (2026-12-09)

One run: `pdx-game headless start --months 2 --name smoke-2m`, deployed MnT 0.3.0, while the user's GUI game ran. These held:

- eu5.exe started without Steam and ran beside the GUI game. It exited by itself after 2 months. The whole run took 1.2 minutes: about 50 s to load, about 20 s for April and May 1337. Memory mid-run was about 4.5 GB.
- The mod mounted: `successfully matched game version 1.4.10`, and `Mounted Data` lines for `loading_screen`, `main_menu` and `in_game`.
- The game wrote all its files into the run folder (`logs`, `crashes`, `dlc_signature`, and others). The real `playsets.json`, `continue_game.json` and `pdx_settings.json` stayed byte for byte the same.
- The after_lobby gotcha is real: 3585 of 5844 error.log lines were `jomini_scriptvalue.cpp:1965` (`Value of wrong type in 'common/scripted_effects/MnT_wealth_update.txt:6'. Got value of type 'none/any'`). debug.log had `FUNDAMENTALS-WARN ... missing_go=6` lines.
- A 2-month run writes no `NEW YEAR:` line. The first one comes at 1 January 1338.

**The first smoke test had no DLC** (fixed, see the end of this list):

- debug.log: `Steam was not initialized so app id was not added to the dlc_signature file`, then `incorrect checksum for DLC`, and an empty `DLC:` list.
- The game rewrote the run's `playsets.json` with `"isEnabled": false` for all five DLC. The GUI game, started through Steam, lists them as Enabled.
- So a headless run is not the same game as a GUI run. Compare headless runs only with other headless runs.
- Fixed 2026-12-09. Two changes, tested together:
  - pdx-game no longer passes `-skip_checksum`. With it, the game logs `incorrect checksum for DLC` and turns every DLC off, even when Steam initializes.
  - pdx-game sets `SteamAppId=3450310` (and `SteamGameId`) for the started process, through `WSLENV`. Then the `Steam was not initialized` line is gone.
- With both, the run's playsets.json keeps all five DLC enabled. An empty `DLC:` list in debug.log is normal: the Steam-launched GUI game logs it too.

### Check a run

1. The mod mounted: `<userdir>/logs/debug.log` has `Mod MEIOU and Taxes (meiou_and_taxes) version 1.4.* successfully matched` and `Mounted Data: .../MEIOU and Taxes/in_game` (and `main_menu`).
2. The speed: `grep "NEW YEAR:" <userdir>/logs/game.log`.
3. The after_lobby gotcha below: `grep -c "jomini_scriptvalue.cpp:1965" <userdir>/logs/error.log`.

`pdx-game headless show <name>` prints all three.

### M&T gotcha: on_game_started_after_lobby does not fire

Doc claim, with a fix that is NOT applied. The mod change needs the user's approval.

- `-timed_handsoff` skips the lobby. So the game never fires `on_game_started_after_lobby`, and `mnt_on_game_start_after_lobby` does not run. That on_action sets up the Wealth Economy, EPBM, Occupation, Centers and Starting Variance.
- Symptom: thousands of `jomini_scriptvalue.cpp:1965` (`none/any`) errors in `error.log`, and `missing_go=100%` in `debug.log`.
- Proposed fix, from the doc:
  1. Guard `mnt_on_game_start_after_lobby` in `in_game/common/on_action/mnt_wealth_economy_on_actions.txt`, so it runs only once:

     ```pdx mnt_on_game_start_after_lobby = { trigger = { NOT = { has_global_variable = mnt_after_lobby_initialized } } effect = { set_global_variable = mnt_after_lobby_initialized
             # ...existing body... } }
     ```

  2. Call it as a fallback at the top of `on_game_has_started_MnT = { effect = {` in `in_game/common/on_action/MnT_pulse.txt`:

     ```pdx if = { limit = { NOT = { has_global_variable = mnt_after_lobby_initialized } } trigger_event_silently = { on_action = mnt_on_game_start_after_lobby } }
     ```

- With the fix, the doc expects 0 `jomini_scriptvalue.cpp:1965` lines once the game reaches 1338.
- Verify `trigger_event_silently` with `pdx-syntax` before use.

## Script Logging

Keywords: logging, debug_log, error_log, debug.log, format codes
Related: [Logging From Script](#logging-from-script), [Reading error.log](#reading-errorlog)

`debug_log = "PREFIX message"`. Output goes to `logs/debug.log`. Read with `pdx-logs grep PREFIX`. `error_log = "..."` writes to `error.log` and `test_log = "..."` to the test log instead; use `debug_log` for anything with an interpolated value, that is the path proven to work.

Lines are stamped `[HH:MM:SS][source.cpp:NN]: your message`. The timestamp is second-resolution, so to measure wall time from two log lines the work between them must span several seconds.

Reading a variable in a log message:
```
set_local_variable = { name = my_val value = some_trigger }
debug_log = "SGD val=[SCOPE.GetLocalVariable('my_val').GetValue|2]"
```
Format codes: `0` integer, `2` two decimals, `3` three decimals, `%` percent. The format truncates; it does not round (0.12997 with `|3` prints 0.129). When you check logged math, allow one unit of the last printed digit on each value, in one direction only (measured 2026-10-01 on 1.4.0-beta: all 25,883 EPBM split lines fit truncation, 976 do not fit rounding).

`SCOPE.GetLocalVariable` resolves even in a scopeless (`scope_type: none`) on_action, because local variables are chain-wide and not tied to a scope. This is the only reliable way to print a number.

To log a global, copy it into a local first, then read the local:
```
set_local_variable = { name = shown value = global_var:my_global }
debug_log = "SGD total=[SCOPE.GetLocalVariable('shown').GetValue|0]"
```

Country names: `SCOPE.sCountry('scope_name').GetNameWithNoTooltip`. Only engine scope names work (winner, loser, actor). Names saved via `save_temporary_scope_as` resolve to generic "Country".

Rules: inline messages only, no loc keys. Saved scopes, global variables, and `Root.GetVariable` silently fail, which is why a global has to be copied to a local first. `This.GetName` fails. `ROOT` itself returns nullptr (`Promote 'ROOT' returned nullptr`), so `[ROOT.GetCountry.GetDebugTag]` prints empty and can drop the whole line; log the country with `[THIS.GetCountry.GetDebugTag]` from a point where THIS is the country, and a character with `[THIS.GetCharacter.GetID]` / `GetNameWithNoTooltip`.

Printing game object identity (location keys, country tags):
```
debug_log = "MY_PREFIX loc=[THIS.GetLocation.GetTag] owner=[THIS.GetLocation.GetOwner.GetDebugTag]"
```
`GetTag` returns the definition key (`paris`, `london`). `GetDebugTag` returns a country's tag with index (`FRA (42)`). The `.GetLocation` step is always required, even when THIS is already a location; the data-binding layer does not infer it from scope type. These are data-binding expressions, not localization keys; they resolve inline in `debug_log` strings.

A local set only to be logged draws a `Variable 'x' is set but is never used` warning, because interpolation into a log string does not count as a use. It is harmless and expected.

Logging every location every month is fine for the engine. One line per owned location plus one per estate present is about a hundred thousand lines and fifteen megabytes a month, so a fifty year run is several gigabytes. Write every field as `key=value`, filter the lines with `grep -o`, and parse them in one streaming pass; loading the whole run into memory does not scale. `MnT-EU5 Development/in_game/common/scripted_effects/MnT_wealth_debug_log.txt` is a worked example that is kept in the repo detached from runtime.

## Logging From Script

Keywords: logging, debug_log, error_log, log text, data functions in logs, probes
Related: [Local Variables](script/language.md#local-variables), [Variables and Scopes](script/language.md#variables-and-scopes), [Rules That Fail Silently](script/language.md#rules-that-fail-silently), [Texticons](script/localization.md#texticons), [Localization](script/localization.md#localization), [More Localization Facts](script/localization.md#more-localization-facts), [Script Logging](#script-logging), [Reading error.log](#reading-errorlog)

- In `debug_log` and `error_log` text, only `SCOPE.*` data functions work reliably; `[This.GetName]`, `[ROOT.GetTag]` and `[scope:x.GetTag]` fail. `error_log` also accepts `THIS`, `ROOT` and `PREV` promotion; `debug_log` does not resolve saved or temporary scopes or `SCOPE.GetCountry`.
- Read a local variable with `[SCOPE.GetLocalVariable('name').GetValue|fmt]`. `SCOPE` is a literal keyword, and it works in any scope. `GetVariable` (non-local) does not work in `error_log`.
- For a location, promote first: `[THIS.GetLocation.GetTag]` prints the key. `GetId` and `GetKey` print the numeric id (the 1-based position in `definitions.txt`).
- Log text goes through the loc parser. A colon splits it ("Data error in loc string").
- `debug.log` does not rotate, writes in batches, and also gets every `error_log` line. Reread before you decide nothing printed.
- A probe `if = { limit = { X } } debug_log = "..."` closes the `if` before the log, so it always prints. Put the log inside, and run a negative control.

## Reading error.log

Keywords: error.log, errors, noise, vanilla errors, line numbers, warnings
Related: [Script Logging](#script-logging), [Logging From Script](#logging-from-script)

- A "Script system error" line points roughly at the line after the last executed effect, not at the failing trigger, which can be many lines away. The reported line is often blank.
- Noise you can ignore: "Load Save Errors Detected ... Failed to read key reference" (every run, new games too), `levy_setup.cpp:154` ("not a valid definition to copy from"), `jomini_eventmanager.cpp:136` (event ID 0), `pdx_persistent_reader.cpp:289`, "Arena AudioArena size is too small", "Missing Icon for Modifier", and in observer games four "untyped trigger ... Country (---)" lines each time a location window opens.
- Console effects add errors that real script does not show (extra map and "variable not set" errors).
- To silence "set but never used" warnings for variables that only the GUI reads, put an event that never fires in the mod. In it, multiply each variable by 1 to count as a read, set it to count as a write, and compare a flag with `local_var:x = flag:y`.

## Hot Reload

Keywords: hot reload, crash, hang, deploy while running, relaunch
Related: [Clausewitz/Jomini GUI Layout Reference](gui/layout.md#clausewitzjomini-gui-layout-reference), [GUI Layout](gui/layout.md#gui-layout), [More Layout Facts (EU5)](gui/layout.md#more-layout-facts-eu5), [More Data Binding Facts](gui/data-binding.md#more-data-binding-facts), [Headless Runs](#headless-runs), [Launching](#launching), [Console](#console)

- The game hot reloads changed files in the deployed mod folder by itself. Forcing a reload (console `reload gui` or `reload loc`) is never needed and can crash the game, especially during loading.
- Safe to hot reload: GUI, loc (existing files), effects, scripted triggers.
- Quit, deploy and relaunch for: script values (rewriting one, even with identical bytes, hangs the game), new or removed database entries (static and auto modifiers, scripted GUIs), data binding macros, building types and ages (crash), on_actions (do not reload, and one reload crashed), resolutions, new loc files, new scripted widget entries, and setup data.
- Reload order within one deploy is not guaranteed. A caller that reloads before a new scripted trigger it uses logs "Unknown trigger type" and drops the call, and an empty `enabled` or `is_shown` then counts as true. A map mode that reloaded before its new script value misparsed and crashed the game.
- Deleting a file the game has loaded hangs the game, and the game never reloads a file it saw deleted. A folder wipe removes files; a hot reload replaces a changed file in place.

## Console

Keywords: console, commands, effect command, game speed
Related: [Headless Runs](#headless-runs), [Launching](#launching), [Hot Reload](#hot-reload)

- Give one `effect` with all statements inside. Several pasted `effect` lines run as one command and fail ("Unknown effect effect"). Other pasted blocks also run as one command and do nothing.
- `effect <script>` needs no wrapper. Target a fixed country with `c:TAG`.
- `tick_day N` sometimes advances about 2N hours. Check the date.
- The fastest game speed is 5 in 1.4 (it was 7 in 1.3).

## Launching

Keywords: launch, launch flags, load save, Steam, DLC, debug_mode
Related: [Script Value Breakdown Rows Only See the Script Scope](script/language.md#script-value-breakdown-rows-only-see-the-script-scope), [More Data Binding Facts](gui/data-binding.md#more-data-binding-facts), [Headless Runs](#headless-runs), [Console](#console), [Hot Reload](#hot-reload), [Saves](#saves), [Setup Files](systems/map-and-setup.md#setup-files), [Multiplayer "Mismatching Mods"](#multiplayer-mismatching-mods)

- `eu5.exe -debug_mode -nosounds -loadsave=<save name without .eu5>` loads a save at once. It opens on the save's last country.
- Since 1.4.1, `-play=TAG` starts as that country, paused, with no lobby.
- A launch outside Steam cannot verify Steam DLC and turns those DLC off in every playset in `playsets.json`. `steam.exe -applaunch 3450310 <args>` starts it through Steam.
- A leftover `crashhelper.exe` blocks the next Steam launch.
- The Account Linking dialog can need 3 to 5 clicks on No.
- The "missing key" 0.00 rows in script value tooltips appear only with `-debug_mode`: one per undescribed math step inside a `desc` block.
- Defines are not stored in saves, so a define A/B test can branch from one save.

## Saves

Keywords: save files, save parsing, location ids
Related: [Setup Files](systems/map-and-setup.md#setup-files), [Multiplayer "Mismatching Mods"](#multiplayer-mismatching-mods), [Launching](#launching)

- A value of exactly 0 is saved with no `identity=` line. Other values are fixed point x100000 in `identity=`; negatives are 64-bit two's complement.
- Location ids in a save are 1-based indexes into the metadata `locations={...}` list.

## Multiplayer "Mismatching Mods"

Keywords: multiplayer, checksum, mismatching mods, join, host, lobby
Related: [Saves](#saves), [Setup Files](systems/map-and-setup.md#setup-files), [Launching](#launching)

- The mods checksum is built by a scan that starts when a game loads and takes about 10 s. Until a first game is loaded, the checksum is empty.
- The host saves its checksum when it clicks "Open For Multiplayer". The joiner computes its own at Join. If one side has scanned and the other has not, the join fails with "mismatching mods".
- Fix: the joiner loads any game, waits for the map plus about 10 s, returns to the menu and joins. The host opens the lobby 15 s or more after its map appears.
- The DLC checksum ignores ownership and playset state.
