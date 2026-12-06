use super::*;

/// The length of an array of component: Euclidean for float, Manhattan for integer.
pub trait ComponentLength: Sized + Copy {
    /// Euclidean `sqrt(x² + y² + ...)` for float, Manhattan `|x| + |y| + ...` for integer.
    fn component_length<const N: usize>(components: [Self; N]) -> Self;

    /// Float: divided by its length (zero when the length is zero).
    ///
    /// Integer: the biggest absolute component set to its sign, the others to zero (zero when every component is zero).
    ///
    /// Only for signed numbers: an unsigned direction can't point toward a smaller coordinate.
    fn component_normalized<const N: usize>(components: [Self; N]) -> [Self; N] where Self: NumberSigned;
}

map_on_float!(
    ($type_name: tt) =>
    {
        impl ComponentLength for $type_name
        {
            fn component_length<const N: usize>(components: [Self; N]) -> Self {
                components.iter().map(|x| x * x).sum::<Self>().sqrt()
            }
            fn component_normalized<const N: usize>(components: [Self; N]) -> [Self; N] {
                let length = Self::component_length(components);
                if length <= 0.0 { [0.0; N] } else { components.map(|x| x / length) }
            }
        }
    }
);

map_on_integer_signed!(
    ($type_name: tt) =>
    {
        impl ComponentLength for $type_name
        {
            fn component_length<const N: usize>(components: [Self; N]) -> Self {
                components.iter().map(|x| Abs::abs(*x)).sum()
            }
            fn component_normalized<const N: usize>(components: [Self; N]) -> [Self; N] {
                let mut result = [0; N];
                let mut biggest = 0;
                for (i, x) in components.into_iter().enumerate() {
                    let abs = Abs::abs(x);
                    if abs > biggest {
                        biggest = abs;
                        result = [0; N];
                        result[i] = if x > 0 { 1 } else { -1 };
                    }
                }
                result
            }
        }
    }
);

map_on_integer_unsigned!(
    ($type_name: tt) =>
    {
        impl ComponentLength for $type_name
        {
            fn component_length<const N: usize>(components: [Self; N]) -> Self {
                components.iter().sum()
            }
            fn component_normalized<const N: usize>(components: [Self; N]) -> [Self; N] {
                let mut result = [0; N];
                let mut biggest = 0;
                for (i, x) in components.into_iter().enumerate() {
                    if x > biggest {
                        biggest = x;
                        result = [0; N];
                        result[i] = 1;
                    }
                }
                result
            }
        }
    }
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn component_length() {
        assert_eq!(f32::component_length([3., -4.]), 5.);
        assert_eq!(i32::component_length([3, -4]), 7);
        assert_eq!(u32::component_length([3, 4]), 7);
        assert_eq!(f32::component_normalized([3., -4.]), [0.6, -0.8]);
        assert_eq!(f32::component_normalized([0., 0.]), [0., 0.]);
        assert_eq!(i32::component_normalized([3, -4, 1]), [0, -1, 0]);
        assert_eq!(i32::component_normalized([0, 0]), [0, 0]);
        assert_eq!(u8::component_length([3, 4, 1]), 8);
        assert_eq!(u8::component_length([0, 0]), 0);
    }
}
