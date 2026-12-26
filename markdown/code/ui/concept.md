# Hexga Ui: concepts and looks

A **concept** is what the code says: a state, and what the user can do with it. *"Pick 0..N sections among N."*
A **look** is how it is shown: tabs, a segmented control, headers that collapse...

The code only names the concept. The look is stored in the style, and can be changed for one element, without touching the code.

In the tables: **✓** already there, **+** to add. This file describes ideas, nothing here is a final api.

## Rules

1. **The look never changes the state.** Going from tabs to collapsing headers keeps the same sections open.
2. **The look never changes the rules.** A click or a `Shift` + click does the same thing with every look.
3. **A new look isn't a new type.** Before adding a `UiSomething`, search its concept below: it is often only a look.
4. **Some looks don't fit some states** (ex: a combo box can't show 40 open sections). Then another look is used, nothing is lost.

What decides how an element is drawn:

| | Decides | Ex | Today |
|---|---|---|---|
| Concept | the state and the actions | the open sections | the code |
| Look | the shape of the whole element | tabs, or collapsing headers | a parameter in the code (`UiToggleLook`...) |
| Layout | the size, the place, the axis | tabs on the left | `UiWidgetLayout` (per name) |
| Style | the colors, the sizes | the height of a tab | `UiStyle`, `UiStylePatch` (per name) |
| Theme | how each piece is painted | an underlined tab, 9 slices | `UiTheme` |

Only the look can't be stored per element yet: see [Where the look is stored](#where-the-look-is-stored).

## All the concepts

### Edit a value

| Concept | State | Looks |
|---|---|---|
| **Toggle**: yes or no | `bool` | ✓ checkbox, switch, button that stays pressed, chip, tab, item of a menu with a check mark<br>+ icon only (a pin, an eye, a lock) |
| **Choice**: pick among N | `T`, `Option<T>` or a set | ✓ radios, segmented control, tabs, chips, combo box<br>+ list of rows, cards with an image, `< value >` with two arrows |
| **Number**: a value in a range | a number | ✓ slider (horizontal, vertical), field to type or drag, field with `-` and `+`, stars<br>+ knob, bar filled by dragging it |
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
| **Actions**: a list or a tree of them | the one chosen | ✓ menu bar, context menu, radial menu, toolbar<br>+ `...` button that opens a menu, list with a search (command palette) |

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
| **Sections**: contents with a name, 0..N shown | the ones open | ✓ collapsing headers, accordion, dock, carousel; tabs and segmented control (the content is drawn by hand after)<br>+ list on the left, chips, all open with their titles |
| **Collection**: N similar items | the items, the ones selected | ✓ list, grid, table, masonry, pages<br>+ cards |
| **Tree**: items in items | the nodes open | ✓ indented headers<br>+ one column per level, path to click with the children of the last part |
| **Properties**: names and values | the values | ✓ name on the left, value on the right<br>+ name above the value, name inside the field |
| **Group**: things that go together | nothing | ✓ panel, border with a title, title and a separator<br>+ only a space |
| **Split**: share the space | the share of each part | ✓ bar to drag<br>+ fixed parts, one part at a time on a small screen |
| **Steps**: a choice where the order counts | the current one | ✓ stepper, breadcrumb, dots of a carousel<br>+ `2 / 5`, progress bar |
| **Overlay**: a content over the rest | open or not | ✓ window (in the ui or native), popup, side panel, modal<br>+ full screen |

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

**Collapsing headers** (what the debug menu does today): the content is under its name.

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

| State | Today | Idea |
|---|---|---|
| **Open** in the menu (`panels`) | collapsing headers | any look of Sections, with the click and `Shift` + click above |
| **Pinned**: still shown when the menu is closed (`pinned`) | checkbox in the content, and `(pinned)` after the name | a **Toggle** with the icon look: a pin on the line of the name |

With a list on the left (the best default here: 9 panels, in 4 categories):

```text
Performance          | Frame                       [pin]
 [Frame]      [pin]  |   60 fps
  Timeline           |
  Memory      [pin]  |
Resources            |
  Textures           |
```

- A click on the pin only pins: it doesn't open or close the section.
- The pin is filled when it is pinned. When it isn't, it could be shown only under the cursor, but a touch screen has no cursor:
  dimmed and always there is simpler.
- With a segmented control or tabs, there is no space for a pin on each name: it goes on the title of the content.
- "Collapse all sections" is only useful when the sections are collapsing headers: a click already closes the others.

More generally, a name can have small **actions on its line** (pin, close, detach...). They belong to the concept of Sections, and
each look puts them where it can.

## Where the look is stored

From the strongest to the weakest:

1. **The element**, by its name: `"debug_sections"` is a list on the left.
2. **The code**, when it asks for a look.
3. **The style**, for the whole concept: all the Sections are tabs.
4. **The default** of the concept.

The name is first, so a designer can change a look without the code. Files like `layouts.ron` already have a `UiWidgetLayout` for each
name (text, icon, size, align, axis, style): the look is one more field.

```ron
// Idea, doesn't exist yet.
widgets: {
    "debug_sections": (look: Some(sections(side_list))),
    "difficulty": (look: Some(choice(segmented))),
    "volume": (look: Some(number(knob))),
}
```

- Each concept has its own list of looks: a knob for a Toggle makes no sense. If the file asks for it, the look is ignored, with a
  warning in the editor.
- The editor of the debug menu (UI design) can show the looks of the selected element: it is a Choice.
- A look can have its own parameters: the side of the list, one line or several for the chips.
- It could depend on the space: a list on the left when it is wide, a combo box when it is narrow.

Today, only the named elements of the engine (`ui_named_button`, `ui_named_text`, `ui_named_panel`...) read these files. To choose a
look per element, the others need it too.

## To decide

1. **A click on an open section, when others are open**: keep only this one (same rule for every look), or close it (what people
   expect from a collapsing header)? *Proposal: the same rule everywhere.*
2. **Can the last open section be closed** in the debug menu? *Proposal: yes, it is 0..N.*
3. **The names of the elements**: a new parameter, or the hint already given to `ui_id`? *Proposal: a separate name. An id must be
   unique, while several elements can share the same look.*
4. **The look of the debug menu**: must it follow the style of the app? Today it has its own style, to stay usable when the one of the
   app is broken. *Proposal: keep its own style, and save its look with its other parameters.*
