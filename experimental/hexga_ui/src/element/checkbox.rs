use super::*;

pub struct Checkbox<T>(T);

impl<D> Drawable<D> for Checkbox<&mut bool>
    where D: UiDrawer
{
    fn draw_in(&self, drawer: &mut D) {
        todo!()
        //drawer
    }
}
