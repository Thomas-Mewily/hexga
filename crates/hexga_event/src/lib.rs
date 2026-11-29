pub mod prelude {
    pub use super::traits::*;
}

pub mod traits {
    //pub use super::HandleEventWithContext;
    pub use super::EventHandler;
}

/*
pub trait HandleEventWithContext<E, Ctx: ?Sized =()>
{
    fn handle_event_with(&mut self, event: E, ctx: &mut Ctx) -> Option<E>;
    //fn update(&mut self);
}
*/

/*
#[derive(Debug)]
pub struct WithContext<'a,V,Ctx>
{
    pub value: &'a mut V,
    pub context: &'a mut Ctx,
}
*/

pub trait EventHandler<E> {
    fn handle_event(&mut self, event: E) -> Option<E>;
}

/*
pub trait EventDispatcher : GetMut<Self::EventID, Output=EventID> + Remove<Self::EventID, Output=EventID>
{
    type EventID;
    fn receive_event(&mut self, event: E) -> Self::EventID;
    //fn dispatch_events<H>(&mut self, handler: &mut E);
    
    //fn dispatch_next_event<H>(&mut self, handler: &mut E) -> Option<>
}
*/

/*
impl<E,Ctx,S> HandleEventWithContext<E, Ctx> for S where S: HandleEvent<E>, Ctx: ?Sized
{
    fn handle_event_with(&mut self, event: E, ctx: &mut Ctx) -> Option<E> {
        let _ = ctx;
        self.handle_event(event)
    }
}
*/
