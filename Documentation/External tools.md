# External tools

- [pdx-toolkit](https://github.com/mikejaklitsch/pdx-toolkit) - An overview of every tool below, plus the MCP server and hooks that connect them to AI coding agents, so an agent works with the same tools a person does.

## Mod tools

- [pdx-syntax](https://github.com/mikejaklitsch/pdx-syntax) - Looks up every effect, trigger, scope link, modifier and on_action the game accepts, and the scopes each one works in, built from the game's own documentation dumps. You can check a name before you write it, instead of finding out in game.
- [pdx-nav](https://github.com/mikejaklitsch/pdx-nav) - Finds definitions, references, callers and variable reads and writes across the mod and the vanilla game files, and draws the mod's dependency graph. Questions like "where is this defined and what uses it" take one command, and a rename reaches every reference at once.
- [pdx-format](https://github.com/mikejaklitsch/pdx-format) - Formats script files and checks brace balance, with a VS Code extension. It points at the exact brace that breaks a file, so a broken file is found before the game reads it.
- [pdx-gui](https://github.com/mikejaklitsch/pdx-gui) - Edits .gui files by named block instead of by counting braces, and checks that the file comes back byte for byte. Changes to interface files thousands of lines long stay small and safe.
- [pdx-lint](https://github.com/mikejaklitsch/pdx-lint) - Runs the mod's own checks on the files that changed since the last clean run, so mistakes are caught before a deploy.
- [pdx-deploy](https://github.com/mikejaklitsch/pdx-deploy) - Copies the development folder to the folder the game reads, only the changed files and only after pdx-lint passes. The game always runs the latest checked files, and a deploy into a running game stays safe.
- [pdx-audit](https://github.com/mikejaklitsch/pdx-audit) - Finds the parts of the mod a game patch changed or broke and ranks them, keeps every game version in git, and merges the patch while keeping the mod's own edits. Updating to a new patch starts from a ranked list instead of a full diff. It has a desktop app and a command line.
- [pdx-logs](https://github.com/mikejaklitsch/pdx-logs) - Reads the game's rotated error logs as one stream, keeps only the current session, and groups repeated errors by importance. The errors from the last run are easy to find, and the ones that matter come first.
- [pdx-game](https://github.com/mikejaklitsch/pdx-game) - Controls a running game from the command line: runs script effects and console commands, pauses, runs to a date, saves, profiles and takes screenshots, and can run the game without graphics. Tests and long runs can be scripted from start to finish.
- [pdx-profiling](https://github.com/mikejaklitsch/pdx-profiling) - Turns the game's script profiler dump into a short report grouped by mod and system, with a before and after compare. It shows which scripts slow the game down and whether a change made them faster.
- [pdx-maint](https://github.com/mikejaklitsch/pdx-maint) - Keeps a registry of a mod's tools and systems: which generated files are stale or edited by hand, and the notes and open issues for each system. Whoever changes a system sees its history first.
- [pdx-utilities](https://github.com/mikejaklitsch/pdx-utilities) - The shared library behind the tools above: a script parser that understands comments and strings, Windows and WSL path handling, and file reading and writing that keeps the encoding. Every tool reads and writes mod files the same way.

## Reverse engineering

- [deep-research](https://github.com/mikejaklitsch/deep-research) - Reads the game executable through the `rk` command: disassembly, Ghidra decompiles, reference scans, emulation of single functions and Frida probes on the running game. It finds the engine rules the game's script cannot show, such as hidden defines and formulas, and checks them against the running game.
