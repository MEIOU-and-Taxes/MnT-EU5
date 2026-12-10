# Script Language

## Rules That Fail Silently

Keywords: silent failure, no error, gotchas, variable map, quotes, parameters, math, change_variable, local variables
Related: [Variable Maps and Lists](#variable-maps-and-lists), [Variable Maps](#variable-maps), [Parameters in Variable Map Names](#parameters-in-variable-map-names), [Variable Maps in GUI Data-Binding](../gui/data-binding.md#variable-maps-in-gui-data-binding), [Quoted Function Call Plus Floor in One Value Block](#quoted-function-call-plus-floor-in-one-value-block), [Script Values and Math](#script-values-and-math), [Local Variables](#local-variables), [Variables and Scopes](#variables-and-scopes), [Logging From Script](../testing-and-debugging.md#logging-from-script), [Parameters and Macros](#parameters-and-macros)

Each of these gives no error, or an error far from the cause.

- `add_to_variable_map` takes only a simple value: a number, a variable or a scope. A math block in `value` is ignored ("Failed to read 'multiply' for 'add_to_variable_map'"). Compute it into a local variable first.
- In the `value` of a map write, `value = scope:x` after `save_temporary_value_as` inserts an empty scope ("Tried to insert an empty scope value into a map") and writes nothing. Use `value = local_var:x`. `scope:x` from `save_temporary_value_as` is fine in script value math (`multiply = scope:x`).
- `$param$` does not expand inside a quoted call. `"local_relative_estate_power(estate_type:$estate$_estate)"` passes the literal text `$estate$`. Unquoted tokens, variable names and map names expand fine.
- Quotes mean "function call with an argument". `"estate_power(estate_type:X)"` needs them. `building_type:X.building_base_cost_in_gold`, `province.var:x` and `modifier:x` must not have them.
- No inline math on the right side of a comparison. `value > some_var + 1` does not add. Store the sum in a local variable, then compare.
- `scope:X.local_var:y` and `prev.local_var:y` return 0. Read `local_var:y` with no prefix.
- `change_variable` has no `value` parameter. Write `change_variable = { name = x add = y }`. The operations are add, subtract, multiply, divide, modulo, min and max. The same form works for `change_local_variable` and `change_global_variable`. A math block inside `add` is fine: `add = { value = prev.pop_size multiply = 1000 }`.
- One wrong parameter name kills the whole effect that contains it. "Failed to read 'value' for 'change_variable'" showed up as accruals frozen at zero far away.
- `add_to_variable` and `subtract_from_variable` do not exist (1.4.1, "Unknown effect").
- Duplicate definitions and wrong names do nothing at run time, with no error. A name collision shows up only when something breaks.

## Variables and Scopes

Keywords: variables, local variables, global variables, scope, prev, this, save_scope_as, expiry, variable-holding scopes
Related: [Local Variables](#local-variables), [Rules That Fail Silently](#rules-that-fail-silently), [Logging From Script](../testing-and-debugging.md#logging-from-script), [Markets Cannot Hold Variables](#markets-cannot-hold-variables), [Prices, Demand and Markets](../systems/economy.md#prices-demand-and-markets)

- Plain variables (`set_variable`, `var:`) live on a scope object, persist in the save, and can be read across scopes (`scope:X.var:y`).
- Local variables (`set_local_variable`, `local_var:`) live on no scope. One pool serves the whole effect chain and empties when the chain ends. Each monthly pulse is a fresh chain, so state that must last between ticks needs a plain or global variable.
- A local variable set inside `prev = { }` or a child block can be read bare inside a sibling `scope:other = { }` block of the same effect. Locals also pass into called scripted effects in the same execution.
- One project saw `change_local_variable` fail inside an `if` that scoped into `owner`. If a local seems lost after a scope switch, lift it with `save_temporary_scope_value_as`.
- `save_scope_as` scopes persist across loop iterations of the same chain.
- `change_variable`, `change_local_variable` and `change_global_variable` do nothing on an unset variable. The variable stays unset, and the log gets "Variable not of the 'value' scope type. Type: empty". Set it first with `set_variable`.
- `set_variable` and `set_global_variable` take `days`, `months` or `years` for expiry. A global with `days = 25` works as a once-a-month cache.
- Variable names cannot contain dots. Use underscores.
- These scopes hold variables: cabinet, character, colonial_charter, country, culture, disaster, dynasty, international_organization, location, province, rebel, religion, active_situation, unit, war. Combat does not. Markets do not (see "Markets Cannot Hold Variables").
- A destroyed country keeps its variables. If it is released again, the old (stale) values come back.
- `prev` is the scope the current effect was called from. It is not a stack that iterators push onto. Use it only right after the scope switch it refers to. `prev.prev` inside `while` loops is unreliable ("Link 'prev' is a global link but follows a 'prev' link"); save the scope instead.
- `this` and `prev` do not work as arguments of a quoted call (`"prev.goods_output(this)"` errors every time). A saved scope works anywhere.
- Effects cannot run inside trigger blocks, including `limit` and `while.limit`.
- Text cannot be recovered from a scope.

## Variable Maps and Lists

Keywords: variable map, map key, overwrite, array, list, global list, missing key, iterate map
Related: [Variable Maps](#variable-maps), [Parameters in Variable Map Names](#parameters-in-variable-map-names), [Variable Maps in GUI Data-Binding](../gui/data-binding.md#variable-maps-in-gui-data-binding), [Rules That Fail Silently](#rules-that-fail-silently)

- A map key and a map value can each be any scope (location, province, country, character, flag, ...) or any number. Integer keys work, so a map can act as an array (`key = row*10+col`).
- A map holds one value per key. `add_to_variable_map` and `add_to_global_variable_map` overwrite an existing key, so one add updates an entry. (Some older notes say it does not overwrite; the newer test says it does.) Map values cannot be changed in place: read, compute in a local, then write back.
- `estate_type` works bare as a key, as an `is_key_in_variable_map` target and inside quoted reads: `"variable_map(map|estate_type:nobles_estate)"` or `"variable_map(map|scope:x.estate_type)"`.
- A map exists only while it holds a key. Removing the last key or `clear_variable_map` deletes it. A local map never exists at the start of an execution.
- `is_key_in_variable_map` on a map that does not exist logs "This scope does not have the map under X" (since 1.4) but still returns false. Guard it with `has_variable_map` first.
- A value read `"local_variable_map(x|key)"` inside `set_local_variable` on a missing map logs nothing and leaves the variable unset. In a trigger comparison it logs "Failed to fetch map". Reports differ on a missing key in an existing map (one project read 0, another got an error). Check with `is_key_in_variable_map` or iterate with `every_key_in_variable_map`.
- Syntax: `add_to_global_variable_map = { name = m key = goods:wheat value = building_type:X }`, read with `"global_variable_map(m|key)"`, test with `is_key_in_global_variable_map = { name = m key = scope:k }`, empty with `clear_global_variable_map = m`. Use `variable_map` for a map on the current scope.
- A quoted read opens the stored scope as an effect block: `"global_variable_map(name|local_var:key)" = { ... }`.
- Inside `every_key_in_variable_map`, `this` is the key. `"variable_map(name|this)" = { }` opens the value; there, `this` is the value and `prev` the key.
- `ordered_key_in_variable_map` gives one key unless you set `max = N`. Every iterator has `every_`, `any_`, `ordered_` and `random_` forms.
- When a key's scope stops existing (a combat ends, a character is garbage collected), the engine removes that entry. A map keyed by a short-lived scope is a cache that needs no cleanup.
- Several maps on one scope are independent.
- Lists and maps are safe anywhere plain variables are, situation scopes included. Global lists: `add_to_global_variable_list`, `every_in_global_list`, `any_in_global_list`, `remove_list_global_variable`.
- `every_in_list = { variable = X }` reads the list from the current scope. Inside a location iterator it looks on the location and does nothing if the list is on the country.
- `variable_list_size` takes `value >= N`, not `target` (despite the docs).

## Script Values and Math

Keywords: script values, math, fixed point, decimals, precision, pow, floor, min, max, clamp, quotes, temporary values, dates
Related: [min and max Mean Opposite Things in change_variable and Script Values](#min-and-max-mean-opposite-things-in-change_variable-and-script-values), [Script-Value Operators](#script-value-operators), [pow of Zero Returns 1, and Small Quotients Lose Precision](#pow-of-zero-returns-1-and-small-quotients-lose-precision), [Costs Worth Knowing](../performance.md#costs-worth-knowing), [Quoted Function Call Plus Floor in One Value Block](#quoted-function-call-plus-floor-in-one-value-block), [Rules That Fail Silently](#rules-that-fail-silently)

- Script math is 64-bit fixed point with five decimals. A literal with six decimals logs "Badly read script value". A small quotient (gold divided by a large count) keeps one or two significant digits; scale by a constant and divide it off at the read.
- `pow`, `floor` and `abs` work in value blocks. `pow` of zero returns 1. `pow` is wrong when its result is small (1.4, tested: 0.0116 pow 5 gave 40901); keep it for results above about 0.01, and multiply by hand below that.
- In a value block, `min = X` is a floor (at least X) and `max = X` is a ceiling (at most X). In `change_variable` and its local and global forms, `max = X` keeps the larger value and `min = X` the smaller (tested 2026-11-28).
- A value block with a quoted call and `floor = yes` (`value = X subtract = "f(arg)" floor = yes`) returns 0 for every positive result. Compute the call into a local first.
- Triggers and data functions used as inline script values need no quotes. Quotes are needed only for expressions that will not parse without them, such as `"variable_map(m|flag:x)"`. Those must land in a local variable before more math, and so must scope-chained reads like `province.var:x`. Plain `modifier:x` and `owner.modifier:x` reads in script values work directly. A quoted read can be one side of a trigger comparison.
- Script values support `save_temporary_scope_as` and `save_temporary_value_as = name` (saves the running total; read it with `scope:name`). `save_temporary_scope_value_as` is not valid there. Temporary saves clear when the value finishes.
- A script value that iterates and adds accumulates correctly, nested iterators included.
- Script values are read only; you cannot cache into them.
- During a reload, a script value cannot read a value defined later in the same file ("Cannot read [x] as a script value"). Define helpers above their users.
- A script value with the same name as an engine trigger does not replace it in triggers ("overshadow in some places").
- `current_year` and `current_month` (1 to 12) work as values and as comparable triggers. `current_day` is 1 to 31. There is no `day_of_year`. `years_since_game_start` is a static modifier, not a value; use `current_year` minus 1337.
- `switch` is an effect and a trigger, not a script value operation.

## Parameters and Macros

Keywords: parameters, macros, $PARAM$, arguments, substitution, recursion, scripted effects, templates, load hang
Related: [Parameters in Variable Map Names](#parameters-in-variable-map-names), [Rules That Fail Silently](#rules-that-fail-silently)

- `$arg$` arguments in scripted effects and triggers are plain text substitution. They work in plain text (`add_$currency$ = $value$`), in compound identifiers (`goods:$GOOD$`, `building_type:$type$`), in variable names, script value names, effect names and map names (`add_to_variable_map = { name = $MAP$ }`, names joined from parts too), and for whole blocks passed as arguments.
- They do not expand inside quotes, so `"variable_map($MAP$|key)"` fails. Pass a script value that does the read, or write the literal cases out.
- Parameter defaults do not work: `$PARAM|fallback$` fails with "missing arguments" when a caller leaves it out.
- `$PARAM$` does not expand inside `error_log` text.
- Self-calling scripted effects recurse. `call_recursive_scripted_effect = { effect = "..." }` also exists.
- A templated dispatcher that calls itself again through the effects it dispatches must live in the same file as those effects. Split across files, the game hangs at load with no error.

## Triggers, Iterators and Loops

Keywords: triggers, iterators, loops, while, limit, every_, NOT, location iterator, estates iterator, units, days
Related: [NOT Takes One Child](#not-takes-one-child), [Trigger Flow Control](#trigger-flow-control), [Estates](../systems/government-and-estates.md#estates)

- `NOT` with several children: see "NOT Takes One Child" on this page. Use `NOR` or `NAND` for more than one child.
- An `every_` iterator filters the whole list by `limit` first, then runs the body. A counter in `limit` does not cap the iterations; check it inside the body.
- `while = { limit = { ... } }` and `while = { count = local_var:x }` both work. The default cap is 1000 iterations.
- For all locations in the world, use `every_ownable_location`. `every_location` works only at country scope; at top level it runs 0 times and logs nothing.
- `every_active_estate` is global: it gives all active non-crown estates in the world, the same 7 at country or location scope. `every_estate` needs country scope. For one location, `every_active_estate = { limit = { prev = { local_estate_power > 0 } } }`.
- `every_active_estate` gives nothing during `on_game_start`; estates activate on the first tick.
- `ordered_owned_location` takes `order_by` and `max`.
- `random_participating_units` picks one unit. To visit all, use `ordered_participating_units` with `check_range_bounds = no`, or `every_participating_units` (works as an effect, 1.4.5). Flank iterators give engaged and trying-to-engage units (two rows per flank).
- `is_owned_by` does not exist. Use `owner = scope:x`.
- `days =` takes a literal, a define (`@name`), a script value, `var:` or `local_var:`, and for `trigger_event` a random range `{ A B }`. It does not take `scope:X.var:Y`.
- A scope link that a scope lacks (`province` on a sea neighbor) logs three lines: "returned an unset scope", "Invalid X from scope", "Invalid left side during comparison". Guard with `exists = <link>`, or use `?=` (`overlord ?= ...`).

## Token Notes

Keywords: effects, triggers, tokens, modifiers, pops, roads, units, prices, markets, estate power, location reads
Related: [When Modifiers Take Effect](modifiers.md#when-modifiers-take-effect), [Buildings](../systems/economy.md#buildings), [Proximity and Roads](../systems/map-and-setup.md#proximity-and-roads), [Moving Pops Between Countries: add_pop Merges, Destroy Before Copy](../systems/pops.md#moving-pops-between-countries-add_pop-merges-destroy-before-copy)

Tested behavior of single tokens.

- `add_country_modifier` and `add_location_modifier` take `modifier = X`, not `name = X` ("Failed to read 'name'"), despite the effect help.
- `add_pop`: the `literacy` field does nothing; a new pop starts at 0. A merge into an existing pop of the same culture, religion and type keeps the old pop's literacy. `split_pop` into an existing pop of that type also keeps the target's literacy.
- `add_road_to = { target = <loc> type = <bare key> }` takes only a literal road type; `scope:`, `var:` and maps are rejected at parse time. It replaces an existing road whatever its level. Roads added in one effect chain are invisible to `has_road_to` later in that chain. `has_road_of_type_to = { type = road_type:<key> target = <loc> }` is an exact type match.
- `create_sub_unit_with_owner` spawns nothing if the owner does not control the location. Wrap it with `change_location_controller` for a test battle. Use `sub_unit_type = unit_type:x`.
- `custom_description` needs its text key in `in_game/common/effect_localization/`; see the localization page.
- `destroy_building`: do not destroy a new building in its own `on_built`. The engine applies the obsolete replacement after `on_built` and skips it for a destroyed building.
- `every_good_in_demand`: `demand:<key> = { every_good_in_demand = { } }` gives the goods, but script cannot read the amounts.
- `local_estate_power` takes an estate type, not an estate: `"local_estate_power(prev.estate_type)"`.
- `location_rank`: sea, lake and wasteland locations have no rank. `location_rank = location_rank:X` logs "Invalid comparison left side" for each of them; use the null-safe form.
- `market_price:tools` and `default_price:tools` unquoted fail at run time. Use `"scope:x.market.market_price(goods:tools)"` (equals `price_in_market`) and `"default_price(goods:tools)"`. `price_in_market` is a goods-scope function: `goods:x = { "price_in_market(scope:loc.market)" }`.
- `goods_supply_in_market` works at market scope: `"goods_supply_in_market(goods:lumber)"`.
- `production_method:X = { value = "production_method_profit(prev)" }`, with `prev` any building, gives X's monthly profit per level at that building's market.
- `distance_to_squared` is the cheap distance read: `"distance_to_squared(prev)"`.
- Readable at country scope: `government_power` (0 to 100), `monthly_trade_income`, `army_size_percentage`. `subunit_strength` reads as a script value. `frontage` is not readable from sub_unit scope. There is no script `navy_strength`; `navy_size` is a plain ship count.
- Location reads: `population` (not `total_population`, which is a static modifier and reads 0), `proximity`, `rank_index`, `development`, `local_control`. `num_location_rank` is a country counter. There is no direct location wealth read; tax base is wealth times control.
- `country_has_estate = estate_type:X` tests for an estate at country scope.
- Ore clusters: `province_definition = { any_location_in_province_definition = { raw_material = goods:tin } }`. Tech gates: `has_advance = <key>`.
- `hidden = yes` is a valid `building_type` field (no vanilla building uses it in 1.3.11).

## NOT Takes One Child

Keywords: NOT, NOR, NAND, negation, multiple children, triggers
Related: [Trigger Flow Control](#trigger-flow-control), [Triggers, Iterators and Loops](#triggers-iterators-and-loops)

`NOT`, `NOR`, `NAND`, `all_false` and `any_false` are all valid triggers. `NOT` is intended for one child. With multiple children it behaves as NOR: true only when every child is false (tested 2026-12-10, 1.4.9: `NOT = { always = no  always = yes }` and `NOT = { always = yes  always = no }` both returned false, `NOT = { always = no  always = no }` returned true). It does not read only the first child. Use `NOR`/`all_false` or `NAND`/`any_false` explicitly for multi-child negation.

## Quoted Function Call Plus Floor in One Value Block

Keywords: floor, quoted call, script value, returns zero
Related: [Script Values and Math](#script-values-and-math), [Rules That Fail Silently](#rules-that-fail-silently)

A value block that subtracts (or adds) a quoted function call and then applies `floor = yes` returns 0 whenever the result would be positive; negative results come out right, which hides the fault. Seen with `subtract = "location_building_level(building_type:X)"` followed by `floor = yes` in `mnt_tribes.1`: every below-cap location computed 0 and never got its building. Read the function into a local variable first and subtract `local_var:name`; that form floors correctly. Quoted calls without a following floor, and floor over local variables, both work.

## Script Value Breakdown Rows Only See the Script Scope

Keywords: tooltip breakdown, desc, script value rows, GUI scope
Related: [Launching](../testing-and-debugging.md#launching), [More Data Binding Facts](../gui/data-binding.md#more-data-binding-facts)

A `desc = "KEY"` on an `add`, `multiply`, `min`, or `max` inside a script value becomes a row in the breakdown tooltip. The engine builds that tooltip inside a C++ string function (for building limits it is `BuildingType.GetMaxLevelInformation(Location)`), and it localizes every row key there, not in the GUI widget that shows the result.

Consequences, confirmed in game on 2026-09-02 with the RGO max level rows:

- **The widget's data context stack is invisible to the rows.** The vanilla construction list declares `datacontext = "[LocationToBuildItem.GetLocation]"` right above its `textcontext`, and rows still cannot see a `Location`.
- **Only the objects on the expression chain leak in.** The building panel calls `[Building.GetType.GetMaxLevelInformation(Building.GetLocation)]`, so rows there can read `Building`. The construction list calls `[BuildInLocationLateralView.GetBuildingType.GetMaxLevelInformation(LocationToBuildItem.GetLocation)]`, so the same rows have no `Building`. Function arguments are not pushed, so the `Location` argument is never visible either.
- **The script scope is always visible.** `ROOT` is the scope the value was evaluated in, which for `max_levels` is the location. This is the one route that works in every view:

  ``` LOCAL_MAX_RGO: "[ShowModifierTypeName('local_max_rgo_size_modifier')] ([ROOT.GetLocation.GetModifierValue('local_max_rgo_size_modifier')])" GLOBAL_MAX_RGO: "[ShowModifierTypeName('global_max_rgo_size_modifier')] ([ROOT.GetLocation.GetOwner.GetModifierValue('global_max_rgo_size_modifier')])"
  ```

  Vanilla relies on the same thing: script value rows read saved scopes by name (`[senior_partner_scope.GetName]` in the union upkeep values) and `[SCOPE.sInternationalOrganization('recipient').GetName]` in the vote values. Context-free globals such as `ShowModifierTypeName` and `GetUniqueInternationalOrganization` also work.
- **Do not reach for the view objects.** `LocationView`, `BuildingView`, and `BuildInLocationLateralView` resolve as globals from .gui files, but in the construction list each row is a different location, so a global view would print the wrong location's numbers without any error.

Diagnosis: the error log shows the triplet `pdx_data_callstack.cpp: New data types does not contain a 'X' data context`, `No context supplied (Use SetDataContext), wanted context of type 'X' for '...'`, and `pdx_data_localize.cpp: Data error in loc string 'KEY'`. Grep the raw `logs/error.log` for `wanted context of type` to see exactly which context each row asked for.

Branching, if ever needed: `SelectLocalization(bool, 'KEY_A', 'KEY_B')` localizes only the chosen key. `Select_CString` evaluates both branches, so a missing context in the unused branch still logs errors.

Where the wiring lives: the MnT rows are in `main_menu/localization/english/replace/MnT_rgo_level_rows_l_english.yml` (plus `BUILDING_LEVEL_IRON_IMPURE_ORE` in `MnT_buildings_RGO_l_english.yml`). The vanilla callers are `in_game/gui/build_location_lateralview.gui` and `main_menu/gui/shared/building_tooltips.gui`.


## min and max Mean Opposite Things in change_variable and Script Values

Keywords: min, max, floor, ceiling, clamp, change_variable
Related: [Script Values and Math](#script-values-and-math), [Script-Value Operators](#script-value-operators)

In a script value block, `min = X` is a floor (the result is at least X) and `max = X` is a ceiling. In `change_variable`, `change_local_variable` and `change_global_variable`, the words take the math meaning: `max = X` sets the variable to the larger of its value and X, and `min = X` to the smaller. Tested 2026-11-28: a local of 1000 with `max = 0.5` stays 1000; a local of 0 with `min = 0.5` stays 0. For a running maximum, use `change_local_variable = { name = x max = y }`.

## pow of Zero Returns 1, and Small Quotients Lose Precision

Keywords: pow, square root, precision, fixed point, zero
Related: [Script Values and Math](#script-values-and-math), [Costs Worth Knowing](../performance.md#costs-worth-knowing)

`pow = 0.5` on a value of 0 returns 1, not 0. Verified live on 1.4.0-beta: `{ value = 0 pow = 0.5 }` gives 1.0000. Guard a root with `limit = { X > 0 }` and set 0 otherwise.

Script math is fixed point. A small quotient loses digits before a later step uses it. `{ value = 2.63 divide = 2500 pow = 0.5 multiply = 250 }` gives 8.2475; the exact answer is 8.1085. Rewrite the formula so the root comes first: `{ value = 2.63 pow = 0.5 multiply = 5 }` gives 8.1085.

## Markets Cannot Hold Variables

Keywords: market, variables, market center
Related: [Variables and Scopes](#variables-and-scopes), [Prices, Demand and Markets](../systems/economy.md#prices-demand-and-markets)

A market scope does not support variables (tested 2026-11-01). `set_variable` and `has_variable` on a market log "Scope doesn't support variables" and do nothing. Store market data on the market center location instead: `location = { set_variable = ... }` from the market scope, and read it back as `location.var:<name>`. A new center has no value until the next write.

## Local Variables

Keywords: local variables, loop, chain
Related: [Variables and Scopes](#variables-and-scopes), [Rules That Fail Silently](#rules-that-fail-silently), [Logging From Script](../testing-and-debugging.md#logging-from-script)

Local variables share one pool across the entire effect/event chain and are gone when it ends. They reset at the top of each loop iteration.

## Variable Maps

Keywords: variable map, map value, quoted read
Related: [Variable Maps and Lists](#variable-maps-and-lists), [Parameters in Variable Map Names](#parameters-in-variable-map-names), [Variable Maps in GUI Data-Binding](../gui/data-binding.md#variable-maps-in-gui-data-binding), [Rules That Fail Silently](#rules-that-fail-silently)

A variable map key and a variable map value can each be any scope or any value. There is no exception. Locations, provinces, scripted geographies, countries, characters, flags and integers all work, in any combination. Do not propose a test of a key or value type. Do not ask the user about it.

`add_to_variable_map` takes a quoted map read as its `value`, with or without a scope prefix: `value = "scope:some_country.variable_map(map|scope:key)"` wrote the right values, negatives included. Tested 2026-11-26 (1.4) from a location inside the country's `every_key_in_variable_map`. Math blocks in `value` still fail.

## Parameters in Variable Map Names

Keywords: $PARAM$, macro, variable map name
Related: [Variable Maps and Lists](#variable-maps-and-lists), [Variable Maps](#variable-maps), [Variable Maps in GUI Data-Binding](../gui/data-binding.md#variable-maps-in-gui-data-binding), [Rules That Fail Silently](#rules-that-fail-silently), [Parameters and Macros](#parameters-and-macros)

A `$PARAM$` expands in a variable map name, in effects and triggers: `add_to_variable_map = { name = $MAP$ }`, `has_variable_map = $MAP$`, `is_key_in_variable_map = { name = $MAP$ }`. Tested 2026-11-26 (1.4) with `mnt_wealth_war_add_to_tally` and `mnt_wealth_add_estate_map_key`: both wrote and read their maps correctly. Names joined from parts (`mnt_wealth_$SET$_map`) also work, by the user's account.

A `$PARAM$` does not expand inside a quoted expression, so `"variable_map($MAP$|key)"` reads nothing. To make a map read take a parameter, put the read in a named script value that returns 0 for a missing key, and build that script value's name from the parameter (`value = { value = mnt_wealth_war_get_$TALLY$ add = ... }`). `mnt_wealth_war_add_to_tally` is the worked example.

## Script-Value Operators

Keywords: operators, script value, if, fixed_range, round, modulo
Related: [min and max Mean Opposite Things in change_variable and Script Values](#min-and-max-mean-opposite-things-in-change_variable-and-script-values), [Script Values and Math](#script-values-and-math)

Available operators, in execution order: `add subtract multiply divide modulo value min max round ceiling floor pow`, `if/else_if/else` with `limit`, `fixed_range`, `integer_range`. They execute in the order written. There is no logarithm operator.

`@` macros are file-scoped. Named script values work across files and domains.

`min =` and `max =` inside a value block accept a named script value, not only a number. `min = X` floors the value at X and `max = X` caps it, the opposite of what the words suggest.

`change_variable` and `change_local_variable` use the other meaning: `max = X` sets the variable to the larger of the two, and `min = X` sets it to the smaller. Tested 2026-10-28 (1.4.5), no errors logged: a variable at 5 with `max = 3` stays 5, at 1 with `max = 3` becomes 3, at 5 with `min = 3` becomes 3, at 1 with `min = 3` stays 1. In the same test, a value block gave 3 for `value = 5 max = 3` and 3 for `value = 1 min = 3`.

`set_variable = { name = X value = yes days = N }` makes a variable that removes itself after N days. `has_variable = X` is the test. This is the tool for "this country is mid-something for the next day or two".

## Trigger Flow Control

Keywords: AND, OR, NOT, NOR, NAND, trigger_if, calc_true_if
Related: [NOT Takes One Child](#not-takes-one-child), [Triggers, Iterators and Loops](#triggers-iterators-and-loops)

Logic combinators and branching triggers. `NOT` takes one child only (see "NOT Takes One Child" on this page).

| Trigger | Meaning |
|---|---|
| `and` | All children must be true (default for sibling rows) |
| `or` | At least one child must be true |
| `not` | Negates one child trigger |
| `nor` / `all_false` | True when all children are false |
| `nand` / `any_false` | True when any child is false |
| `calc_true_if` | True when `amount` children return true |
| `weighted_calc_true_if` | True when the sum of weights of true children reaches `amount` |
| `trigger_if` | Evaluate display triggers when limit is met |
| `trigger_else_if` | Evaluate display triggers when prior trigger_if/else_if failed and own limit is met |
| `trigger_else` | Evaluate display triggers when all prior trigger_if/else_if failed |
| `switch` | Branch on a trigger value with optional fallback |
| `custom_tooltip` | Replace auto-generated tooltip with custom text |
| `custom_description` | Replace auto-generated description with custom text |
