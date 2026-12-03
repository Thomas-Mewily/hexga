use super::*;

pub trait GetPosition<T = float, const N: usize = 3>
where
    Vector<T, N>: Copy,
    T: Copy,
{
    fn pos(&self) -> Vector<T, N>;

    #[track_caller]
    fn x(&self) -> T
    where
        Vector<T, N>: HaveX<T>,
    {
        *self.pos().get_or_panic(Vector::<T, N>::X_INDEX)
    }
    #[track_caller]
    fn y(&self) -> T
    where
        Vector<T, N>: HaveY<T>,
    {
        *self.pos().get_or_panic(Vector::<T, N>::Y_INDEX)
    }
    #[track_caller]
    fn z(&self) -> T
    where
        Vector<T, N>: HaveZ<T>,
    {
        *self.pos().get_or_panic(Vector::<T, N>::Z_INDEX)
    }
    #[track_caller]
    fn w(&self) -> T
    where
        Vector<T, N>: HaveW<T>,
    {
        *self.pos().get_or_panic(Vector::<T, N>::W_INDEX)
    }
}

/// Changes the position of something.
///
/// Not every position can be applied (a grid view can not move outside its grid...).
/// The methods taking `&mut self` (`set_*`, `move_*`) return `false` when the position was refused,
/// and the builder methods taking `self` (`with_*`, `moved_*`) ignore it.
pub trait SetPosition<T = float, const N: usize = 3>
where
    Vector<T, N>: Copy,
    T: Copy,
{
    /// Changes the position.
    ///
    /// Returns `false` if this position can not be applied: `self` is then left as it was.
    fn set_pos(&mut self, pos: Vector<T, N>) -> bool;

    /// Changes the position on the x axis only, see [`Self::set_pos`].
    fn set_x(&mut self, x: T) -> bool
    where
        Vector<T, N>: HaveX<T>,
        Self: GetPosition<T, N>,
    {
        let mut p = self.pos();
        p.set(Vector::<T, N>::X_INDEX, x);
        self.set_pos(p)
    }
    /// Changes the position on the y axis only, see [`Self::set_pos`].
    fn set_y(&mut self, y: T) -> bool
    where
        Vector<T, N>: HaveY<T>,
        Self: GetPosition<T, N>,
    {
        let mut p = self.pos();
        p.set(Vector::<T, N>::Y_INDEX, y);
        self.set_pos(p)
    }
    /// Changes the position on the z axis only, see [`Self::set_pos`].
    fn set_z(&mut self, z: T) -> bool
    where
        Vector<T, N>: HaveZ<T>,
        Self: GetPosition<T, N>,
    {
        let mut p = self.pos();
        p.set(Vector::<T, N>::Z_INDEX, z);
        self.set_pos(p)
    }
    /// Changes the position on the w axis only, see [`Self::set_pos`].
    fn set_w(&mut self, w: T) -> bool
    where
        Vector<T, N>: HaveW<T>,
        Self: GetPosition<T, N>,
    {
        let mut p = self.pos();
        p.set(Vector::<T, N>::W_INDEX, w);
        self.set_pos(p)
    }

    /// Builder version of [`Self::set_pos`].
    ///
    /// If the position is refused, `self` is returned as it was, without any error:
    /// use [`Self::set_pos`] to know if it was applied.
    fn with_pos(mut self, pos: Vector<T, N>) -> Self
    where
        Self: Sized,
    {
        self.set_pos(pos);
        self
    }
    /// Builder version of [`Self::set_x`].
    ///
    /// If the position is refused, `self` is returned as it was, without any error:
    /// use [`Self::set_x`] to know if it was applied.
    fn with_x(mut self, x: T) -> Self
    where
        Vector<T, N>: HaveX<T>,
        Self: Sized + GetPosition<T, N>,
    {
        self.set_x(x);
        self
    }
    /// Builder version of [`Self::set_y`].
    ///
    /// If the position is refused, `self` is returned as it was, without any error:
    /// use [`Self::set_y`] to know if it was applied.
    fn with_y(mut self, y: T) -> Self
    where
        Vector<T, N>: HaveY<T>,
        Self: Sized + GetPosition<T, N>,
    {
        self.set_y(y);
        self
    }
    /// Builder version of [`Self::set_z`].
    ///
    /// If the position is refused, `self` is returned as it was, without any error:
    /// use [`Self::set_z`] to know if it was applied.
    fn with_z(mut self, z: T) -> Self
    where
        Vector<T, N>: HaveZ<T>,
        Self: Sized + GetPosition<T, N>,
    {
        self.set_z(z);
        self
    }
    /// Builder version of [`Self::set_w`].
    ///
    /// If the position is refused, `self` is returned as it was, without any error:
    /// use [`Self::set_w`] to know if it was applied.
    fn with_w(mut self, w: T) -> Self
    where
        Vector<T, N>: HaveW<T>,
        Self: Sized + GetPosition<T, N>,
    {
        self.set_w(w);
        self
    }

    /// Moves by `v`, see [`Self::set_pos`].
    fn move_by(&mut self, v: impl Into<Vector<T, N>>) -> bool
    where
        Vector<T, N>: Add<Vector<T, N>, Output = Vector<T, N>>,
        Self: GetPosition<T, N>,
    {
        self.set_pos(self.pos() + v.into())
    }
    /// Moves by `-v`, see [`Self::set_pos`].
    fn move_neg_by(&mut self, v: impl Into<Vector<T, N>>) -> bool
    where
        Vector<T, N>: Sub<Vector<T, N>, Output = Vector<T, N>>,
        Self: GetPosition<T, N>,
    {
        self.set_pos(self.pos() - v.into())
    }

    /// Moves on the x axis only, see [`Self::set_pos`].
    fn move_x(&mut self, x: T) -> bool
    where
        Vector<T, N>: HaveX<T> + Zero + Add<Vector<T, N>, Output = Vector<T, N>>,
        Self: GetPosition<T, N>,
    {
        self.move_by(Vector::<T, N>::ZERO.with_x(x))
    }
    /// Moves on the y axis only, see [`Self::set_pos`].
    fn move_y(&mut self, y: T) -> bool
    where
        Vector<T, N>: HaveY<T> + Zero + Add<Vector<T, N>, Output = Vector<T, N>>,
        Self: GetPosition<T, N>,
    {
        self.move_by(Vector::<T, N>::ZERO.with_y(y))
    }
    /// Moves on the z axis only, see [`Self::set_pos`].
    fn move_z(&mut self, z: T) -> bool
    where
        Vector<T, N>: HaveZ<T> + Zero + Add<Vector<T, N>, Output = Vector<T, N>>,
        Self: GetPosition<T, N>,
    {
        self.move_by(Vector::<T, N>::ZERO.with_z(z))
    }
    /// Moves on the w axis only, see [`Self::set_pos`].
    fn move_w(&mut self, w: T) -> bool
    where
        Vector<T, N>: HaveW<T> + Zero + Add<Vector<T, N>, Output = Vector<T, N>>,
        Self: GetPosition<T, N>,
    {
        self.move_by(Vector::<T, N>::ZERO.with_w(w))
    }

    /// Moves backward on the x axis only, see [`Self::set_pos`].
    fn move_neg_x(&mut self, x: T) -> bool
    where
        Vector<T, N>: HaveX<T> + Zero + Add<Vector<T, N>, Output = Vector<T, N>>,
        T: Neg<Output = T>,
        Self: GetPosition<T, N>,
    {
        self.move_x(-x)
    }
    /// Moves backward on the y axis only, see [`Self::set_pos`].
    fn move_neg_y(&mut self, y: T) -> bool
    where
        Vector<T, N>: HaveY<T> + Zero + Add<Vector<T, N>, Output = Vector<T, N>>,
        T: Neg<Output = T>,
        Self: GetPosition<T, N>,
    {
        self.move_y(-y)
    }
    /// Moves backward on the z axis only, see [`Self::set_pos`].
    fn move_neg_z(&mut self, z: T) -> bool
    where
        Vector<T, N>: HaveZ<T> + Zero + Add<Vector<T, N>, Output = Vector<T, N>>,
        T: Neg<Output = T>,
        Self: GetPosition<T, N>,
    {
        self.move_z(-z)
    }
    /// Moves backward on the w axis only, see [`Self::set_pos`].
    fn move_neg_w(&mut self, w: T) -> bool
    where
        Vector<T, N>: HaveW<T> + Zero + Add<Vector<T, N>, Output = Vector<T, N>>,
        T: Neg<Output = T>,
        Self: GetPosition<T, N>,
    {
        self.move_w(-w)
    }

    /// Builder version of [`Self::move_by`].
    ///
    /// If the position is refused, `self` is returned as it was, without any error:
    /// use [`Self::move_by`] to know if it was applied.
    fn moved_by(mut self, v: impl Into<Vector<T, N>>) -> Self
    where
        Vector<T, N>: Add<Vector<T, N>, Output = Vector<T, N>>,
        Self: Sized + GetPosition<T, N>,
    {
        self.move_by(v);
        self
    }
    /// Builder version of [`Self::move_neg_by`].
    ///
    /// If the position is refused, `self` is returned as it was, without any error:
    /// use [`Self::move_neg_by`] to know if it was applied.
    fn moved_neg_by(mut self, v: impl Into<Vector<T, N>>) -> Self
    where
        Vector<T, N>: Sub<Vector<T, N>, Output = Vector<T, N>>,
        Self: Sized + GetPosition<T, N>,
    {
        self.move_neg_by(v);
        self
    }

    /// Builder version of [`Self::move_x`].
    ///
    /// If the position is refused, `self` is returned as it was, without any error:
    /// use [`Self::move_x`] to know if it was applied.
    fn moved_x(mut self, x: T) -> Self
    where
        Vector<T, N>: HaveX<T> + Zero + Add<Vector<T, N>, Output = Vector<T, N>>,
        Self: Sized + GetPosition<T, N>,
    {
        self.move_x(x);
        self
    }
    /// Builder version of [`Self::move_y`].
    ///
    /// If the position is refused, `self` is returned as it was, without any error:
    /// use [`Self::move_y`] to know if it was applied.
    fn moved_y(mut self, y: T) -> Self
    where
        Vector<T, N>: HaveY<T> + Zero + Add<Vector<T, N>, Output = Vector<T, N>>,
        Self: Sized + GetPosition<T, N>,
    {
        self.move_y(y);
        self
    }
    /// Builder version of [`Self::move_z`].
    ///
    /// If the position is refused, `self` is returned as it was, without any error:
    /// use [`Self::move_z`] to know if it was applied.
    fn moved_z(mut self, z: T) -> Self
    where
        Vector<T, N>: HaveZ<T> + Zero + Add<Vector<T, N>, Output = Vector<T, N>>,
        Self: Sized + GetPosition<T, N>,
    {
        self.move_z(z);
        self
    }
    /// Builder version of [`Self::move_w`].
    ///
    /// If the position is refused, `self` is returned as it was, without any error:
    /// use [`Self::move_w`] to know if it was applied.
    fn moved_w(mut self, w: T) -> Self
    where
        Vector<T, N>: HaveW<T> + Zero + Add<Vector<T, N>, Output = Vector<T, N>>,
        Self: Sized + GetPosition<T, N>,
    {
        self.move_w(w);
        self
    }
    /// Builder version of [`Self::move_neg_x`].
    ///
    /// If the position is refused, `self` is returned as it was, without any error:
    /// use [`Self::move_neg_x`] to know if it was applied.
    fn moved_neg_x(mut self, x: T) -> Self
    where
        Vector<T, N>: HaveX<T> + Zero + Add<Vector<T, N>, Output = Vector<T, N>>,
        T: Neg<Output = T>,
        Self: Sized + GetPosition<T, N>,
    {
        self.move_neg_x(x);
        self
    }
    /// Builder version of [`Self::move_neg_y`].
    ///
    /// If the position is refused, `self` is returned as it was, without any error:
    /// use [`Self::move_neg_y`] to know if it was applied.
    fn moved_neg_y(mut self, y: T) -> Self
    where
        Vector<T, N>: HaveY<T> + Zero + Add<Vector<T, N>, Output = Vector<T, N>>,
        T: Neg<Output = T>,
        Self: Sized + GetPosition<T, N>,
    {
        self.move_neg_y(y);
        self
    }
    /// Builder version of [`Self::move_neg_z`].
    ///
    /// If the position is refused, `self` is returned as it was, without any error:
    /// use [`Self::move_neg_z`] to know if it was applied.
    fn moved_neg_z(mut self, z: T) -> Self
    where
        Vector<T, N>: HaveZ<T> + Zero + Add<Vector<T, N>, Output = Vector<T, N>>,
        T: Neg<Output = T>,
        Self: Sized + GetPosition<T, N>,
    {
        self.move_neg_z(z);
        self
    }
    /// Builder version of [`Self::move_neg_w`].
    ///
    /// If the position is refused, `self` is returned as it was, without any error:
    /// use [`Self::move_neg_w`] to know if it was applied.
    fn moved_neg_w(mut self, w: T) -> Self
    where
        Vector<T, N>: HaveW<T> + Zero + Add<Vector<T, N>, Output = Vector<T, N>>,
        T: Neg<Output = T>,
        Self: Sized + GetPosition<T, N>,
    {
        self.move_neg_w(w);
        self
    }
}
