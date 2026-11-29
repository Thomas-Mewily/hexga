can you put my main concern about the game loop into @markdown/core_idea/game_loop.md  . Make it direct to the point, pro and const


Keep the message/dispatch etc. You see, a game is just an event handler / HandleEvent<E>, even stuff like update/draw is an event.  fn event(&mut self, ev: E) -> AppResult<Option<E>>.

Make the Update and Draw parameter generic, default them to struct AppTime { pub dt: Duration, pub time_update: Time, pub time_draw: Time, pub tick_update: Tick, pub tick_draw: Tick }. Event should also receive it I guess. (with dt=0)


"Without a sender, a custom E is pointless, because nothing could ever produce MyEvent::LevelLoaded"
Yeah but managing it in the main loop also suck. Futur also exist in that case




Keep the message/dispatch etc. You see, a game is just an event handler / HandleEvent<E>, even stuff like update/draw is an event.  fn event(&mut self, ev: E) -> AppResult<Option<E>>.

Make the Update and Draw parameter generic, default them to struct AppTime { pub dt: Duration, pub time_update: Time, pub time_draw: Time, pub tick_update: Tick, pub tick_draw: Tick }. Event should also receive it I guess. (with dt=0).

"Without a sender, a custom E is pointless, because nothing could ever produce MyEvent::LevelLoaded"
Yeah but managing it in the main loop also suck. Futur also exist in that case.

There also anotherthings I'm not sure :
My pov on archietcture it that a state receive message, and should be able to also send back as many (or 0 message) back to a dispacther. A state can never send message to itself, only using a event dispatch that will redirect it for ex. Message when sended get an ID, and it should be possible to query a message (if not send), cancel it inide the dispatcher etc

I want App follow that phylosophi but i'm not sure how.

Also, every component can't be updated / draw on their own, they need some context. Should the context be part of the App trait and receive &mut Ctx ? Or should the context be stored inside self (self = &mut Data + &mut Context) ? or any other idea (but no singleton), while also making the macro #[hexga::main]  work ?

I like your #[hexga::main] and receving the next_frame (next_frame need to be part inside a ZST idk how to nameit AppLoop ? AppLoop.next_frame(); }




make GpuError log and exit instead of panicking