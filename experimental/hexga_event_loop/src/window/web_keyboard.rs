//! The keyboard on the screen of a phone, on the web: the browser only shows it for a text input of the page, so an invisible one
//! gets the focus. What is typed in it is sent to the app as keys.
use crate::app::{AppEventAction, AppEventCustom, AppProxy, AppSendEvent, AsyncEvent};
use crate::input::{Key, KeyCode, KeyCodeNative, KeyEvent, KeyLocation, KeyModifiersFlags, KeyNamed, KeyRepeat, KeyState};
use hexga_core::prelude::*;
use std::cell::{Cell, RefCell};
use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::{HtmlCanvasElement, HtmlTextAreaElement, KeyboardEvent, KeyboardEventInit};
use winit::platform::web::WindowExtWebSys;

thread_local! {
    static INPUT: RefCell<Option<(HtmlTextAreaElement, HtmlCanvasElement)>> = const { RefCell::new(None) };
    static OPEN: Cell<bool> = const { Cell::new(false) };
}

/// What the input always has, so that there is something to erase: nothing is sent when an empty one is erased.
const EMPTY: &str = " ";
/// Invisible, but shown: the browser doesn't open the keyboard for a hidden one. At `16px`, iOS doesn't zoom on it.
const STYLE: &str = "position:fixed;left:0;top:0;width:1px;height:1px;padding:0;border:0;outline:0;opacity:0;resize:none;pointer-events:none;font-size:16px";

/// The input has the focus instead of the canvas: the window didn't really lose it.
pub(crate) fn is_open() -> bool {
    OPEN.get()
}

/// Makes the input of the canvas of `window`: it sends the keys as long as the page lives.
pub(crate) fn listen<Ev: AsyncEvent>(window: &winit::window::Window, proxy: &AppProxy<Ev>) {
    let input = web_sys::window().and_then(|window| window.document()).and_then(|document| document.create_element("textarea").ok());
    let (Some(canvas), Some(input)) = (window.canvas(), input.and_then(|input| input.dyn_into::<HtmlTextAreaElement>().ok())) else {
        return;
    };
    for (name, value) in [("style", STYLE), ("aria-hidden", "true"), ("tabindex", "-1"), ("autocomplete", "off"), ("autocapitalize", "off"), ("autocorrect", "off"), ("spellcheck", "false")] {
        let _ = input.set_attribute(name, value);
    }

    // The difference with what it was: also right when the keyboard replaces a word by another one.
    let (typed, proxy) = (input.clone(), proxy.clone());
    let mut before = String::from(EMPTY);
    let on_input = Closure::<dyn FnMut()>::new(move || {
        let after = typed.value();
        let same: usize = before.chars().zip(after.chars()).take_while(|(a, b)| a == b).map(|(c, _)| c.len_utf8()).sum();
        for _ in before[same..].chars() {
            send(&proxy, KeyCode::Backspace, Key::Named(KeyNamed::Backspace), false);
        }
        if after.len() > same {
            send(&proxy, KeyCode::Unknow(KeyCodeNative::Unknow), Key::Text(after[same..].into()), true);
        }
        before = after;
        if before.is_empty() {
            before.push_str(EMPTY);
            typed.set_value(EMPTY);
        }
    });
    let _ = input.add_event_listener_with_callback("input", on_input.as_ref().unchecked_ref());
    on_input.forget();

    // The keys that type nothing (`Enter`, the arrows...) and the shortcuts: the canvas reads them, as always.
    let to = canvas.clone();
    let on_key = Closure::<dyn FnMut(KeyboardEvent)>::new(move |event: KeyboardEvent| {
        let key = event.key();
        let types = key.chars().count() == 1 && !event.ctrl_key() && !event.meta_key();
        if types || event.is_composing() || matches!(key.as_str(), "Backspace" | "Unidentified" | "Process" | "Dead") {
            return;
        }
        event.prevent_default();
        let init = KeyboardEventInit::new();
        init.set_key(&key);
        // Some screen keyboards don't give the code of the key.
        let code = event.code();
        init.set_code(if code.is_empty() { &key } else { &code });
        init.set_location(event.location());
        init.set_repeat(event.repeat());
        init.set_ctrl_key(event.ctrl_key());
        init.set_shift_key(event.shift_key());
        init.set_alt_key(event.alt_key());
        init.set_meta_key(event.meta_key());
        init.set_cancelable(true);
        if let Ok(copy) = KeyboardEvent::new_with_keyboard_event_init_dict(&event.type_(), &init) {
            let _ = to.dispatch_event(&copy);
        }
    });
    for name in ["keydown", "keyup"] {
        let _ = input.add_event_listener_with_callback(name, on_key.as_ref().unchecked_ref());
    }
    on_key.forget();
    INPUT.set(Some((input, canvas)));
}

/// Types a key: down, then up.
fn send<Ev: AsyncEvent>(proxy: &AppProxy<Ev>, code: KeyCode, key: Key, types: bool) {
    let text = match &key {
        Key::Text(text) if types => Some(text.clone()),
        _ => None,
    };
    for (state, text) in [(KeyState::Down, text), (KeyState::Up, None)] {
        let event = KeyEvent { code, state, modifiers: KeyModifiersFlags::EMPTY, repeat: KeyRepeat::NotRepeated, key: key.clone(), location: KeyLocation::Standard, text };
        let _ = proxy.send_event(AppEventCustom::Event(AppEventAction::Key(event)));
    }
}

/// Shows or hides the keyboard.
pub(crate) fn show(show: bool) {
    // Not borrowed while the focus moves: the browser calls the listeners at once.
    let Some((input, canvas)) = INPUT.with_borrow(|input| input.clone()) else {
        return;
    };
    if show {
        if !input.is_connected()
            && let Some(body) = web_sys::window().and_then(|window| window.document()).and_then(|document| document.body())
        {
            input.set_value(EMPTY);
            let _ = body.append_child(&input);
        }
        OPEN.set(true);
        let _ = input.focus();
    } else if OPEN.replace(false) {
        let _ = input.blur();
        let _ = canvas.focus();
    }
}
