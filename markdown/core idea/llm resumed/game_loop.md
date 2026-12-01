# Game loop

Open questions about the main loop design, with pros and cons. State as of 2026-11-29.

## Current state

- The engine only uses [`EventHandler<E>`](../../crates/hexga_event/src/lib.rs). The old `App` trait is commented out in [app.rs](../../experimental/hexga_event_loop/src/app/app.rs).
- Raw layer (`hexga_event_loop`): the handler receives `EventLoopMessage<'a, Ev> { message, event_loop }` and must use `Error = AppError`. The event loop travels inside the event because winit only creates windows while the loop is active.
- Engine layer (`hexga_engine`): the game implements `EventHandler<AppMessage>` with `Error: Debug`. The engine runner initializes the GPU and the surface, then forwards messages. An error is logged and the app exits.
- Still singletons: `Draw`, `WINDOW`, `GRAPHICS`. `dt` is still a bare `Duration` in `AppFlow::Update(dt)`.

## Core idea

A game is just an event handler. Update and draw are events too.

```rust
pub type EventResult<T = (), E = ()> = Result<Option<T>, E>;

pub trait EventHandler<E> {
    type Error;
    fn handle_event(&mut self, event: E) -> EventResult<E, Self::Error>;
}
```

`Ok(None)`: consumed. `Ok(Some(event))`: not consumed, passed on. `Err`: failure.

If an `App` trait comes back, it is only sugar on top: it keeps `message` / `dispatch_message` and routes each event type to `update`, `draw`, `event`... It is never required.

- Pro: one trait from winit down to the smallest widget. Composing is forwarding.
- Pro: the engine runner, the game and a component are the same kind of thing.
- Con: matching messages by hand is verbose for a small game.
- Con: everything a handler needs (time, context) has to travel inside the event.

## Requirements

- No generic noise. Avoid `impl<'a> App<(), AppCtx<'a>> for MyApp`: two parameters and a lifetime for a context that was `()`.
- No `&mut ctx` passed to every function.
- Nothing per-call (like `dt`) read from a singleton.
- No panic on a recoverable failure, like an asset that fails to load.
- Reusable at every scale: game, scene, widget.
- Works with a macroquad-like async main.
- From [hexga_engine.md](../hexga_engine.md): async without blocking (web), headless run (tests, servers), cloneable state (rollback multiplayer).

## 1. Event type

The event is an `AppFlow` or a user type, `AppEvent` by default. A handler may use only custom events and never see `AppEvent`.

One way: platform events get mapped into the user type with `fn from_app_event(ev: AppEvent) -> Option<Self>`. `None` means ignored, and a handler of `Never` receives nothing.

Generic parameter (`App<E = AppEvent>`):
- Pro: a component can live under several parent event types.
- Con: inference at `run` can be ambiguous.

Associated type (`type Event`):
- Pro: one event type per handler, simpler signatures.
- Con: a component is locked to a single event type.

Status: open.

## 2. Time, by value

Update and draw take a generic time parameter, defaulting to:

```rust
pub struct AppTime {
    pub dt: Duration,
    pub time_update: Time,
    pub time_draw: Time,
    pub tick_update: Tick,
    pub tick_draw: Tick,
}
```

Events probably receive it too, with `dt = 0`.

- Pro: a parent can pause or slow down a child by passing it a scaled time. A global `dt` can't.
- Pro: testable and replayable.
- Con: one more value carried by every message.

Still open:
- Where it lives: inside the message (`AppFlow::Update(T)`, `Event(E, T)`) or next to it.
- Fixed or variable update step. It decides whether `tick_update` matters and whether draw needs an interpolation factor.

Status: decided (by value, no singleton). The two points above are open.

## 3. Errors

Event, update and draw can fail. Shape: `Result<Option<E>, Error>`.

Associated `type Error` (current `EventHandler`):
- Pro: precise error types, no allocation, `no_std` friendly.
- Con: children with different error types need conversions.
- Con: every runner has to bound it (`Error: Debug` in the engine, `Error = AppError` in the raw layer).

A single boxed `AppError`:
- Pro: `?` works everywhere, composition is free.
- Con: allocation, type erasure.

Forwarding to a child, either way:

```rust
let Some(ev) = self.ui.handle_event(ev)? else { return Ok(None) };
```

Still open: what happens at the root. Today: log and exit. Should a parent be able to catch a child's error and recover?

Status: "can fail" is decided. Associated type for now.

## 4. Sending events back

The engine sends events to itself (`GpuReady`, `SurfaceReady`) through the proxy, because GPU init is async. Doubt: should users get this too?

Without a producer, a custom event can only come from the platform mapping. But storing and managing a sender in the main loop is annoying too.

Keep it engine-only:
- Pro: smallest API.
- Con: custom events have nowhere to come from.

Typed `AppSender<E>`, separate from the engine's own events:
- Pro: threads, network and async tasks can talk to the game.
- Con: one more thing to store and pass around.

Futures whose result is delivered as an event:
- Pro: nothing to manage, e.g. `spawn(async { load().await.map(MyEvent::LevelLoaded) })`.
- Con: needs an executor driven by the event loop (the waker wakes the loop through the proxy).

Status: open.

## 5. Messages and dispatcher

A state receives a message and sends back 0..n messages to a dispatcher. A state never sends a message to itself: only the dispatcher routes it back. A sent message gets an ID: it can be queried while pending, and cancelled.

- Pro: no re-entrancy, sending only queues.
- Pro: every message is visible: logging, replay, debugging, rollback.
- Pro: timers and futures fit as pending messages, with the same query and cancel API.
- Con: needs somewhere to send to: a context, or the return value.
- Con: delivery order must be defined: before this frame's draw, or next frame?
- Con: two states can ping-pong forever, so it needs a per-frame budget.

Unclear: how the `App` trait follows this.

Status: postponed.

## 6. Context

Components can't update or draw alone: they need graphics, assets, input, the dispatcher... No singleton, and it must work with `#[hexga::main]`.

`&mut Ctx` parameter, with `Ctx` owned by the runner:
- Pro: explicit, testable. No lifetime when `Ctx` is an owned struct.
- Pro: reusable components through bounds: `impl<C: HasMut<Graphics>> ... for Sprite`.
- Con: one more parameter on every call. Passing it around is the main complaint.

Context inside `self` (`self` = `&mut Data` + `&mut Ctx`):
- Pro: methods look context-free.
- Con: the view must be rebuilt on every call and can't be stored.
- Con: a lifetime on every component (`impl<'a> ... for View<'a>`), the original pain.

Context inside the event (what the raw layer does with `EventLoopMessage`):
- Pro: still a single `EventHandler<E>`, no extra parameter.
- Con: the event has a lifetime, so bounds become `for<'a> EventHandler<Msg<'a>>`.
- Con: an unconsumed event drags the context back with it.

No context: components emit messages (draw commands, load requests) instead of calling the engine:
- Pro: pure state, trivially headless, testable and cloneable.
- Con: overhead of building commands.
- Con: queries that need an answer now (text size, input state) don't fit.

Singleton or thread-local (macroquad, today's `Draw`):
- Pro: simplest to use.
- Con: hard to test, one game per thread, hidden dependencies.

Status: postponed.

## 7. Async main: `#[hexga::main]`

Macroquad-like, but still an `EventHandler` underneath:

```rust
#[hexga::main]
async fn main() -> AppResult {
    let tex = load_texture("player.png").await?;
    loop {
        let frame = AppLoop.next_frame().await; // frame.time: AppTime, by value
        Draw.geometry(&triangle, &[0, 1, 2]);
    }
}
```

The macro wraps the future in a type that implements `EventHandler` and polls it on each draw.

- Pro: state is plain local variables. Async loading reads naturally.
- Con: an async main is a root, not a component.
- Con: events become a queue drained each frame, not callbacks.
- Con: pause and resume (Android loses the surface) must block `next_frame`.
- Con: no borrow from the engine can be held across an `.await`.

`AppLoop` as a ZST:
- Pro: `AppLoop.next_frame()` reads well, same style as `Draw` ([zst_struct.md](zst_struct.md)).
- Con: a ZST holds nothing, so there is a global or thread-local behind it.

`AppLoop` as a value injected by the macro (`async fn main(mut app: AppLoop)`):
- Pro: no singleton.
- Con: `app.` everywhere, and helpers need it passed in.

Status: wanted. The `AppLoop` form is open.

## 8. Reuse for small components

- The trait must not require `'static`, `Sized` or a constructor. Only `run` does.
- Keep it dyn-compatible: `Box<dyn EventHandler<E, Error = ...>>` for scene stacks.
- Useful blanket impls: `Box<H>`, `Option<H>` (`None` = disabled).

## Tensions

- "No singleton" vs. "macroquad style": `Draw`, `WINDOW`, `GRAPHICS` and a ZST `AppLoop` are all singletons underneath.
- "No `&mut ctx`" vs. "components need context" vs. "no singleton": one of the three has to give.
- "Update and draw are events" vs. "time by value": the time has to travel inside the message.
