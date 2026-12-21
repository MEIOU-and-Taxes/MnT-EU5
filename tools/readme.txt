When running any script, make sure the working directory is a child of `tools` (or a sibling of `shared` folder)


Launchers
=========
Double-click the .bat files in Windows to run them. They need Python3. The two window launchers offer
to install Python if it is missing.

MnT Building Setup.bat
    Opens the building setup window. It sets the starting level of each building type in each
    location, from settings for pops, development, terrain and location rank. Apply writes the
    setup files in main_menu/setup/1337. Apply Dry Run shows what would change and writes nothing.
    Gather Foundational Building Setup Data starts the game once to record the buildings each
    location has in the base game. Do this again after a game patch.

MnT Provisions.bat
    Opens the provisions methods window. It sets the recipe and food amount of each production
    method that makes provisions, and the provisions in army maintenance. Apply writes the building
    files and army_demands.txt, and saves a backup first.

MnT Unit Maintenance.bat
    Opens the unit maintenance window. Each unit type uses a maintenance demand, and any number of
    unit types can share one. The window sets each demand's goods and food, and each unit type's
    demand, manpower and sailors. Apply writes the goods demands, the unit type changes and the
    maintenance prices. Land unit gold follows the value of the goods. Run Apply again after you
    change a goods price.


The generators from a terminal
==============================
generators.py reads and changes what the generator windows do. Only the step that starts the game to
gather new setup data needs the building setup window. On Windows write py in place of python3.

    cd tools/generators_from_game_data/generators
    python3 generators.py GENERATOR COMMAND

GENERATOR is provisions, buildings, units or credit. rgo-setup, rgo-levels and profit-table run the
three scripts that have no window. credit writes only its own output folder, so it has no report and
no backups.

Read
    list                  each section with its result, such as a method's profit or a unit's cost
    show NAME --json      the settings and results of a section, a building or a production method
    names KIND            the names that settings accept. "names settings" lists what each setting takes
Change
    diff EDITS            every line that apply would change. It writes nothing
    report EDITS          the generator's own report. It writes nothing
    apply EDITS           writes the edits and the generated files, with a backup
    backups, restore N    lists the backups, and undoes to one
Other
    import                provisions and units: reads the game files into the settings
    game-data             buildings: how old the saved game data is

Edits are options such as --set, and "generators.py provisions apply --help" lists them all. No command
remembers the edits of an earlier one, so give apply the same edits as diff:

    python3 generators.py provisions diff  --set general.food_per_unit.wheat=13 --pop nobles.total=9
    python3 generators.py provisions apply --set general.food_per_unit.wheat=13 --pop nobles.total=9
    python3 generators.py units diff --good artillery_maintenance.cannons=1.2
    python3 generators.py buildings diff --set RGO_building_alum.level_ceiling=2
    python3 generators.py credit apply --set general.buildings.mason=yes

A command with a problem prints it and ends with exit code 1.
