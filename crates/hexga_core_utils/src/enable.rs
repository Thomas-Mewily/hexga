pub trait Enable
{
    fn is_enable(&self) -> bool;
}

pub trait SetEnable
{
    fn set_enable(&mut self, enable: bool);
}

pub trait EnableExt: Enable
{
    fn is_disable(&self) -> bool { !self.is_enable() }
}

impl<T: Enable + ?Sized> EnableExt for T {}

pub trait SetEnableExt: SetEnable
{
    fn enable(&mut self) { self.set_enable(true); }

    fn disable(&mut self) { self.set_enable(false); }

    fn set_disable(&mut self, disable: bool) { self.set_enable(!disable); }
}

impl<T: SetEnable + ?Sized> SetEnableExt for T {}
