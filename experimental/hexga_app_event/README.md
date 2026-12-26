🚧 **Warning: Experimental Crate!** 🚧

This crate is currently in **beta** and **experimental**.
It is subject to **breaking changes** in future releases.
Use it at your own risk, and keep in mind that the API may change in future versions.

# Hexga App Event

The events of an app, as plain data: they don't depend on a window or a graphic backend.

- `AppEventAction`: a key, the mouse, a touch, a gesture of the fingers (scroll, zoom, rotate), a gamepad, the window, a file dropped on it, the clipboard...
- `AppEvent` and `AppFlow`: the events, and the flow of the app (update, draw, pause...).
- `InputState`: the state of the keyboard, the mouse, the touches and the gamepads, made from the events.
- `GestureReader`: makes the gestures (`GestureEvent`) from the touches.

`hexga_event_loop` sends them, read with winit and gilrs. The conversions from their types are behind the features `winit` and
`gilrs`.
