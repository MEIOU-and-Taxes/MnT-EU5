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

### Linux / Proton without Steam or a display (exe 1.4.10, verified 2026-12-09)

- `eu5.exe` ships a compiled-in null graphics backend (`CGfxNullMasterContext` selected in `contextowner.cpp` when `HasGraphics()` at `0x140c90c30` sees `-nographics`), a null audio engine (`HasSound()` at `0x140c90e60` on `-nosounds`), and does not import `SteamAPI_RestartAppIfNecessary`.
- On Linux, invoke Proton's `files/bin/wine` directly with `unset DISPLAY WAYLAND_DISPLAY`, `WINEFSYNC=1`, and `WINEDEBUG=-all` to run pure simulation with 0 VRAM, no display server, and no Steam client.
- Verified flags for parallel isolated A/B runs: `-nographics -nosounds -nopopup -skip_checksum -force_text_save -loadsavehandsoff="start_save.eu5" -timed_handsoff=1200 -handsoff_save_at_dates="1625.01.01|1650.01.01|1675.01.01|1700.01.01" -userdir="Z:/path/to/run/userdir"`, each with its own Wine prefix (`WINEPREFIX`) and `userdir` (tested 1.4.10, 2026-12-09 to 2026-12-11).

## Script Logging

Keywords: logging, debug_log, error_log, debug.log, format codes
Related: [Logging From Script](#logging-from-script), [Reading error.log](#reading-errorlog)

`debug_log = "PREFIX message"`. Output goes to `logs/debug.log`. Read with `pdx-logs grep PREFIX`. `error_log = "..."` writes to `error.log` and `test_log = "..."` to the test log instead; use `debug_log` for anything with an interpolated value, that is the path proven to work.

The game writes debug.log in blocks of a few KB, and it cuts each line at about 1,024 characters. So the last lines of a quiet game can stay unwritten for minutes. To push a line out at once, log a few more lines of about 1,000 characters after it: four were enough in a test (exe 1.4.10, 2026-12-16).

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

- Log text in `debug_log` and `error_log` sees `THIS`, `SCOPE` and `PREV` as plain scope objects, not as a location or a country. So a typed function called on them directly, such as `[This.GetName]`, `[This.GetTag]` or `[ROOT.GetTag]`, logs a data error or prints nothing. Saved scopes such as `[scope:winner.GetTag]` fail the same way. Use `SCOPE.*` functions such as `[SCOPE.GetLocalVariable('x').GetValue|0]`, or promote the scope with a typed getter first, such as `[THIS.GetLocation.GetNameWithNoTooltip]`. To log another object, enter its scope first and log from there.
- `error_log` also accepts promotion from `ROOT` and `PREV`, for example `[ROOT.GetCountry.GetNameWithNoTooltip]` and `[PREV.GetGoods.GetNameWithNoTooltip]`, and `[GetCurrentYear]` works with no scope prefix. In `debug_log`, saved and temporary scopes and `SCOPE.GetCountry` do not resolve.
- Log text cannot follow scope links or read plain variables, so a number reaches the log only through a local variable. Copy the value first with `set_local_variable = { name = log_val value = owner.var:some_var }`, then print it with `[SCOPE.GetLocalVariable('log_val').GetValue|fmt]`. Write `SCOPE` literally; it works in any scope. The non-local read `GetVariable` does not work in `error_log`.
- For a location, promote the scope first. `[THIS.GetLocation.GetTag]` prints the script key, such as `stockholm`, so use it to identify the location. `[THIS.GetLocation.GetId]` and `[THIS.GetLocation.GetKey]` both print the numeric id instead (Stockholm = 1). The id is the 1-based position of the location in vanilla `in_game/map_data/definitions.txt`, counted through the leaf lists in file order (verified 2026-09-13). Without the `.GetLocation` step, location functions fail: `[THIS.GetNameWithNoTooltip]` failed, and terrain reads printed blank.
- Log text goes through the localization parser, which treats `:` as a separator. So a colon in the string, as in `"FOO:BAR:[GetName]"`, splits it, and the game logs "Data error in loc string". Separate fields with `|` or spaces instead.
- `debug.log` does not rotate, and the game copies every `error_log` line into it as well. `error.log` rotates under heavy output and loses lines, so write test data with `debug_log` and read it from `debug.log`. The game writes `debug.log` in batches, so a new line can lag; read the file again before you decide that nothing printed. On long runs, copy the data lines out every few seconds and empty `debug.log` once it passes about 256 MB.
- A test written `if = { limit = { X } } debug_log = "..."` closes the `if` before the `debug_log`, so the line prints whether X is true or not. Write `if = { limit = { X } debug_log = "..." }` instead. Before you trust the result, run a negative control: a case that must print nothing.
- Placing `debug_log` inside an event `option = { }` block leaks the log text into the option's visible UI tooltip; keep `debug_log` in `immediate`, `after`, or outside option blocks (tested 1.4.10, 2026-12-10).

## Reading error.log

Keywords: error.log, errors, noise, vanilla errors, line numbers, warnings
Related: [Script Logging](#script-logging), [Logging From Script](#logging-from-script)

- A "Script system error" line points roughly at the line after the last effect that ran, not at the failing trigger. The failing code can be dozens of lines away, even in a later `limit`, and the reported line is often blank. Execution paths differ between runs, so one file can report different lines in different runs. To find the real site, list every place that uses the link or target in the error, such as every `province =` read. Then rule them out by their guards.
- Reading a scope link on a scope that lacks it logs three lines together. They are "Event target link 'X' returned an unset scope", "Invalid X from scope" and "Invalid left side during comparison 'X'". A common case is `province` on a sea or wasteland neighbor inside `any_neighbor_location` or `every_neighbor_location`. Guard the read with `exists = <link>` before the comparison. Triggers in a `limit` stop at the first false one, in written order, so a guard placed earlier protects the reads after it.
- Some error.log lines are noise that says nothing about your mod. A vanilla run with no mods (1.2.0) logs three of them. `levy_setup.cpp:154` ("'X' is not a valid definition to copy from") comes once per vanilla levy unit. `jomini_eventmanager.cpp:136` says "'0' is not a valid event ID, can't be <= 0". `pdx_persistent_reader.cpp:289` ("Failed to read key reference") comes in blocks of about 40 lines. "Arena AudioArena size is too small" also appears in runs without the mod under test, and it did not cause a crash. "Missing Icon for Modifier" only means that a modifier type has no icon entry.
- "Load Save Errors Detected ... Failed to read key reference" (`gamestate.cpp`) is a vanilla bug. It fires on every run, new games included, whatever mod build is deployed. It sometimes names mod content in its key list; that still does not make it a mod error.
- In observer games, error.log gets four lines of `Script system error! untyped trigger [ Scoped object of type 'country' is not valid (Country 'Country' (---)) ] Script location: <unknown>:0` each time a location window opens. Unmodded observer games log the same count, and a game played as a country logs none (tested 2026-12-03). So the vanilla GUI evaluates something on the missing player country. If the line appears in a played game, it is new and worth tracing.
- Effects run from the console log errors that the same script does not log in normal play (1.4.0-beta, 2026-10-01). Examples are extra map errors and "variable not set" errors. To test map behavior, put the script in a hidden event and fire that event from the console, instead of running the effect inline. The console also logs errors for branches that the run does not take (tested 2026-12-11). A test on_action works the same way as a hidden event. Hot reload does not load a new on_action file, so add the test on_action to a file the mod already has.
- The engine checks variable names statically. It warns "set but never used" or "used but never set" when script has no matching read or write. Reads from the GUI or the console do not count, so a variable that only the GUI reads gets the warning. To silence these warnings, keep one event in the mod that never fires. In it, multiply each variable by 1 to count as a read, and set it to count as a write. Compare a flag with `local_var:x = flag:y`, and use `save_scope_as` for scopes that the GUI saves. A name that only the GUI or the console reads needs both a set and a `has_*_variable` read in that event.

## Hot Reload

Keywords: hot reload, crash, hang, deploy while running, relaunch
Related: [Clausewitz/Jomini GUI Layout Reference](gui/layout.md#clausewitzjomini-gui-layout-reference), [GUI Layout](gui/layout.md#gui-layout), [More Layout Facts (EU5)](gui/layout.md#more-layout-facts-eu5), [More Data Binding Facts](gui/data-binding.md#more-data-binding-facts), [Headless Runs](#headless-runs), [Launching](#launching), [Console](#console)

- The game hot reloads a changed file in the deployed mod folder by itself. A forced reload with the console commands `reload gui` or `reload loc` is never needed, and it can crash the game. On 2026-10-15 the two commands caused an access violation. A forced reload while the game was still loading crashed it too. Edits made directly in the deployed mod folder reload most reliably *(user)*; copy them back to the source mod afterwards.
- Every file copied into the deployed mod makes the game reload and re-validate all script. The game freezes while it reads hundreds of files. Each reload shows in error.log as a new "set but never used" pass. So copy all changed files in one batch, and wait for the reload to finish. Do not copy or send commands again in a retry loop.
- These hot reload safely: GUI panel files, localization in existing files, scripted effects and scripted triggers.
- Some changes hang the game during a hot reload, so quit, deploy and relaunch for them. Rewriting any `script_values` file hangs the game within seconds, even with identical bytes, and two cores stay busy for minutes (2026-11-27). New or removed database entries, such as static modifiers, auto modifiers, scripted GUIs and bureaucracy types, hang it the same way (2026-10-08). One such deploy logged 8,757 "Adding trigger after PostInitAndValidate" lines and then nothing (2026-11-25).
- Other changes crash the game a few seconds after their reload, so quit, deploy and relaunch for them too. Data binding macros crashed it with an access violation in a worker thread, 3 to 5 s after the reload (2026-11-29). Building types and ages crashed it after 8 s (2026-12-05). An on_action file crashed it 3 s after its reload, once time ran (2026-10-15). A shared GUI type file, `gui/shared/cards.gui`, crashed it about 7 s later (2026-10-16).
- Some changes do not take effect until a relaunch. On_action edits do not hot reload (2026-09-27). A changed resolution file keeps its old version (2026-11-01). A changed top-level window file, `international_organizations_view.gui`, left every view of that window blank (2026-10-16). New localization files, new scripted widget entries and setup data also need a relaunch.
- During a reload, a script value cannot read a value defined later in its own file. The game logs "Cannot read [x] as a script value". Define helper values above the values that use them.
- The game reloads the files of one deploy in no fixed order, and a caller never reloads again by itself. So when a new scripted trigger arrives together with its callers, a caller can reload first, log "Unknown trigger type", and drop the call. An empty `enabled` or `is_shown` then counts as true: in one mod every icon showed as selectable, and ineligible actions became clickable (2026-09-22). After such a deploy, check error.log for "Unknown trigger type" or "Unknown effect type" in the same second. If it is there, save each caller again so it reloads, and confirm the error does not repeat. In one case a map mode reloaded before its new script value, misparsed, and crashed the game (2026-10-03). Script values need a relaunch anyway, so relaunch for that change.
- Deleting a file that the game has loaded hangs the game at once. Deleting a static modifier, an auto modifier, a script value and a scripted GUI did this (2026-10-08). The game also never reloads a file that it saw deleted, even after the file comes back. A copy that wipes the deployed folder deletes every file under it, and one such wipe crashed a running game (2026-09-22). A hot reload, in contrast, replaces a changed file in place. So update deployed files in place, and delete them only with the game closed.

## Console

Keywords: console, commands, effect command, game speed
Related: [Headless Runs](#headless-runs), [Launching](#launching), [Hot Reload](#hot-reload)

- The console reads a paste as one command, whatever its line breaks, and it has no length limit. So several pasted `effect` lines run as one command and fail with "Unknown effect effect". Other pasted blocks, such as several console commands, also run as one command and silently do nothing. Put all statements inside one `effect`, and enter other commands one at a time.
- `effect <script>` needs no wrapper block. To act on a fixed country, open it with `c:TAG = { ... }`.
- `tick_day N` sometimes advances about 2N hours instead of N days (2026-09-28). Check the date after it.
- The fastest game speed is 5 in 1.4. In 1.3 it was 7.

## Launching

Keywords: launch, launch flags, load save, Steam, DLC, debug_mode
Related: [Script Value Breakdown Rows Only See the Script Scope](script/language.md#script-value-breakdown-rows-only-see-the-script-scope), [More Data Binding Facts](gui/data-binding.md#more-data-binding-facts), [Headless Runs](#headless-runs), [Console](#console), [Hot Reload](#hot-reload), [Saves](#saves), [Setup Files](systems/map-and-setup.md#setup-files), [Multiplayer "Mismatching Mods"](#multiplayer-mismatching-mods)

- `eu5.exe -debug_mode -nosounds -loadsave=<save name without .eu5>`, started from the game's `binaries` folder, loads a save at once (2026-09-29). The game opens on the save's last played country, which is France in observer saves. Run the console command `observe` and pause before a test.
- Since 1.4.1, `-play=TAG` starts the game directly as that country, paused, with no lobby (2026-10-14). A launch script that waits for the lobby before it switches to observer mode therefore waits forever.
- A launch outside Steam cannot initialize Steam, so the game cannot verify Steam DLC such as Sacred Sites and Fate of the Phoenix. It then sets `"isEnabled": false` for that DLC in every playset in `playsets.json`. Start the game through Steam with `steam.exe -applaunch 3450310 <args>` to keep the DLC on. Do not edit `playsets.json` by hand.
- A leftover `crashhelper.exe` process blocks the next Steam launch. Close it first.
- The Account Linking dialog after launch can need 3 to 5 clicks on No before it closes (2026-10-17). While it shows, script commands sent to the game wait and time out, so dismiss it first.
- The "missing key" rows with 0.00 in script value tooltips, for example on building max level, come only from `-debug_mode`. The exe adds them only when that flag is set (1.4.9, 2026-11-23). It adds one row for each undescribed math step inside a `desc` block, when the step runs while the block total is not zero. The first step in a block makes no row. Players never see these rows, so they are not a mod bug. Check in a game without `-debug_mode` before you change any script for them.
- Defines are not stored in saves. So a test that compares two define values can start both runs from one save.
- Two mod folders under `mod/` sharing the same `"id"` in `.metadata/metadata.json` collide in the in-game mod list (seen 1.4.10, 2026-12-05).

## Saves

Keywords: save files, save parsing, location ids
Related: [Setup Files](systems/map-and-setup.md#setup-files), [Multiplayer "Mismatching Mods"](#multiplayer-mismatching-mods), [Launching](#launching)

- A variable or map value of exactly 0 is saved as `data={ type=value }` or `value={ type=value }`, with no `identity=` line. Other values are fixed point, multiplied by 100000, in `identity=`; negatives are 64-bit two's complement. So a save parser that keeps only entries with an `identity=` line drops every zero value. One such parser dropped every location with a value of 0 and reported 2523 gaps that did not exist (2026-10-07). Read a value block with no `identity=` as 0, and keep its key.
- Location ids in a save are 1-based indexes into the metadata `locations={...}` list. The top-level section is `locations={` with a nested `\tlocations={`, and country entries sit at indent 0 inside `countries={`.
- In `-force_text_save` text saves, top-level sections terminate at `\n}\n[a-z][a-z0-9_]*={`; inside `locations={`, `population={` is a nested block (not a scalar float); inside `building_manager={`, `missing={ demand=... }` with no `good=val` lines inside indicates zero missing inputs (verified 1.4.10, 2026-12-10).

## Out of Sync Check

Keywords: multiplayer, out of sync, OOS, desync, checksum, RANDOM_COUNT, RANDOM_SEED, taskthreads, force_serial_tick_tasks, determinism
Related: [Multiplayer "Mismatching Mods"](#multiplayer-mismatching-mods), [Launching](#launching)

- Each machine runs the daily AI tasks and executes the AI's commands locally (decoded: tick loop 0x143002b30, 0x1441035b0, 0x142fec540). So every machine must compute the same results.
- By default the check compares only two numbers of the global random generator, RANDOM_COUNT and RANDOM_SEED (decoded: 0x142fe58f0). A difference in script variables stays hidden until it changes how often the game draws a random number.
- The launch options `oos_bias`, `oos_levies` and `oos_modifiers` add more checksums. The exe describes them so; nobody has tested them.
- To test script for thread timing on one PC, run the same save twice, once normally and once with `-force_serial_tick_tasks`, save on the same date and compare the text saves. The mod gave 0 different lines in 52.6 million after 4.5 months, and a deliberate race gave 10 (tested 2026-12-21, 1.4.10). This does not test the network or the interface.

## Multiplayer "Mismatching Mods"

Keywords: multiplayer, checksum, mismatching mods, join, host, lobby
Related: [Saves](#saves), [Setup Files](systems/map-and-setup.md#setup-files), [Launching](#launching)

- The game builds the mods checksum with a scan that starts when a game loads and takes about 10 s. Until a first game has loaded, the checksum is empty.
- The host saves its checksum when it clicks "Open For Multiplayer", and the joiner computes its own when it clicks Join. So if one side has finished its scan and the other has not, the checksums differ and the join fails with "mismatching mods".
- To avoid this, the joiner loads any game, waits for the map plus about 10 s, returns to the menu and then joins. The host opens the lobby at least 15 s after its map appears.
- The DLC checksum does not depend on which DLC a player owns or which DLC the playset enables.
