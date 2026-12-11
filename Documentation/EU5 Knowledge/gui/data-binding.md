# GUI Data Binding

## Variable Maps in GUI Data-Binding

Keywords: GUI variable map, data binding, datamodel, map keys, MakeScope
Related: [Variable Maps and Lists](../script/language.md#variable-maps-and-lists), [Variable Maps](../script/language.md#variable-maps), [Parameters in Variable Map Names](../script/language.md#parameters-in-variable-map-names), [Rules That Fail Silently](../script/language.md#rules-that-fail-silently)

Variable maps are fully readable from .gui data functions (source: Tinto forum answer with working examples; vanilla usage in religious_doctrine.gui):

- Iterate keys as a datamodel: `datamodel = "[X.MakeScope.GetMapKeys('map_name')]"`. Each item's `Scope` is the key. Works on scoped maps via MakeScope.
- Read a value by key: `[X.MakeScope.GetVariableFromVariableMap('map_name', <key scope>)]` for scoped maps, `[GetVariableFromGlobalVariableMap('map_name', <key scope>)]` for global maps.
- The key argument must be a Scope. Inside a GetMapKeys datamodel item, round-trip the entry through its concrete type to hand it back as a key: `Scope.GetCountry.MakeScope`.
- The returned value is a Scope: promote it with `.GetValue|<fmt>` for numbers or `.GetCountry` / `.GetCharacter` etc. for scope values.

Consequence: a single map (key -> value) can serve script iteration (`every_key_in_variable_map`, `ordered_key_in_variable_map`), O(1) script lookup, dedup by construction, AND direct GUI iteration + display. No parallel list or per-key named variables are needed for GUI purposes.

## More Data Binding Facts

Keywords: data functions, datacontext, raw_text, datamodel, variable list, GetVariableSystem, AddScope, scripted GUI, textures, sorting, situation panel, crash
Related: [Script Value Breakdown Rows Only See the Script Scope](../script/language.md#script-value-breakdown-rows-only-see-the-script-scope), [Launching](../testing-and-debugging.md#launching), [Clausewitz/Jomini GUI Layout Reference](layout.md#clausewitzjomini-gui-layout-reference), [GUI Layout](layout.md#gui-layout), [More Layout Facts (EU5)](layout.md#more-layout-facts-eu5), [Hot Reload](../testing-and-debugging.md#hot-reload)

- GUI functions take objects, not keys. To turn a `Scope` into a location, use `.Location`, not `.GetLocation`: for example `SelectLocation(GetGlobalVariable('x').Location)`.
- A bare `Scope` works in widget properties but not in tooltip text. In a tooltip, set the context with a bracketed getter such as `datacontext = "[Scope.GetGoods]"`. `GetGoodsIcon()` needs `Scope.GetGoods.Self`, not `Scope.GetGoods`.
- `text = "LOC_KEY"` looks the key up in localization, then resolves any `[...]` in the result. `raw_text = "[expr]"` skips the loc lookup but still resolves the expression, so it suits values with inline formatting such as `[value|+2%]@gold!`.
- Read a variable map in the GUI with `<owner>.MakeScope.GetVariableFromVariableMap('map', <key>.MakeScope).GetValue`, and test whether a key exists with `.IsSet` on the same call. Global maps use `GetVariableFromGlobalVariableMap('map', <key>.MakeScope)` with no owner, and `<owner>.MakeScope.GetMapKeys('map')` lists the keys. Vanilla GUI never uses maps.
- `VariableMapContainsKey` does not exist. The parser does not name the unknown function: it logs `Invalid promote 'MakeScope'(0) ... requires non const promote` and `Malformed token` instead. Use `.IsSet`.
- Datamodels can iterate variable lists that script built with `add_to_variable_list`, not only engine data: `datamodel = "[War.MakeScope.GetList('x')]"` or `"[Country.MakeScope.GetList('x')]"`. Each item scopes to its target with `datacontext = "[Scope.GetCountry]"`, and then normal accessors work. Read a per-row variable with `[Country.MakeScope.GetVariable('x').GetValue|0]`, and gate it with `.IsSet`.
- A dead country in a datamodel is safe to assign as `datacontext` and to test with `[Country.IsValid]`. Any method call on it (`GetNameWithNoTooltip`, `MakeScope` and others) crashes the game with no log. Follow vanilla (`fall_of_delhi.gui:280`): gate all row content behind `visible = "[Country.IsValid]"` on a wrapper, because children of a hidden parent never evaluate. Put any fallback content under `[Not(Country.IsValid)]`.
- In the international organization panel, `GetVariable('x').GetCountry` on a variable that holds a country does not compile. The load logs `Could not find data system function 'GetCountry'` and "Malformed token". Compare a number variable instead: `EqualTo_CFixedPoint(Country.MakeScope.GetVariable('role').GetValue, '(CFixedPoint)N')`.
- `GetVariableSystem.Set`, `HasValue` and `SetOrToggle` take only strings. An int argument such as `Location.GetId` fails the whole expression with no error: a click does nothing, and a failed `visible` defaults to shown, so widgets look always expanded. Wrap ints in `ToString_int32(...)`, as vanilla does in `hud_bot.gui`. `EqualTo_int32` takes raw ints.
- In one `[...]` expression, `GuiScope.AddScope(...)` works beside one other scope accessor but fails beside two or more, for example `Divide_CFixedPoint(SubUnit.GetStrength, SubUnit.GetMaxStrength)`. Changing the argument order does not help. The cell shows the literal text `default`, and `FetchData failed` and `PdxDataFetchLocalizedData failed` spam the log every frame the tooltip is open. Split the math so each call mixes `AddScope` with one accessor only, for example by precomputing a per-unit constant in script.
- Scripted GUIs run from the GUI through `GetScriptedGui('x').Execute(GuiScope.SetRoot(...).AddScope(...).End)`.
- To choose a texture by a computed key, use `GetConceptTexture(<key>)` with one game concept per key. Each concept sets `texture` to a path under `gfx/interface/icons/`, and `shown_in_encyclopedia = no` hides it. Building the key with `Concatenate` inside `GetConceptTexture` works, but a path built with `Concatenate` and passed straight to `texture` draws nothing (tested 2026-10-15).
- Native sort buttons (`sort_by_key_button`) only bind to sort keys the engine registers in code. It registers them only for a few vanilla views: HRE, Guelphs, Ghibellines, Autocephalous Patriarchate, Italian Wars and Reformation. Scripted international organizations have none, and hand-placed buttons spam "FetchData failed for 'SortKey.*'" about 1,000 times a second.
- For a sortable table, use `common/attribute_columns` with a generic action that has a `select_trigger`. The action's select stage draws the native table with columns, default sort, search, ascending and descending order, and alphabetical `sort_text`. Add columns with `INJECT:country = { my_col = { widget width sort = { ... } } }`, and feed the rows through `interaction_source_list`.
- Situation panels share one base type, `situation_panel = lateralview`, and each situation overrides its blocks. Extra tabs go in the empty blocks `situation_extra_tabs_content` (the tab buttons) and `situation_extra_tab_panels` (the content). Switch tabs with `SituationView.Vars.Set('situation_tab','key')` and test with `HasValue`; vanilla `reformation.gui` has two such tabs.
- `BuildingType.ShowForPlayer` returns false in Observer Mode, hiding building upgrade chains; use `Or(BuildingType.ShowForPlayer, IsObserving)` so upgrade paths render while observing (tested 1.4.10, 2026-12-09).
- `GetCountry(tag)` binds a detail panel in O(1) for dynamically created tags (`AAA*`, such as building-based countries) in Observer Mode without iterating all countries in a datamodel (tested 1.4.10, 2026-12-08).
