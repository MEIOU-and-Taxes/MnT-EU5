# Script Language

## Rules That Fail Silently

Keywords: silent failure, no error, gotchas, variable map, quotes, parameters, math, change_variable, local variables
Related: [Variable Maps and Lists](#variable-maps-and-lists), [Variable Maps](#variable-maps), [Parameters in Variable Map Names](#parameters-in-variable-map-names), [Variable Maps in GUI Data-Binding](../gui/data-binding.md#variable-maps-in-gui-data-binding), [Quoted Function Call Plus Floor in One Value Block](#quoted-function-call-plus-floor-in-one-value-block), [Script Values and Math](#script-values-and-math), [Local Variables](#local-variables), [Variables and Scopes](#variables-and-scopes), [Logging From Script](../testing-and-debugging.md#logging-from-script), [Parameters and Macros](#parameters-and-macros)

Each mistake below either logs nothing or logs an error far from the line that caused it.

- `add_to_variable_map` takes only a simple value in `value`: a number, a variable or a scope. The parser does not accept script value math there, so a math block logs "Failed to read 'multiply' for 'add_to_variable_map'" and the write does nothing. Compute the value into a local variable first, then write `value = local_var:x`. This holds for every map form (scope, global and local), and for scope-chained values such as `scope:X.var:Y` (2026-06-29).
- In a map write, `value = scope:x` after `save_temporary_value_as = x` does not pass the number. The engine reads `scope:` there as a game scope and finds an empty one. It logs "Tried to insert an empty scope value into a map" on every call and writes nothing. The map stays empty, so every reader downstream gets nothing. Use `set_local_variable` and `value = local_var:x` instead. In script value math, `scope:x` from `save_temporary_value_as` works fine (`multiply = scope:x`).
- `$param$` does not expand inside a quoted call. `"local_relative_estate_power(estate_type:$estate$_estate)"` reaches the engine with the literal text `$estate$`, so the call errors on every run. Unquoted tokens, variable names and map names expand fine. See "Parameters and Macros" for the symptoms and the fixes.
- Quotes mark a function call that takes an argument. `"estate_power(estate_type:X)"` needs them. `building_type:X.building_base_cost_in_gold`, `province.var:x` and `modifier:x` are not calls with an argument, so they must not have quotes. Wrong quoting silently changes what the engine evaluates.
- A comparison does not compute math on its right side. `value > some_var + 1` does not add 1, and no error says so. Store the sum in a local variable first, then compare against `local_var:name`.
- Local variables belong to no scope, so a scope prefix on a local read finds nothing. `scope:X.local_var:y` and `prev.local_var:y` return 0 and log nothing. In one mod this zeroed food demand and food billing for a whole test run (2026-07-09). Read `local_var:y` with no prefix; it works from anywhere in the same effect chain.
- `change_variable` has no `value` parameter. Write `change_variable = { name = x add = y }`. The operations are add, subtract, multiply, divide, modulo, min and max. The same form works for `change_local_variable` and `change_global_variable`. A math block inside an operation is fine: `add = { value = prev.pop_size multiply = 1000 }`.
- One wrong parameter name kills the whole effect that contains it, not only its own line. The load log reports it as "Failed to read 'X' for 'Y'", where X is a parameter that Y does not have. In one mod, "Failed to read 'value' for 'change_variable'" showed up as accruals frozen at zero in distant systems. Read the quoted name in that error literally and fix that parameter.
- A scripted effect call that passes an argument the effect body never uses kills the whole effect. The load log says, for example, "[jomini_script_argument.cpp:180]: Compiling source for mnt_stock_ai_estate_investing_pass failed for unknown arguments: GETTER, ASK_WRAPPER. At common/scripted_effects/MnT_stock_market_estates.txt:1181". Every call then does nothing, with no runtime error, and lint does not catch it. When you move code out of a parameterized effect, remove the arguments it no longer uses from every call (tested 1.4, 2026-12-16).
- `add_to_variable` and `subtract_from_variable` do not exist (1.4.1); the log says "Unknown effect". Use `change_variable` with `add` or `subtract`.
- A duplicate definition or a misspelled name does nothing at run time and logs no error. So a name collision shows up only when something breaks. In one mod, an effect renamed to `sul_passthrough_pulse` collided with an on_action wrapper of the same name. Before you rename a definition, search the whole mod for the new name.

## Variables and Scopes

Keywords: variables, local variables, global variables, scope, prev, this, save_scope_as, expiry, variable-holding scopes
Related: [Local Variables](#local-variables), [Rules That Fail Silently](#rules-that-fail-silently), [Logging From Script](../testing-and-debugging.md#logging-from-script), [Markets Cannot Hold Variables](#markets-cannot-hold-variables), [Prices, Demand and Markets](../systems/economy.md#prices-demand-and-markets)

- Plain variables (`set_variable`, `var:`) live on a scope object and persist in the save. Another scope reads them through a prefix: `scope:X.var:y`. Global variables (`set_global_variable`, `global_var:`) belong to no scope and also persist.
- Local variables (`set_local_variable`, `local_var:`) live on no scope. One pool serves the whole effect or event chain, and it empties when the chain ends. Each monthly pulse starts a fresh chain. So state that must last between ticks needs a plain or global variable, such as a global map keyed by the object.
- Because locals are chain-wide, a sibling block can read them. A local set inside `prev = { }` can be read bare as `local_var:x` inside a sibling `scope:other = { }` block of the same effect (2026-08-24). Locals also pass into scripted effects called in the same execution, so one assignment in a dispatcher serves every effect it calls.
- Early reports (2026-03) said a local was lost after a scope switch: `change_local_variable` failed inside an `if` that scoped into `owner`. Later tests (2026-07-09, 2026-08-24) found that bare `local_var:` reads work across scope switches and in called effects.
- `save_scope_as` scopes persist across loop iterations of the same chain. Locals persist the same way, so an accumulator local keeps its value from the previous iteration. Reset accumulator locals at the top of each iteration.
- `change_variable`, `change_local_variable` and `change_global_variable` do not create a variable that is not set. The variable stays unset and the change does nothing. For a scoped variable the log says "Variable not of the 'value' scope type. Type: empty", and the load check reports the variable as "used but never set" (2026-09-25). For a global, error.log gets an INFO "change_global_variable effect" line each time (2026-12-01). Either way, readers get 0: one mod's 3-year test read 0 on every counter. Set a counter to 0 with `set_variable` or `set_global_variable` before its first change, and guard subtracts with `has_variable`.
- `set_variable` and `set_global_variable` take `days`, `months` or `years`, and the variable removes itself when that time runs out. A global with `days = 25` works as a once-a-month cache, even under parallel country pulses (2026-08-03). The value can be a math block, such as `value = { add = current_year add = 1 }`.
- Variable names cannot contain dots. Use underscores instead.
- These scopes hold variables: cabinet, character, colonial_charter, country, culture, disaster, dynasty, international_organization, location, province, rebel, religion, active_situation, unit, war. Combat does not, so `set_variable` on a combat scope does nothing. To keep data per combat, put a variable map on the battle location and key it by the combat. Markets do not hold variables either (see "Markets Cannot Hold Variables").
- When a country is destroyed, the engine keeps its variables. If the country is released again later, the old values come back with it, and they are stale. So when a country forms, rebuild any totals it stores from its current locations rather than trust the values it carries.
- `prev` is the scope the current effect was called from. It is not a stack that `scope:X = { }` or an iterator pushes onto. So an effect reached through some other path reads the wrong object through `prev`, and nothing logs. In one mod, an effect called through `prev = { }` used `prev` again to return to the location; the transfer did nothing, and totals ended up to 1700 times short. Use `prev` only right after the scope switch it refers to. Otherwise save the scope with `save_temporary_scope_as` at the top of the effect, or use a real link such as `owner`, `controller` or `location`.
- Inside a `while` loop, `prev.prev` does not reliably reach the outer scope; the log says "Link 'prev' is a global link but follows a 'prev' link". Save the scope you need with `save_temporary_scope_as`, then read it as `scope:name`.
- `this` and `prev` do not resolve as arguments of a quoted call. `"prev.goods_output(this)"` errors on every evaluation ("goods_output trigger [ goods ]"). A saved scope works anywhere, so save it first: `save_temporary_scope_as = cur_good`, then `"prev.goods_output(scope:cur_good)"`. This works inside script values too.
- Effects cannot run inside trigger blocks, including `limit` and `while.limit`. A `set_local_variable` there never runs, so the local stays unset and every later read of it errors. In one mod this logged three errors per loop iteration in every country. Compute the value before the loop, and compute it again at the end of the loop body.
- Script cannot recover text from a scope. So a name that must be written as text, such as a per-estate modifier name, needs a chain of branches. Each branch compares the scope against one key and passes the literal name.

## Variable Maps and Lists

Keywords: variable map, map key, overwrite, array, list, global list, missing key, iterate map
Related: [Variable Maps](#variable-maps), [Parameters in Variable Map Names](#parameters-in-variable-map-names), [Variable Maps in GUI Data-Binding](../gui/data-binding.md#variable-maps-in-gui-data-binding), [Rules That Fail Silently](#rules-that-fail-silently)

- A map key and a map value can each be any scope or any number, in any combination. Scopes include locations, provinces, scripted geographies, countries, characters and flags. This is settled and needs no test. The script documentation says "event targets", but integers work too. Integer keys let a map act as an array indexed by a computed number, for example `row*10+col`.
- A map holds one value per key; duplicate keys cannot exist. `add_to_variable_map` and `add_to_global_variable_map` overwrite the value of an existing key, so one add updates an entry with no remove first. Older notes said adds do not overwrite and used remove-then-add; newer tests (2026-07-16, 2026-08-30) show that they do. Map values cannot be changed in place, because no `change_variable` form exists for map entries. To change one, read it into a local with a quoted read, compute the new value in a local, then add it back.
- `estate_type` works bare as a map key, as an `is_key_in_variable_map` target, and inside quoted reads: `"variable_map(map|estate_type:nobles_estate)"` or `"variable_map(map|scope:x.estate_type)"` (2026-09-02). It is a fixed identifier, not a calculation or a `$param$`, so it needs no local variable. A key read as `estate_type` in estate scope keeps working after the estate instance is gone. A country-scope script value can read an estate_type-keyed map directly, so key per-estate maps by `estate_type` when any reader lacks an estate scope.
- A map exists only while it holds a key. Removing the last key with `remove_from_variable_map`, or using `clear_variable_map`, deletes the map, so there is no empty map to set up in advance. A local map never exists at the start of an execution (tested 1.4.0-beta, 2026-10-01).
- Since 1.4, `is_key_in_variable_map` and `is_key_in_local_variable_map` on a map that does not exist log "This scope does not have the map under X". The result is still correct (false); 1.3 did not log this. So the first key check before the first add always logs. Where a missing map is normal, check `has_variable_map` or `has_local_variable_map` first. Where the map should always exist, seed it instead.
- A quoted value read on a missing map fails in two ways. Inside `set_local_variable`, `"local_variable_map(x|key)"` logs nothing and leaves the local unset. In a trigger comparison it logs "Failed to fetch map". A read of a missing key in an existing map logs an error; it is not a silent 0 (2026-08-21). An older report (2026-07-13) saw a missing key read as 0 in a trigger comparison. So iterate with `every_key_in_variable_map`, which visits only keys that exist and needs no guard. Where a direct read is needed, check `is_key_in_variable_map` (or its local or global form) first.
- Syntax: write with `add_to_global_variable_map = { name = m key = goods:wheat value = building_type:X }`. Read with `"global_variable_map(m|key)"`, where the key can be a link such as `raw_material`, a saved `scope:x`, or `goods:wheat`. Test with `is_key_in_global_variable_map = { name = m key = scope:k }`, and empty the map with `clear_global_variable_map = m`. Use the `variable_map` forms for a map on the current scope.
- A quoted read can open the stored scope as an effect block: `"global_variable_map(name|local_var:key)" = { ... }` runs the effects in the scope stored under that key (2026-08-03).
- Inside `every_key_in_variable_map`, `this` is the key. `"variable_map(name|this)" = { }` opens the value; inside that block, `this` is the value and `prev` is the key.
- `ordered_key_in_variable_map` gives only one key unless you set `max = N`. Every iterator has `every_`, `any_`, `ordered_` and `random_` forms, `key_in_variable_map` included.
- When a key's scope stops existing, the engine removes that entry by itself. The entry of a combat that ends is gone after one tick (2026-10-29). When the engine garbage-collects a dead character, it removes that character from every map, as a key and as a value. It also wipes the character's own maps and variables. So a map keyed by a short-lived scope is a cache that needs no cleanup script. Keys that never die, such as a scripted geography, still need cleanup by script.
- Several maps on one scope are independent, because each map is found by its name. Two mods can keep maps on the same location without conflict, as long as the map names differ.
- Lists and maps are safe on every scope that holds variables, situation scopes included (2026-07-17). Global lists use `add_to_global_variable_list`, `every_in_global_list`, `any_in_global_list` and `remove_list_global_variable`.
- `every_in_list = { variable = X }` reads the list from the current scope. Nested inside a location iterator, it looks for the list on the location. If the list lives on the country, the iterator does nothing and logs nothing; in one mod this left a fallback count at 0 (2026-07-17). Return to the scope that owns the list before you iterate it, for example `owner = { every_in_list = { variable = X } }`.
- `variable_list_size` takes `value >= N`, not `target`, despite the docs.

## Script Values and Math

Keywords: script values, math, fixed point, decimals, precision, pow, floor, min, max, clamp, quotes, temporary values, dates
Related: [min and max Mean Opposite Things in change_variable and Script Values](#min-and-max-mean-opposite-things-in-change_variable-and-script-values), [Script-Value Operators](#script-value-operators), [pow of Zero Returns 1, and Small Quotients Lose Precision](#pow-of-zero-returns-1-and-small-quotients-lose-precision), [Costs Worth Knowing](../performance.md#costs-worth-knowing), [Quoted Function Call Plus Floor in One Value Block](#quoted-function-call-plus-floor-in-one-value-block), [Rules That Fail Silently](#rules-that-fail-silently)

- Script math is 64-bit fixed point with five decimals, so totals in the billions are safe. A literal with six decimals, such as `0.886385`, logs "Badly read script value" at load; `0.88639` loads fine (2026-09-28).
- Because only five decimals survive, a small stored quotient, such as gold divided by a large count, keeps one or two significant digits. Every later step that multiplies it back up inherits the loss, and the loss is systematic, so it accumulates (2026-09-05). Multiply by a named scale constant before you divide, and divide the scale back off at the read, after the last multiply. Name the unit in the variable, for example `flow_paid_per_million_raw_power`.
- `pow`, `floor` and `abs` work in value blocks. `pow` of zero returns 1, not 0 (see "pow of Zero Returns 1, and Small Quotients Lose Precision"). `pow` is also wrong when its result is small (1.4, 2026-10-09): 0.0116 pow 5 gave 40901 instead of about 2e-10, and 0.178 pow 5 gave 0.0295 instead of 0.00018. Keep `pow` for results above about 0.01. Below that, repeat `multiply = X` once per power instead.
- In a value block, `min = X` is a floor (the result is at least X), and `max = X` is a ceiling (at most X). That is the opposite of what the words suggest. So `min = pool` written as a cap makes the result the whole pool every time. To cap at C, write `max = C`. In `change_variable` and its local and global forms, the words take the math meaning: `max = X` keeps the larger value and `min = X` the smaller (tested 2026-11-28).
- A value block with a quoted call and `floor = yes` (`value = X subtract = "f(arg)" floor = yes`) returns 0 for every positive result, but gives the right negative results. Because only the positive side is wrong, the fault hides. In one mod every below-cap location computed 0 and never got its building (2026-09-11). Read the call into a local first, then subtract `local_var:name` and floor.
- Triggers and data functions used as inline script values need no quotes: write `multiply = cultural_maintenance`, not `multiply = "cultural_maintenance"` (2026-07-24). Variable reads such as `local_var:x`, `var:x` and `modifier:x` need no quotes either. Plain `modifier:x` and `owner.modifier:x` reads work directly in script values.
- Quotes are needed only for expressions that do not parse without them, such as `"variable_map(m|flag:x)"` or `"hire_price(1|1)"`. Those go into a local variable before more math (2026-07-12). Plain reads, scope-chained reads, iterators and scripted triggers go inline in `{ }` math blocks. Quoted calls do work directly as operands in some working script values, such as `multiply = "price_in_market(prev.market)"` (2026-07-27). A quoted read can also be one side of a trigger comparison: `"variable_map(...)" <= local_var:x`.
- Script values support `save_temporary_scope_as` and `save_temporary_value_as = name`. The second saves the running total; read it back with `scope:name`, for example to multiply a value by itself. The effect-side name `save_temporary_scope_value_as` is not valid in a script value and errors there. Temporary saves clear when the value finishes and never reach the save game.
- A script value that iterates and adds accumulates correctly, nested iterators included: `every_hired_mercenary = { every_mercenary_sub_unit = { add = subunit_strength } }` sums every sub-unit (2026-07-12). It matched an effect loop with `change_local_variable` to four decimals, and it needs no setup or storage. A `root = { add = 1 }` form is needed only to add across a scope move that is not an iterator, such as `capital ?= { market ?= { ... } }`.
- Script values are read only: you cannot cache a result into one. A cache needs a variable.
- During a hot reload, a script value cannot read a value defined later in the same file; the log says "Cannot read [x] as a script value" (2026-10-16). Define helpers above the values that use them.
- A script value with the same name as an engine trigger does not replace that trigger. The engine warns that the name will "overshadow in some places", and triggers keep using the engine version. In one mod, a script value named `num_of_non_rural` did not change the trigger, which still counted the mod's custom rural ranks as non-rural (2026-09-22).
- `current_year` and `current_month` (1 to 12) work as values and as comparable triggers. `current_day` is only 1 to 31, and there is no `day_of_year`, so script has no cheap absolute day index. Months since the 1337 start are `(current_year - 1337) * 12 + current_month - 4`. `years_since_game_start` is a static modifier, not a trigger or a value; use `current_year` minus 1337.
- `switch` is an effect and a trigger (1.4), not a script value operation. So a long `if`/`else_if` chain inside a script value stays a chain, or moves into a trigger or an effect where `switch` works.

## Parameters and Macros

Keywords: parameters, macros, $PARAM$, arguments, substitution, recursion, scripted effects, templates, load hang
Related: [Parameters in Variable Map Names](#parameters-in-variable-map-names), [Rules That Fail Silently](#rules-that-fail-silently)

- `$arg$` arguments in scripted effects and triggers are plain text substitution, and they are case-sensitive. They work in plain text (`add_$currency$ = $value$`) and in compound identifiers (`goods:$GOOD$`, `building_type:$type$`). They also work in variable, script value, effect and map names (`add_to_variable_map = { name = $MAP$ }`), names joined from parts included (tested 2026-11-26). A whole block can be passed as an argument too. Because substitution is text, an argument cannot carry a run-time value, only the text of an identifier or a block.
- Arguments do not expand inside quotes. `"variable_map($MAP$|key)"` reaches the engine with the literal `$MAP$`, so the read returns nothing. The errors then appear elsewhere: the local that should hold the result stays unset, and the log blames that local ("Failed to fetch variable ... due to not being set") several lines below the real fault. One broken read can also log "Variable map is not provided with two arguments" and "Script value wrong type" thousands of times. Arguments outside quotes, such as `key = $TARGET$`, expand correctly.
- Three fixes work for a quoted read that needs an argument. First, put the read in a named getter script value, build the getter's name from the argument (`mnt_wealth_war_get_$TALLY$`), and call that. Second, save the target as a scope (`$TARGET$ = { save_temporary_scope_as = target }`) and write the literal `scope:target` inside the quotes; a literal scope resolves when the read runs. Third, write each literal case out.
- Parameter defaults do not work. `$PARAM|fallback$` fails to compile with "missing arguments" when a caller leaves the parameter out (2026-08-03). Pass every parameter at every call site. A boolean parameter can be read as `always = $FLAG$`.
- `$PARAM$` does not expand inside `error_log` text.
- A scripted effect can call itself, so recursion works. `call_recursive_scripted_effect = { effect = "..." }` also exists.
- Keep a templated dispatcher in the same file as the effects it dispatches when those effects call the dispatcher again. In one mod, splitting such a cycle across files made the game hang at load with no error (2026-08-08). Merging the files back fixed it at once. Plain calls into a templated iterator from other files work. A later reorganization (2026-08-25) treated the hang as out of date, but no load test confirmed that.

## Triggers, Iterators and Loops

Keywords: triggers, iterators, loops, while, limit, every_, NOT, location iterator, estates iterator, units, days
Related: [NOT Takes One Child](#not-takes-one-child), [Trigger Flow Control](#trigger-flow-control), [Estates](../systems/government-and-estates.md#estates)

- `NOT` with several children acts as `NOR`: it is true only when every child is false (tested 1.4.9, 2026-12-10). For "not all of these are true", use `NAND`. Write `NOR` or `NAND` explicitly whenever there is more than one child. See "NOT Takes One Child" on this page.
- An `every_` iterator filters the whole list by `limit` first, then runs the body on everything that passed. So a counter in `limit` is read at its starting value for every candidate and does not cap the iterations: a diagnostic meant to print 4 locations printed all 128. Put the check in an `if` inside the body, and change the counter inside that `if`.
- `while = { limit = { ... } }` and `while = { count = local_var:x }` both work, so a loop can run a variable number of times. The default cap is 1000 iterations.
- For all locations in the world, use `every_ownable_location` or `every_location_in_the_world`. `every_location` works only at country scope; at top level it runs 0 times and logs nothing (2026-11-25). An older note said `every_location` does not exist at all; the newer finding is that it is country-only.
- `every_active_estate` is global: it iterates all active non-crown estates in the world, so it gives the same 7 at country scope and at location scope (tested 2026-07-30). `every_estate` gives one country's estates, but it needs country scope. For the estates present in one location, stay in location scope: `every_active_estate = { limit = { prev = { local_estate_power > 0 } } }`, where `prev` returns from the estate to the location.
- `every_active_estate` gives nothing during `on_game_start`, because estates activate on the first tick.
- `ordered_owned_location` takes `order_by` and `max`.
- `random_participating_units` picks one random unit. To visit all units, use `ordered_participating_units` with `check_range_bounds = no`, or `every_participating_units`, which works as an effect (1.4.5). Flank iterators give both engaged sub-units and those trying to engage, so each flank has two rows.
- `is_owned_by` does not exist. To test a location's owner, use `owner = scope:x`, as vanilla building types do.
- `days =` takes a literal, a define (`@name`), a script value, `var:name` or `local_var:name`, and for `trigger_event` a random range `{ A B }`. It cannot resolve a scope-chained read such as `scope:X.var:Y`. Read that value into a local first, then write `days = local_var:x`.
- A scope link that the current scope lacks logs three lines: "returned an unset scope", "Invalid X from scope" and "Invalid left side during comparison". Examples are `province` on a sea neighbor, or `overlord` on a country with no overlord. Guard with `exists = <link>`, or use the null-safe `?=` form (`overlord ?= ...`).

## Token Notes

Keywords: effects, triggers, tokens, modifiers, pops, roads, units, prices, markets, estate power, location reads
Related: [When Modifiers Take Effect](modifiers.md#when-modifiers-take-effect), [Buildings](../systems/economy.md#buildings), [Proximity and Roads](../systems/map-and-setup.md#proximity-and-roads), [Moving Pops Between Countries: add_pop Merges, Destroy Before Copy](../systems/pops.md#moving-pops-between-countries-add_pop-merges-destroy-before-copy)

How single tokens behave in tests.

- `add_country_modifier` and `add_location_modifier` take `modifier = X`, not `name = X`, despite the effect help. `name = X` logs "Failed to read 'name'".
- `add_pop`: the `literacy` field does nothing, so a new pop starts at 0 literacy whether you pass a number, a local or a value block (2026-09-12). `add_pop` merges into an existing pop of the same culture, religion and type, whatever that pop's owner. The merged pop keeps the old pop's literacy. `split_pop` into an existing pop of that type also keeps the target's literacy.
- `add_road_to = { target = <loc> type = <bare key> }` takes only a literal road type. `scope:`, `var:`, `local_var:` and map reads are rejected at parse time, even though a map can store a road type. So choose the type with branches that each hold a literal `add_road_to`. It replaces an existing road whatever its level, so the order of calls matters. Roads added in one effect chain are invisible to `has_road_to` later in the same chain, so a second check can place the same road again; record your own placements in a map and check that instead.
- `has_road_of_type_to = { type = road_type:<key> target = <loc> }` is an exact type match, not "this level or higher" (2026-09-27).
- `create_sub_unit_with_owner` spawns nothing if the owner does not control the location. For a test battle, give the owner control first with `change_location_controller`. Give the type as `sub_unit_type = unit_type:x`.
- `custom_description` needs its text key in `in_game/common/effect_localization/`; see the localization page.
- `destroy_building`: do not destroy a new building in its own `on_built`. The engine applies the obsolete replacement after `on_built`, and it skips that step for a destroyed building.
- `every_good_in_demand`: `demand:<key> = { every_good_in_demand = { } }` iterates the goods in a demand, but script cannot read the amounts.
- `local_estate_power` takes an estate type, not an estate: `"local_estate_power(prev.estate_type)"` or `"local_estate_power(estate_type:nobles_estate)"`. It measures political power, built from each estate's `power_per_pop`, not its tax share (`tax_per_pop`), so tax shares cannot be derived from it.
- `location_rank`: sea, lake and wasteland locations have no rank. So `location_rank = location_rank:X` logs "Invalid comparison left side" for each of them. Use the null-safe `?=` form.
- `market_price:tools` and `default_price:tools` without quotes fail at run time. Use `"scope:x.market.market_price(goods:tools)"`, which equals `price_in_market`, and `"default_price(goods:tools)"`. `price_in_market` is a goods-scope function that takes the market as its argument: `goods:x = { "price_in_market(scope:loc.market)" }`. It works in script values (2026-09-24).
- `goods_supply_in_market` works at market scope: `"goods_supply_in_market(goods:lumber)"`.
- `production_method:X = { value = "production_method_profit(prev)" }`, with `prev` any building, gives X's monthly profit per level at that building's market.
- Any building in the location works as the reference for `production_method_profit`, whatever its type: a textile mill method priced from the temple in the same location gave the mill's own `building_potential_profit` per level to five decimals (18 locations, 1837 save, 1.4.10, 2026-12-21). So script can price a building type that nobody has built yet. The reference needs a level of at least 1; a level 0 building gives 0.
- The reference building for `production_method_profit` must belong to the owner of the location and be fully staffed. A foreign-owned building uses the bonuses of its own owner, and a building without workers reads low or 0 (1.4.10, 2026-12-21).
- Script values reject iterators that start with `random_`. Iterators that start with `ordered_` and `every_` work there (1.4.10, 2026-12-21).
- In a location, `local_control` reads the control value. `control` reads 0 (1.4.10, 2026-12-21).
- `distance_to_squared` is the cheap distance read, used as a quoted value: `"distance_to_squared(prev)"`.
- Readable at country scope: `government_power` (0 to 100), `monthly_trade_income` and `army_size_percentage`. `subunit_strength` reads as a script value operand. `frontage` is not readable from sub_unit scope. There is no script `navy_strength`; `navy_size` is a plain ship count.
- Location reads: `population`, `proximity` (to the owner's capital), `rank_index` (descending rank order matching `00_default.txt`: `0` = megalopolis, `1` = city, `2` = town, `3` = rural_settlement; `< 3` is urban), `development` and `local_control`. Do not read `total_population`: it is a static modifier, so it reads 0. `num_location_rank` is a country counter. There is no direct location wealth read; the tax base is wealth times control.
- `country_has_estate = estate_type:X` tests at country scope whether the country has that estate.
- Check ore clusters directly: `province_definition = { any_location_in_province_definition = { raw_material = goods:tin } }`. Check tech gates with `has_advance = <key>`. Neither needs a generated list or a new modifier.
- `hidden = yes` is a valid `building_type` field. No vanilla building uses it in 1.3.11, so a search of vanilla finds nothing, but it works *(user)*.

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
Related: [Variables and Scopes](#variables-and-scopes), [Geographic Scopes Cannot Hold Variables](#geographic-scopes-cannot-hold-variables), [Prices, Demand and Markets](../systems/economy.md#prices-demand-and-markets)

A market scope does not support variables (tested 2026-11-01). `set_variable` and `has_variable` on a market log "Scope doesn't support variables" and do nothing. Store market data on the market center location instead: `location = { set_variable = ... }` from the market scope, and read it back as `location.var:<name>`. A new center has no value until the next write.

## Geographic Scopes Cannot Hold Variables

Keywords: area, region, continent, variables, global_variable_map, set_variable, scope doesn't support variables
Related: [Variables and Scopes](#variables-and-scopes), [Markets Cannot Hold Variables](#markets-cannot-hold-variables), [Variable Maps](#variable-maps), [Variable Maps in GUI Data-Binding](../gui/data-binding.md#variable-maps-in-gui-data-binding)

`area`, `region`, and `continent` scopes do not support variables (tested 1.4.9, 2026-12-11). `set_variable` and `remove_variable` on them log `This scope doesn't support variables` and do nothing. Store per-area, per-region, or per-continent data in a `global_variable_map` keyed by the geographic scope (`add_to_global_variable_map = { name = <map> key = area value = <val> }`, reset with `clear_global_variable_map = <map>`), and read it in GUI or localization via `GetVariableFromGlobalVariableMap('<map>', LocationView.GetLocation.GetArea.MakeScope)`.

## Local Variables

Keywords: local variables, loop, chain
Related: [Variables and Scopes](#variables-and-scopes), [Rules That Fail Silently](#rules-that-fail-silently), [Logging From Script](../testing-and-debugging.md#logging-from-script)

Local variables share one pool across the entire effect/event chain and are gone when it ends. They keep their values from one loop iteration to the next, so reset an accumulator at the top of each iteration.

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
