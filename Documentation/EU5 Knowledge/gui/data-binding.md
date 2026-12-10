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

- GUI functions take objects, not keys. A `Scope` converts with `.Location`, not `.GetLocation`. In tooltip text use a bracketed getter: `datacontext = "[Scope.GetGoods]"`. `GetGoodsIcon()` needs `Scope.GetGoods.Self`.
- `text = "LOC_KEY"` looks up loc, then resolves `[...]` in the result. `raw_text = "[expr]"` skips the loc lookup but resolves the expression.
- Read a variable map: `<owner>.MakeScope.GetVariableFromVariableMap('map', <key>.MakeScope).GetValue`; test a key with `.IsSet`. `VariableMapContainsKey` does not exist, and the parser blames "Invalid promote 'MakeScope'" instead.
- Datamodels can iterate lists that script built: `datamodel = "[War.MakeScope.GetList('x')]"`, `"[Country.MakeScope.GetList('x')]"`. Per-row variables: `[Country.MakeScope.GetVariable('x').GetValue|0]`, gated with `.IsSet`.
- A dead country in a datamodel is safe in `datacontext` and `[Country.IsValid]`, but any method call on it crashes with no log. Gate all content behind `visible = "[Country.IsValid]"` on a wrapper; hidden children never evaluate.
- `GetVariable('x').GetCountry` on a country variable does not compile in the international organization panel.
- `GetVariableSystem.Set`, `HasValue` and `SetOrToggle` take only strings. An int argument (`Location.GetId`) fails the whole expression: the click does nothing, and a failed `visible` defaults to shown. Wrap ints with `ToString_int32(...)`. `EqualTo_int32` takes raw ints.
- In one `[...]` expression, `GuiScope.AddScope(...)` works beside one other scope accessor, but fails beside two or more (for example `Divide_CFixedPoint(SubUnit.GetStrength, SubUnit.GetMaxStrength)`). The order does not matter.
- Scripted GUIs run through `GetScriptedGui('x').Execute(GuiScope.SetRoot(...).AddScope(...).End)`.
- To choose a texture by a computed key, use `GetConceptTexture(<key>)` with one game concept per key (`shown_in_encyclopedia = no` to hide it). A path built with `Concatenate` and passed to `texture` draws nothing.
- Native sort buttons (`sort_by_key_button`) bind only to sort keys the engine registers for a few vanilla views. Scripted international organizations have none, and hand-placed buttons spam "FetchData failed for 'SortKey.*'". For a sortable table, use `common/attribute_columns` with a `select_trigger` generic action.
- Situation panels use one base type, `situation_panel = lateralview`, and offer extra tabs through `situation_extra_tabs_content` and `situation_extra_tab_panels`.
