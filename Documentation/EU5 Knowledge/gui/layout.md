# GUI Layout

## Clausewitz/Jomini GUI Layout Reference

Keywords: GUI layout, containers, hbox, vbox, widget, layout policy, templates, types, blocks, animation, crash, debug tools
Related: [GUI Layout](#gui-layout), [More Layout Facts (EU5)](#more-layout-facts-eu5), [More Data Binding Facts](data-binding.md#more-data-binding-facts), [Hot Reload](../testing-and-debugging.md#hot-reload)

Source: https://ck3.paradoxwikis.com/Interface (CK3 wiki, July 2026) Applies to: CK3, Victoria 3, EU5, Imperator (shared Jomini GUI engine)

### Container Types

#### Static containers

**`window`**: Movable container (`movable = yes`). Background via templates. Children outside window not clickable unless `allow_outside = yes`. Clicking brings to front (same layer).

**`widget`**: Static container (clicking doesn't bring to front). The general-purpose box.

**`margin_widget`**: Like widget, resizable with margins. Allows windows resizing for different screen sizes.

**`container`**: No fixed size (set `maximumsize`). Auto-resizes to fit children (including invisible ones). Use `ignoreinvisible = yes` to ignore invisible children.

#### Flex containers

**`flowcontainer`**: Arranges children in horizontal row, resizes to fit. `direction = vertical` for vertical. Can't have fixed size. Children can't have positions (set automatically). Use `ignoreinvisible = yes` to ignore invisible children.

**`hbox` / `vbox`**: Arranges children horizontally (hbox) or vertically (vbox).
- Spreads along width/height
- Can't have fixed size; resizes by content or parent (by layout policy)
- Limited by `minimumsize`, `maximumsize`, `min_width`, `max_width`, margins
- Ignore invisible children by default (`ignoreinvisible = no` to change)
- Accept datamodels for lists
- Auto-center; **don't use `parentanchor`** (breaks layout)
- Use `expand = {}` to push things to one side

#### Data containers

**`dynamicgridbox`**: Only with datamodels. Arranges items vertically (`flipdirection = yes` for horizontal). Items can be different sizes. Can lag with very long lists.

**`fixedgridbox`**: Like dynamicgridbox but all items fixed size (table-like). Better performance with long lists. Cannot ignore invisible items.

**`overlappingitembox`**: Only with datamodels. Arranges horizontally, overlaps if longer than box size.

**`scrollarea`**: Widget with scrollbars (appear if content larger than size). Disable with `scrollbarpolicy_horizontal = always_off`, `scrollbarpolicy_vertical = always_off`.

#### Interactive elements

**`button`**: Clickable. `onclick` and `onrightclick` (include `button_ignore = none` for right-click). No texture by default. Fixed size or resized by children.

**`icon`**: Displays texture. Can store children (widget-like). Flip with `mirror = horizontal` / `mirror = vertical`.

**`textbox`**: Shows text. Fixed or auto-resized. `elide = right` / `elide = left` for truncation. `multiline = yes` for multiline.

### Layout Policies

Set via `layoutpolicy_horizontal` and `layoutpolicy_vertical` on children of hbox/vbox.

| Policy | Behavior |
|--------|----------|
| `fixed` (default) | Keeps original size. Cannot grow or shrink. |
| `expanding` | Grows to parent width/height. Cannot shrink below original. **Highest priority.** Multiple expanding children split space equally. |
| `growing` | Like expanding but lower priority. Won't grow if an expanding sibling exists. |
| `preferred` | Grows or shrinks depending on available space. |
| `shrinking` | Can shrink below original size. Cannot grow. |

All respect `minimumsize`, `maximumsize`, `min_width`, `max_width`.

**Rule of thumb**: "use expanding policies on a vbox and `expand = {}` after it. This solves 90% of problems."

#### Examples

Basic ordering:
```
hbox = {
    button_round = {}
    button_round = {}
}
```

Expanding to parent width:
```
hbox = {
    layoutpolicy_horizontal = expanding
    button_round = {}
    button_round = {}
}
```

Group children left, push rest right:
```
hbox = {
    layoutpolicy_horizontal = expanding
    button_round = {}
    button_round = {}
    expand = {}
}
```

Expanding children fill equally:
```
hbox = {
    layoutpolicy_horizontal = expanding
    button_standard = { layoutpolicy_horizontal = expanding }
    button_standard = { layoutpolicy_horizontal = expanding }
}
```

Expanding vs growing priority:
```
hbox = {
    max_width = 400
    layoutpolicy_horizontal = expanding
    button_standard_small = { layoutpolicy_horizontal = expanding }
    button_standard_small = { layoutpolicy_horizontal = growing }
}
```
The expanding child takes priority over the growing one.

### Positioning

- `position = { X Y }`: relative to top-left (or parent anchor)
- `parentanchor = [left|right|top|bottom|hcenter|vcenter]`: combinable with `|` (e.g. `right|vcenter`)
- `size = { WIDTH HEIGHT }`: fixed dimensions
- `minimumsize` / `maximumsize`: constraints
- `min_width` / `max_width`: width constraints
- `margin`, `margin_top`, `margin_bottom`, `margin_left`, `margin_right`: spacing around content
- `spacing`: gap between children (hbox/vbox)

**Warning**: Do NOT use `parentanchor` in hbox/vbox with expanding policies; use `expand = {}` instead.

### Key Properties

| Property | Description |
|----------|-------------|
| `visible = [condition]` | Boolean expression controlling visibility |
| `alpha = [0.0-1.0]` | Opacity (float type) |
| `allow_outside = yes` | Children clickable/show tooltips outside parent bounds |
| `resizeparent = yes` | Child resizes parent (**dangerous if multiple children**) |
| `ignoreinvisible = yes/no` | Whether layout calculations skip invisible children |
| `alwaystransparent = yes` | Widget doesn't intercept mouse events |
| `scissor = yes` | Clips children to widget bounds |
| `filter_mouse = all` | Blocks mouse events from passing through |
| `autoresize = yes` | Auto-resize to fit content |
| `elide = right/left` | Truncate text with ellipsis |
| `multiline = yes` | Allow text wrapping |
| `mirror = horizontal/vertical` | Flip icon texture |
| `movable = yes` | Window can be dragged |
| `layer = top/middle/...` | Rendering layer |

### Templates, Types, and Blocks

**Template**: Named property block, reused with `using = Template_Name`. Global across all .gui files. `local_template` for file-scoped.
```
template Window_Size_Sidebar {
    size = { 610 100% }
}
```

**Type**: Named widget element, always inside a types group:
```
types Standard_Types {
    type text_single = textbox {
        ...
    }
}
```

**Block/blockoverride**: Named override points in templates/types:
```
# In type definition:
block "text" { text = "default_text" }

# In instance:
blockoverride "text" { text = "actual text" }

# Clear a block:
blockoverride "text" {}
```

### Data Binding

**datacontext**: References a single game object scope:
```
datacontext = "[CharacterWindow.GetCharacter]"
```

**datamodel**: References a list for iteration:
```
datamodel = "[CharacterWindow.GetChildren]"
```

Works with: `vbox`, `hbox`, `flowcontainer`, `dynamicgridbox`, `fixedgridbox`, `overlappingitembox`.

**Variable lists**:
```
datamodel = "[GetPlayer.MakeScope.GetList('list_name')]"
```

**Single item from list**:
```
datacontext_from_model = {
    datamodel = "[EventWindowData.GetOptions]"
    index = "1"
}
```

### Animation States

```
state = {
    name = _show
    alpha = 0.5
    duration = 0.5
    bezier = { 0.25 0.1 0.25 1 }
    start_sound = { soundeffect = "event:..." }
    on_start = "[...]"
    on_finish = "[...]"
}
```

**Predefined state names** (auto-trigger):
- `_show` / `_hide`: visibility changes
- `_mouse_hierarchy_enter` / `_mouse_hierarchy_leave`: hover
- `_mouse_press` / `_mouse_click` / `_mouse_release`: click events
- `daily_tick` / `monthly_tick`: periodic

**Manual triggers**:
- `onclick = "[PdxGuiWidget.TriggerAnimation('state_name')]"` (scoped)
- `onclick = "[PdxGuiTriggerAllAnimations('state_name')]"` (global)

**Auto-trigger**:
- `trigger_on_create = yes`: fires when widget created
- `trigger_when = [condition]`: fires when condition met

### UI Variable System (GetVariableSystem)

Non-persistent string variables for UI state (tabs, toggles). Reset on game restart.

| Function | Returns | Description |
|----------|---------|-------------|
| `Toggle('name')` | void | Clears if exists, creates if not |
| `Set('name', 'string')` | void | Sets variable to string value |
| `Clear('name')` | void | Removes variable |
| `ClearIf('name', Condition)` | void | Removes if condition true |
| `Exists('name')` | bool | True if variable exists |
| `HasValue('name', 'string')` | bool | True if variable equals string |
| `Get('name')` | CString | Returns stored string |
| `SetOrToggle('name', 'string')` | void | Clears if same string, else sets |

**Toggle pattern**:
```
button = { onclick = "[GetVariableSystem.Toggle('show_panel')]" }
widget = { visible = "[GetVariableSystem.Exists('show_panel')]" }
```

**Tab pattern**:
```
button = { onclick = "[GetVariableSystem.Set('tabs', 'tab_1')]" }
button = { onclick = "[GetVariableSystem.Set('tabs', 'tab_2')]" }
widget = { visible = "[GetVariableSystem.HasValue('tabs', 'tab_1')]" }
widget = { visible = "[GetVariableSystem.HasValue('tabs', 'tab_2')]" }
```

### Known Crash Causes

- Setting 100% size on hbox/vbox
- Using hbox/vbox inside flowcontainer
- `resizeparent = yes` on multiple children in same parent (even if one invisible)
- Type referencing itself (infinite recursion)
- Syntax errors (missing brackets/quotes)

### In-Game Debug Tools

#### GUI Debug (`tweak gui.debug`)
- Green border highlights elements on hover
- Tooltip shows file and line number
- Alt+Left-click cycles through overlapping layers
- Alt+Right-click opens source file in editor

#### GUI Editor (Ctrl+F8 / `gui_editor`)
- Edit mode: select, move (right-click drag), resize elements
- Hierarchy view: reorder, context menu
- Properties panel: edit values, add properties
- Ctrl+S saves, Ctrl+Z/Y undo/redo
- Warning: editing a type affects ALL instances

#### Console Commands
- `reload gui [file]`: hot-reload .gui files
- `reload texture [file]`: hot-reload textures
- `dump_data_types`: export available data functions to log files
- `release_mode`: show error counter

## GUI Layout

Keywords: GUI layout, scroll area, scrollbar, expanding, debug overlay
Related: [Clausewitz/Jomini GUI Layout Reference](#clausewitzjomini-gui-layout-reference), [More Layout Facts (EU5)](#more-layout-facts-eu5), [More Data Binding Facts](data-binding.md#more-data-binding-facts), [Hot Reload](../testing-and-debugging.md#hot-reload)

Reference: the Clausewitz/Jomini section at the top of this page. Debug overlay: launch with `-debug_mode`, use `2D Tools`.

Widgets do not clip children by default. Set `scissor = yes` to enable clipping.

A list that must fill a panel and stay at the top: do not use vanilla `scroll_list`. Its viewport resizes to the content and centres a short list. Use a plain `scrollarea` with `using = layoutpolicy_expanding` and `autoresizescrollarea = no`. Put a `scrollwidget` in it, with one vbox that has `using = layoutpolicy_expanding` and ends with `expand = {}`. Precedent: `cc_army_policy.gui` (Consolidated Command), `tdj_titles_hub.gui` (Titles and De Jure Lands).

## More Layout Facts (EU5)

Keywords: GUI layout, sizing, stretch, collapse, hidden children, scroll area, scrollbar, tooltip, tooltipwidget, table, scripted widget, map marker, map mode, timer, update rate, crash
Related: [Clausewitz/Jomini GUI Layout Reference](#clausewitzjomini-gui-layout-reference), [GUI Layout](#gui-layout), [More Data Binding Facts](data-binding.md#more-data-binding-facts), [Hot Reload](../testing-and-debugging.md#hot-reload)

- An `hbox` or `vbox` placed directly inside a plain `widget` stretches to the widget's full size. A background on that box therefore covers the whole widget. Boxes hug their content only when their parent is another layout box. In one mod, an estate card built this way blanked the whole location illustration behind it.
- To float a small card over a picture, copy vanilla's location illustration overlay (`location_window.gui`). A transparent full-size box fills the widget, and `expand = { }` spacers push content to the wanted corner. The visible card is an inner box with a fixed policy that sizes to its content.
- A `widget` never grows to fit its children. Under vertical expanding, a column built from a `widget` collapses to about 0 height, so every section in it draws on top of the next. Use a `vbox` or `hbox` with `minimumsize` instead.
- A `widget` parent stretches its single child, but a `vbox` parent does not stretch an inner wrapper `vbox` to its full width. Rows inside such a wrapper cramp to the middle. Put the rows directly in the column `vbox`.
- A two-column tooltip body needs each column to fill half the width and grow with its rows. Use `hbox = { layoutpolicy_horizontal = expanding  vbox = { using = layoutpolicy_expanding ... }  vbox = { using = layoutpolicy_expanding ... } }` with the rows as direct children of each column. A column `vbox` with `size = { 50% -1 }` stacks height correctly but cramps its content, and labels truncate to dashes.
- Layouts reserve space for hidden children unless the box sets `ignoreinvisible = yes`; vanilla sets it 297 times. The flag skips only hidden children. A visible but empty container, such as a datamodel list whose items all hide, still takes the layout `spacing`. Put always-present items first, or use `spacing = 0`.
- For list rows, use a `vbox` with `datamodel`, not a `dynamicgridbox`. Items in a `dynamicgridbox` do not inherit width from `layoutpolicy_horizontal = expanding`, so each row collapses to its smallest size: tiny flags and slivers of cut-off text. A `vbox` with `datamodel` iterates the same list and passes the layout policies down. A `dynamicgridbox` is still fine for a grid of fixed-size items.
- A scroll area clips its content only with `scissor = yes`; without it, children draw outside the area.
- A horizontal scrollbar (`scrollbar_horizontal = { scrollbar = { ... } }`) must define track, slider, dec_button and inc_button. The engine's default scrollbar type has only a slider, and a bare scrollbar crashed the game with an access violation when the window opened.
- An empty `button = { }` scrollbar part draws nothing, so the slider is invisible. Give the slider `using = default_scrollbar_button texture = "gfx/interface/scrollbars/scrollbar_slider.dds"`.
- An `hbox` row squeezes a child that has only a preferred height until it is shorter than its own margins. Set `minimumsize` on framed boxes and on scroll areas. Put the frame and padding on an outer box around the scroll area, not on the area or its content; `bg_cabinet_card_frame` draws a border about 4 px thick inside the box, so the padding must be larger than that.
- Replacing a template block (such as `corner_flavor_texture`) drops the block's `spriteType` and `spriteborder` along with it, so the art stretches. Restore both in your replacement.
- In a `type`, a `block "x"` placed inside a `blockoverride "y" { ... }` cannot be reached by an instance's `blockoverride "x"`. The override silently does not apply: in one test the tooltip showed "default" titles and an empty string pair list ("None."). Expose the whole tooltip as one type-level block, `tooltipwidget = { block "x_tooltip" {} }`, and let each instance supply the full tooltip.
- GUI templates take no `$param$` arguments, and a `template` cannot sit inside a `types` block.
- Jomini keeps only the last loaded definition of a template, whole; it never merges two definitions. When two mods define the same template, one silently disappears. The only trace is a line in the game's `gui.log` that says "both definitions are in mods".
- Two mods can extend one vanilla template in any load order. Both define an identical shell of that template that ends in `using = modA_extension` and `using = modB_extension`. Each mod then defines only its own uniquely named extension template. A `using` that names an undefined template does nothing, so either mod also works alone.
- A block-level `using` puts its widgets at the top of the content list, before the inline children, whatever its position in the file. To keep the merged widgets where you wrote them, wrap the `using` in an inline box: `vbox = { layoutpolicy_horizontal = expanding spacing = 10 ignoreinvisible = yes using = <template> }`. Without the `spacing` and `ignoreinvisible`, the sections inside lose their gap and hidden sections leave empty gaps.
- `tooltipwidget = { using = X }` is expanded at load, like a macro, not when the player hovers. A cycle (A uses B, B uses A, directly or through other tooltips) therefore recurses forever. The game crashes before it reaches InGame, with no GUI error that names the file. A drill-down tooltip must never link back up to a tooltip that can reach it; keep a concept link there instead.
- A `tooltipwidget` takes exactly one child and no properties. A `visible` or `datacontext` inside it logs "Malformed item desc", and the engine drops it. The tooltip then loses its context and spams "Scoped object ... is not valid (---)". Put datacontexts on the parent, and guard the tooltip with `tooltip_enabled = "[...]"` on the parent, as vanilla does about 30 times (`tooltip_enabled = "[Country.IsValid]"`). The engine then never builds the tooltip while the scope is missing.
- For a tooltip list that scrolls, use `TooltipListScrollArea` with `autoresize_axis = vertical` and `block_scrollarea` with maxsize `{ -1 300 }`. Use a `fixedgridbox` as content (for example `addcolumn` 400 and `addrow` 30). A `vbox` there reports the full height of the list, so the tooltip leaves empty space below the visible rows.
- A tooltip table header (`TooltipTableHeader`) needs a `TooltipListBase` parent; placed bare in `tooltip_content` it does not render correctly. Wrap manual rows (`TooltipManualTableField`) in `TooltipListRowContent` and a `vbox` with `layoutpolicy_horizontal = expanding`. Rows appended to an existing vanilla `TooltipListBase` can go in directly, without the wrapper.
- Set the table header text through `blockoverride "tableheader_text"` with a loc key of plain text. The header does not resolve concept links, either inline or inside the loc value. Keep that blockoverride on several lines: compacted to one line, it fails to parse and the header silently disappears.
- `blockoverride "block_title"` on `TooltipListBase` does not show a header for manual rows: it defaults to `visible = no` and needs a `StringPairList` data context. Concept-linked headers work only there, in datamodel tables built with `TooltipListColumnContent`.
- A scripted widget renders only with this shell: the outer `widget` has `datacontext = "[GetPlayer]"` and `visible = "[Country.IsValid]"`, and the inner element is a `window`, not a `widget`. Without any one of these, nothing renders and nothing logs. For a floating panel, give the outer widget `layer = topbar`, `size = { 100% 100% }` and `alwaystransparent = yes`, and give the inner window `movable = yes`.
- On map markers, a container with three or more direct children often skips its layout passes. The unit info `hbox` (`unit_marker_item_unit_info`) then fails to render, mostly at screen edges and in dense clusters. With no extra children it never failed; with one it rarely failed. Put all overlay elements into one wrapper widget, so the container holds only that wrapper and `unit_marker_item_unit_info`, and keep the vanilla type definition unchanged.
- In a map mode, `gradient_width = 0` together with `gradient_color_mult = 0` removes all color from the map.
- INJECT into a vanilla map mode merges new fields: `INJECT:local_population_growth = { secondary_map_color = { ... } }` keeps the engine `color_mode` and adds script stripes. A map mode with `color_mode` ignores `tooltip_key` and logs "Setting color_mode AND tooltip_key: tooltip_key will be ignored" (1.4.9, 2026-12-12).
- A GUI polling timer is a 0x0 widget with two states: `state = { name = X_start trigger_on_create = yes next = X on_finish = "[PdxGuiWidget.TriggerAnimation('X')]" }` and `state = { name = X duration = 0.02 on_finish = "[GetScriptedGui(...).Execute(...)]" next = X }`. Without the `on_finish = TriggerAnimation` on the start state, the loop never runs. The loop runs in real time, also while the game is paused (tested 2026-10-08).
- `visible = no` on the timer widget stops the loop. This held inside a datamodel item card, even though vanilla's `taxing_init` box also uses `visible = no`.
- A button with `action_tooltip = { on_action = ... }` loses the second click of a fast series: the first and third clicks work. The press clears an "already fired" flag, but a double-click event replaces the second press and does not clear it, so the release does nothing. The window is the Windows double-click time (500 ms by default) and 32 pixels. Plain `onclick` buttons do not have this flag. No GUI property changes it for all buttons. An `ondoubleclick` with the same command on the same button should run the lost click. The Windows environment variable `SDL_MOUSE_DOUBLE_CLICK_TIME=0` should make every click a normal press, which also turns off `ondoubleclick` (1.4.10, read from the exe, not tested in game, 2026-12-21).
- `onvaluechanged` takes only one action; a second `onvaluechanged` line never runs. To make a slider apply its effects while the player drags it, let a polling timer run the scripted GUI.
- `max_update_rate` throttles how often a widget evaluates its data. A higher number updates less often: 6 is mild, 30 is about twice a second, and -2 never updates (vanilla `map_markers.gui:178`). Set on a parent, it covers the whole subtree (tested 2026-08-03).
- A throttled element does not evaluate when it is created or shown; it stays empty until its first timer tick, so hiding and showing it cannot force a refresh. On a tooltip root this opens an empty, oversized shell that snaps into place when the values arrive, so never throttle tooltips. For always-visible readouts about 30 works well; a heavy throttle such as 600 shows stale values after the player switches location.
- In a `piechart`, the `startangle` and `endangle` value 90 is twelve o'clock.
- Vanilla progress bars with thresholds (`situation_disaster_progressbar_with_thresholds`) share one `progress_bar_min_max` block between the mid and high segments, so all segments must span equal ranges. A different span, such as 75 to 100, goes in `progress_threshold_bar_extra`.
- The engine loads message types only from the exact path `main_menu/gui/messagetypes.txt`. A file with any other name in that folder is never read and logs no error; the types stay unregistered, and the game warns "Failed to find message type" at runtime. Ship a full copy of vanilla's `messagetypes.txt` with your entries appended, and sync it again after every vanilla patch.
- The building and production method panels show goods amounts to two decimals. An input of 0.007 shows as 0.01 or 0.00, so the player cannot see its real size. Round every recipe input and output to two decimals and keep each at 0.01 or above; salt as a small ingredient is the usual offender.
- A vanilla goods modifier icon puts the goods icon at 80% (51 of 64 px) in the top left, with a badge over it. Scale both by two for a 128 px icon.
- Goods icons need mipmaps and vanilla's near-black outline. Icons without them look ragged in game.
- A datamodel builds every item in full even when a `visible` filter hides all but one. In one mod, a stock detail page of about 3,000 lines was built for each of 63 companies. The long `visible` expression also ran every frame, so opening the page caused a lag spike. For a detail page, bind one `datacontext` to the selected object, read from a variable, and gate it with `visible` on that object's `IsValid`.
- A location in an area that mixes sea zones and land reads as a sea zone on hover. The engine logs `area.cpp:635: Area contains both coastal sea and land areas!` at load. This is a display bug the game survives, not a crash. Areas that mix lakes and land are fine; vanilla has 237 of them.
- Vanilla building list rows (`build_location_lateralview.gui`, `building_view.gui`, `production_lateralview.gui`) fix row height at 50 px (`addrow = 60`), assuming at most 2 production method slots. Buildings with 3 to 4 PM slots overflow both `GetBuildingSlots` (`4 x 24 px`) and `Building.GetProductionMethods` (`4 x 18 px`). Wrap 3+ slot circles into a `2x2` `dynamicgridbox` (`22x22`) and cap row efficiency lines with `DataModelLast(Building.GetProductionMethods, '(int32)2')` (tested 1.4.10, 2026-12-10).
- `piechart` slices can draw black gaps unless slice values use `Select_float` cleanly with a fixed visible slice count (tested 1.4.10, 2026-12-08).
