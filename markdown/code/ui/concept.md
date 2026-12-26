# Hexga Ui: concepts and looks

A **concept** is what the code says: a state, and what the user can do with it. *"Pick 0..N sections among N."*
A **look** is how it is shown: tabs, a segmented control, headers that collapse...

The code only names the concept. The look is stored in the style, and can be changed for one element, without touching the code.

In the tables: **✓** already there, **+** to add.

## In the code

One call per concept, without any look. The type of the state says how many can be picked, the style or a file says the look:

| Concept | Call | Type | Looks |
|---|---|---|---|
| Toggle | `ui_checkbox(&mut bool, name)` | `UiCheckbox` | `UiToggleLook` |
| Choice | `ui_choice(&mut state, &[(value, name)])` | `UiChoice` | `UiChoiceLook` |
| Sections | `ui_sections(&mut state, &[(value, name)], content)` | `UiSections` | `UiSectionsLook` |
| Number | `ui_number(&mut float, range)` | `UiNumber` | `UiNumberLook` |
| Actions | `ui_actions(&[UiMenuItem])` | `UiActions` | `UiActionsLook` |
| Overlay | `ui_floating(title, &mut open)` | `UiFloating` | `UiFloatingLook` |
| Collection | `UiCollection::new(fields, count).show(ui, field)` | `UiCollection` | `UiCollectionLook` |

- `ui_switch`, `ui_radios`, `ui_slider`, `ui_rating` still exist: the same concepts, but the code asks for a look.
- The `looks` example shows every concept with a combo box for its look.

## Rules

1. **The look never changes the state.** Going from tabs to collapsing headers keeps the same sections open.
2. **The look never changes the rules.** A click or a `Shift` + click does the same thing with every look.
3. **A new look isn't a new type.** Before adding a `UiSomething`, search its concept below: it is often only a look.
4. **Some looks don't fit some states** (ex: a combo box can't show 40 open sections). Then another look is used, nothing is lost.

What decides how an element is drawn:

| | Decides | Ex | Today |
|---|---|---|---|
| Concept | the state and the actions | the open sections | the code |
| Look | the shape of the whole element | tabs, or collapsing headers | `UiStyle::look`, `UiWidgetLayout::look` (per name) |
| Layout | the size, the place, the axis | tabs on the left | `UiWidgetLayout` (per name) |
| Style | the colors, the sizes | the height of a tab | `UiStyle`, `UiStylePatch` (per name) |
| Theme | how each piece is painted | an underlined tab, 9 slices | `UiTheme` |

See [Where the look is stored](#where-the-look-is-stored).

## All the concepts

### Edit a value

| Concept | State | Looks |
|---|---|---|
| **Toggle**: yes or no | `bool` | ✓ checkbox, switch, button that stays pressed, chip, tab, icon only (a pin), item of a menu with a check mark |
| **Choice**: pick among N | `T`, `Option<T>` or a set | ✓ marks (radios or boxes), segmented control, tabs, chips, combo box, list of rows, `< value >` with two arrows<br>+ cards with an image |
| **Number**: a value in a range | a number | ✓ slider (horizontal, vertical), field to type or drag, field with `-` and `+`, stars, knob<br>+ bar filled by dragging it |
| **Range**: a min and a max | two numbers | ✓ slider with two thumbs<br>+ two fields |
| **Text** | `String` | ✓ field, area on several lines, password, search, code<br>+ text that becomes a field when clicked |
| **Color** | `Color` | ✓ small square that opens a picker, picker always open<br>+ palette, hex field alone |
| **Date** | `Date` | ✓ field that opens a calendar, calendar always open<br>+ three fields (day, month, year) |
| **Key binding** | a button | ✓ field that waits for a key<br>+ click a key of a `UiTutoKeyboard`, `UiTutoGamepad` or `UiTutoMouse` |

Color and date are the same idea: an editor that is **always open**, or **behind a button**. Any big editor could have both looks.

### Do something

| Concept | State | Looks |
|---|---|---|
| **Action** | clicked or not | ✓ button (text, image or both), link, item of a menu<br>+ icon only, with its name in a tooltip |
| **Actions**: a list or a tree of them | the one chosen | ✓ menu bar, context menu, radial menu, buttons, list, `...` button that opens a menu<br>+ list with a search (command palette) |

A toolbar without enough space could put its last actions in a `...` menu: same actions, another look.

### Show something

| Concept | State | Looks |
|---|---|---|
| **Text** | a text | ✓ title, body, caption, markdown |
| **Progress**: how much is done, or unknown | `Option<float>` | ✓ bar, ring (a spinner when unknown), pie, shade over an icon (a cooldown)<br>+ percentage alone, battery (`UiBatterie`), hearts |
| **Series**: values over time | a list of numbers | ✓ line, bars, sparkline (a plot without axes)<br>+ table, last value alone |
| **Repartition**: parts of a whole | parts with a name | ✓ pie, donut, bar of parts<br>+ table with percentages |
| **Message**: something happened | a text | ✓ toast, badge, floating text, status bar, tooltip<br>+ banner at the top, line in the console |
| **Input hint**: what to press | a button, a text | ✓ icon, icon with its label, whole device (`UiTuto...`) |

### Put things together

| Concept | State | Looks |
|---|---|---|
| **Sections**: contents with a name, 0..N shown | the ones open | ✓ collapsing headers, segmented control, tabs, chips, list on the left, combo box, arrows, carousel, all open with their titles; dock (apart: its state is a tree of places) |
| **Collection**: N similar items | the items, the ones selected | ✓ table, rows, cards; list, grid, masonry, pages (apart: the items have no fields) |
| **Tree**: items in items | the nodes open | ✓ indented headers<br>+ one column per level, path to click with the children of the last part |
| **Properties**: names and values | the values | ✓ name on the left, value on the right<br>+ name above the value, name inside the field |
| **Group**: things that go together | nothing | ✓ panel, border with a title, title and a separator<br>+ only a space |
| **Split**: share the space | the share of each part | ✓ bar to drag<br>+ fixed parts, one part at a time on a small screen |
| **Steps**: a choice where the order counts | the current one | ✓ stepper, breadcrumb, dots of a carousel<br>+ `2 / 5`, progress bar |
| **Overlay**: a content over the rest | open or not | ✓ window (in the ui or native), modal, popup, side panel, full screen |

### Rules shared by several concepts

They don't show something alone: they add something to another concept.

| Concept | State | Looks |
|---|---|---|
| **Selection**: some items of a collection, of a tree | `T`, `Option<T>` or a set: same rules as [Pick among N](#pick-among-n) | ✓ highlighted row or card (one only)<br>+ several, with a box at the start of each row |
| **Reorder**: move an item | the order | ✓ drag and drop<br>+ up and down arrows (gamepad), "move to..." in a menu |
| **Filter and sort** | a text, a field and a direction | ✓ click on the header of a table, search field<br>+ a choice above the rows or the cards |
| **Default value**: go back to it | the default | ✓ arrow at the end of the row (`ui_resettable`)<br>+ item of a context menu |

### Made of other concepts

| Concept | Made of | Looks |
|---|---|---|
| **Inspector**: edit any value | Properties, Tree | ✓ fields, RON or JSON text |
| **Files** | Tree and Collection, with a path | ✓ explorer, dialog<br>+ one column per level |
| **Conversation** | Text, then a Choice or an Action | ✓ dialogue box<br>+ bubbles under each other |
| **Virtual input**: type or move without a device | Actions | ✓ keyboard, joystick |

The curve editor, the node graph, the timeline and the viewport are not listed: they have a single look.

## Pick among N

Radios, tabs, a combo box, an accordion, a list on the left: always the same concept. Only two questions change.

**How many can be picked?** The type of the state already says it:

| State | Count | Ex |
|---|---|---|
| `T` | exactly 1 | difficulty, tabs of the settings |
| `Option<T>` | 0 or 1 | accordion, filter |
| a set (`DebugPanelFlags`...) | 0..N | sections of the debug menu, tags |

**What do the choices show?** Nothing more (a **Choice**), or a content each (**Sections**).

### What the inputs do

The same for every look:

| Input | Exactly 1 | 0 or 1 | 0..N |
|---|---|---|---|
| Click on a closed one | switch to it | switch to it | switch to it: the others close |
| Click on the only one open | nothing | close it | close it |
| Click on an open one, others are open | - | - | keep only this one |
| `Shift` + click | as a click | as a click | open or close it, the others don't change |

- `Shift` doesn't exist on a touch screen or a gamepad: a long press could do the same thing.
- With tags or filters, a plain click should add and not switch. So the rule of the click is a parameter of the concept
  (**switch** by default, or **add**), not of the look.

### How the sections can look

With three sections, `Frame` and `Memory` open:

**Collapsing headers**: the content is under its name.

```text
v Frame
    60 fps
v Memory
    120 MB
> Draw
```

**Segmented control, tabs or chips**: the names on a line, the contents under it.

```text
[ Frame ][ Memory ]  Draw
-------------------------
60 fps
-------------------------
120 MB
```

**List on the left**: for a lot of sections, it can be sorted by category.

```text
Performance  | Frame
 [Frame]     |   60 fps
 [Memory]    |----------
  Draw       | Memory
Resources    |   120 MB
  Assets     |
```

| Look | Good for | Not so good for |
|---|---|---|
| Collapsing headers | comparing sections, a narrow window | a lot of clicks and scrolling |
| Segmented control | 2 to 5 short names | more sections: no space |
| Tabs | exactly 1 open | several open: not usual, the selected ones must be easy to see |
| Chips | a lot of names, on several lines | long contents |
| List on the left | a lot of sections, with categories | a narrow window |
| Combo box | very little space | several open: only the names fit, not a click on each one |
| Carousel | exactly 1 open, touch screens | finding a precise section |
| All open | few short sections, printing | long contents |
| Dock | tools, editors | a simple menu |

When several are open and their names are in one place, their contents also need a rule: **one under the other** (default), **side by
side**, or **split** with a bar to drag.

## The debug menu

Its 9 panels are **Sections** (0..N open), with two states that don't depend on each other:

| State | Shown as |
|---|---|
| **Open** in the menu (`panels`) | any look of Sections, chosen in the menu, with the click and `Shift` + click above |
| **Pinned**: still shown when the menu is closed (`pinned`) | a **Toggle** with the icon look: a pin on the line of the name |

By default, a list on the left (9 panels, in 4 categories):

```text
Performance          | Frame
 [Frame]      [pin]  |   60 fps
  Timeline    [pin]  |
  Memory      [pin]  |
Resources            |
  Textures    [pin]  |
```

- A click on the pin only pins: it doesn't open or close the section.
- The pin is straight and bright when it is pinned, tilted and dimmed when it isn't. Always there: a touch screen has no cursor.
- With tabs or a segmented control, there is no space for a pin on each name: it goes on the title of the content.
- It has the **style of the app** (`DebugMenuParam::app_style`): people spend most of their time on it. When this style is broken,
  `Shift` + the key of the menu (`Shift + F7` by default, it follows the key when it is changed) or a checkbox goes to the default
  style, and back. If the menu is closed, `Shift` + the key opens it with the default style.

More generally, a name can have small **actions on its line** (pin, close, detach...): `UiSections::with_actions`. They belong to the
concept of Sections, and each look puts them where it can.

## Where the look is stored

From the strongest to the weakest:

1. **The element**, by its name: `"debug_sections"` is a list on the left.
2. **The code**, when it asks for a look.
3. **The style**, for the whole concept: all the Sections are tabs.
4. **The default** of the concept.

The name is first, so a designer can change a look without the code. Files like `layouts.ron` already have a `UiWidgetLayout` for each
name (text, icon, size, align, axis, style): the look is one more field.

The code gives the name before the element, and nothing else:

```rust
ui.ui_named("difficulty").ui_choice(&mut difficulty, DIFFICULTIES);
```

```ron
widgets: {
    "debug_menu_sections": (look: (sections: Some(tab))),
    "difficulty": (look: (choice: Some(button))),
    "volume": (look: (number: Some(knob))),
}
```

- Each concept has its own list of looks: a knob for a Toggle makes no sense. Only the look of the concept of the element is read.
- The editor (UI design in the debug menu) lists the looks of the selected name, once it was drawn. It also lists the names that are
  in the code but not in the file yet, and the looks of the whole theme.
- A name isn't an id: several elements can share it.
- To add: parameters for a look (the side of the list), and a look that depends on the space (a list when it is wide, a combo box when
  it is narrow).

## Decided

1. **A click on an open section, when others are open**, keeps only this one: the same rule for every look.
2. **The last open section can be closed**: it is 0..N.
3. **The name of a look is separate from the id.**
4. **The debug menu follows the style of the app**, with a way to go back to the default one.

## Not grouped yet

- `UiList` (drag, pages), `UiScrollList` and the masonry are still apart from `UiCollection`: their items have no fields.
- `UiDock` is still apart from Sections: it also stores where each section is.
- `UiSlider::range`, the text inputs, the colors and the dates have a single look.
