use std::ops::RangeBounds;

use super::*;

/*
pub trait UiLayout
{
    fn checkbox(&mut self, checked: &mut bool);
    fn button(&mut self) -> UiButton;

    fn progressbar<V,R>(&mut self, value: &V, range: &R)
        where R: RangeBounds<V>, V: UiLayout;
    
    fn slider<V,R>(&mut self, value: &mut V, range: &R)
        where R: RangeBounds<V>, V: UiLayout;

    fn slider_mut<V,R>(&mut self, value: &mut V, range: &mut R)
        where R: RangeBounds<V>, V: UiLayout;

    fn set_separator(&mut self, axis: SeparatorAxis);
    fn list<I,Item>(&mut self, items: I) where I: IntoIterator<Item = Item>;
}
*/

pub trait UiDrawer
{
    
}

pub trait UiElement
{
    type Param;
    fn draw(&mut self,)
}

pub type SeparatorAxisIndex = u8;

pub enum SeparatorAxis
{
    X, 
    Y,
    /// Max of the current viewport
    Max,
    /// Min of the current viewport
    Min,
}

pub struct UiButton
{
    pub state: ButtonStateEvolution,
    pub hover: bool,
}