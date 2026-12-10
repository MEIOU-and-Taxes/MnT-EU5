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

- An hbox or vbox placed directly in a plain `widget` stretches to the widget's full size, so a background on it covers everything. Boxes hug their content only inside another layout box.
- A `widget` never grows with its children. Under vertical expanding, a widget column collapses to about 0 height and its sections overlap. Use a vbox with `minimumsize`.
- A `widget` parent stretches its single child; a `vbox` parent does not stretch an inner wrapper vbox. Put rows directly in the column vbox. A two-column tooltip that fills its width: `hbox = { layoutpolicy_horizontal = expanding  vbox = { using = layoutpolicy_expanding ... }  vbox = { using = layoutpolicy_expanding ... } }`.
- Layouts reserve space for hidden children unless `ignoreinvisible = yes`. A visible but empty container still takes the layout `spacing`.
- For list rows, use a `vbox` with `datamodel`, not `dynamicgridbox`. Dynamicgridbox items do not inherit width from `layoutpolicy_horizontal = expanding`, and the rows collapse to their smallest size.
- Scroll areas clip only with `scissor = yes`. A horizontal scrollbar must define track, slider, dec_button and inc_button; a bare scrollbar crashed the game when the window opened. An empty `button = { }` part draws nothing; give the slider `using = default_scrollbar_button` and a texture.
- An hbox row squeezes a child that has only a preferred height below its margins. Set `minimumsize` on framed boxes and scroll areas.
- Replacing a template block (such as `corner_flavor_texture`) drops its spriteType and spriteborder. Restore them, or the art stretches.
- In a `type`, a `block "x"` inside a `blockoverride "y"` cannot be reached by the instance's `blockoverride "x"`. Templates take no `$param$` and cannot sit inside a `types` block.
- Jomini keeps the last definition of a template, whole. Two mods that define the same template silently drop one (the game's `gui.log` notes "both definitions are in mods"). A block-level `using` puts its widgets at the top of the content list. A `using` that names an undefined template does nothing.
- `tooltipwidget = { using = X }` is expanded at load, not on hover. A cycle (A uses B, B uses A) recurses forever and crashes before the game reaches InGame, with no GUI error.
- A `tooltipwidget` takes one child and no properties. A `visible` or `datacontext` there logs "Malformed item desc" and is dropped. Guard a tooltip with `tooltip_enabled = "[...]"` on its parent, as vanilla does.
- Tooltip lists: `TooltipListScrollArea` with `autoresize_axis = vertical`, `block_scrollarea` maxsize `{ -1 300 }`, and a fixedgridbox as content. A vbox there leaves empty space.
- Tooltip tables: `TooltipTableHeader` needs a `TooltipListBase` parent. Wrap manual rows in `TooltipListRowContent` and a vbox; rows added to a vanilla `TooltipListBase` can go in directly. Header text must be plain loc text (no concept links), set through `blockoverride "tableheader_text"`, and that block must stay on several lines. `blockoverride "block_title"` does not show a header.
- Scripted widget: the outer `widget` needs `datacontext = "[GetPlayer]"` and `visible = "[Country.IsValid]"`, and the inner element must be a `window`. Otherwise nothing renders and nothing logs. A floating panel: `layer = topbar`, an `alwaystransparent = yes` outer widget, a `movable = yes` inner window.
- Map markers: a container with three or more direct children often skips layout passes, and the unit info hbox fails to render.
- Map modes: `gradient_width = 0` with `gradient_color_mult = 0` removes all color.
- A polling timer needs `on_finish = TriggerAnimation` on its start line. `visible = no` on the timer widget stops the loop. The loop runs in real time, also while paused. `onvaluechanged` takes only one action.
- `max_update_rate`: a higher number updates less often; 30 is about twice a second, -2 never updates. A throttled element does not evaluate when created or shown; it stays empty until its first tick.
- `piechart` angles: 90 is twelve o'clock.
- Vanilla progress bars share one `progress_bar_min_max` block between segments, so all segments must span equal ranges.
- `messagetypes` load only from the exact path `main_menu/gui/messagetypes.txt`. Other file names in that folder are never read.
- The building and production method panels show goods amounts to two decimals; an input under 0.01 is invisible.
- Goods icon convention: the goods icon at 80% in the top left, a badge over it. Icons need mipmaps and the vanilla near-black outline.
- A datamodel builds every item fully even when a `visible` filter hides all but one. A detail page per item over a long list lags.
- A location in an area that mixes sea and land shows as a sea zone on hover (`area.cpp:635`).
