make a new mod ui in the engine for immediate ui. Make the base traits and common type if needed inside a new crate hexga_ui) it's for used for immediate rendering.

Make a really dumb for now stuff to show.

Some stuff may have a fixed size (like checkbox) and don't need to occupy the whole space, while other stuff may occupy the whole space (list)




Should be possible to give custom id

# Include: 
- Automatic layout (but user can force a layout, there an option for the next layout)
- Lazy display over iterated (each element got a fixed size)
- Interface for displaying: 
    - text
    - checkbox
    - radios
    - separator
    - list/iterator
    - progress bar (rectangle)
    - button
...

https://m3.material.io/components






Ok, also include text. 
(Make an api for rendering text based on hexga_graphics and impl it)
For each ui element, use scissor to clip it to the requested area. 

It should also be possible to change the ui style easily. 
Basically UiDrawer is also a factorie of UiElement. When you display let's say a button, it's delegate to that factory type to create a button. The user can inspect/choose and edit this factory type. Make a clear separation between the back end data (text to display, hover info... stuff that is made up by the engine from the code) and front end/style data (like text size, margin, animation speed, how a checkbox, button, ... should look like...). 
The user can edit the factory to set the margin for ex, but he also can set/increase a the next margin manually to override auto generated margin.
margin = generated_margin * generated_coef + user_margin

UiDrawer should also impl EventHandler<AppEventAction> to receive message/event, and mark them consummed or not. (based on the last ui frame layout).

move AppEventAction to another crate like hexga_app_event ? (since they don't depend on a graphic backend, they are plain old data).


UiButton and UiCheckbox have a poor name and are a composition of 2 concept each:
- The invisible interarctible area (button = UiAreaPressable, checkbox: UiAreaToggle)
- The other common stuff... UiButton can have a text, image (ui button should be generic about what is inside it with a default type) inside, what to do when hover (text, image?... same generic type).

Similar to classic Immediate ui, there is just a single active, and hot ui element (ex: hovered).

The element can also have an hint for the element id <UiDrawer>.ui_id("foo"). /* classic ui code */.

An element can also be conditionnaly draw. It still reserved the space but nothings is draw
<UiDrawer>.ui_enable(true, /* stuff to draw like a button */).

The UiDrawer should memorise for how low an element have been visible, allowing the drawed element to query it for animation (like fading)

The example should also showcase scrolling list (created from a range of number from 0 to 1000000, just to showcase the lazyness of the displayed list using iterator, becaus the iterator can move skip/move to it N element. It's the UiDrawer that should also store the data for the scrolling, and it should be configurable.).

Ui scrolling state should store:

- the scroll value/Vec2 (because it can happen in both sens)
- scrolling param: (a new struct that don't hold the value for the current scrolling amount):
    - enum Continuity
    - how it is lerped with prev value
the user should also be able to get and set the scrolling state for a given element.

// Todo: move it to another crate, maybe hexga_utils ? 
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Default)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize), serde(rename_all = "snake_case"))]
pub enum Continuity {
    /// Any float.
    #[default]
    Continuous,
    /// Any int.
    Discrete,
}

(same for FocusAspect, FocusScaling, FocusRect, move them to a focus mod in hexga utils)

Also take a look at the focus api like

pub struct FocusRect<F: Float = float> { 
    /// In the world, `y` going up.
    pub asked: Rectangle2<F>,
    /// The part of the extra space put on the left (`x`) and below (`y`), from `0` to `1`. Default: half, so the rectangle is centered.
    pub center: Vector2<F>,
    pub aspect: FocusScaling,

    // Only for the rectangle to rectangle mapping, no scissor, no clip
}

maybe it can be useful ? Element can also indicate how to be centered.




also update and make new examples to showcase the ui.

also make other common ui element: an UiArea that must be between a min Option<max> size + maybe resiable ?

Window pop up ui element ?

list of element in a grid, in a x axis, in y axis, in min axis... 





Also make for UiDraw a cached api :
The next stuff depend on V. If V don't change, don't render it again.
the drawed stuff should be cachable I guess ? 
Only draw/make the next stuff 

fn cached<V: Hash>(value: &V, impl Fn(&V) -> ??? )

fn cached<V: Hash>(value: &V, impl Fn(&V) -> ??? )







move window in 0 frame. We know the old window position, we know the mouse move it.

Can detach an ui window to be a standalone application window (if supported by the platform, ie not web.)

also make text area/input text for ui




# Ui Window

can be minised ?
should support hidding the top like in paint/bordeless ?