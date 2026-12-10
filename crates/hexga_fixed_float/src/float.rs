macro_rules! float_constants {
    ($($name:ident),+ $(,)?) => {
        $(const $name: Self = Self::from_float(<f64 as FloatConst>::$name);)+
    };
}
impl<const O: usize, const S: bool> FloatConst for Fixed<O, S> {
    float_constants!(
        THREE,
        SIX,
        SIXTY,
        TWENTY_FOUR,
        FOUR,
        EIGHT,
        TEN,
        SIXTEEN,
        TWENTY,
        ANGLE_ZERO_RADIAN,
        ANGLE_FULL_RADIAN,
        ANGLE_HALF_RADIAN,
        ANGLE_FLAT_RADIAN,
        ANGLE_RIGHT_RADIAN,
        ANGLE_ZERO_DEGREE,
        ANGLE_FULL_DEGREE,
        ANGLE_HALF_DEGREE,
        ANGLE_RIGHT_DEGREE,
        ANGLE_ZERO_TURN,
        ANGLE_FULL_TURN,
        ANGLE_HALF_TURN,
        ANGLE_RIGHT_TURN,
        COLOR_30_DIV_360,
        COLOR_60_DIV_360,
        COLOR_90_DIV_360,
        COLOR_120_DIV_360,
        COLOR_150_DIV_360,
        COLOR_180_DIV_360,
        COLOR_210_DIV_360,
        COLOR_240_DIV_360,
        COLOR_270_DIV_360,
        COLOR_300_DIV_360,
        COLOR_330_DIV_360,
        EASING_BACK_C1,
        EASING_BACK_C2,
        EASING_BACK_C3,
        EASING_BOUNCE_N1,
        EASING_BOUNCE_D1,
        EASING_BOUNCE_LIMIT_3,
        EASING_BOUNCE_OFFSET_1,
        EASING_BOUNCE_OFFSET_2,
        EASING_BOUNCE_OFFSET_3,
        EASING_BOUNCE_ADD_1,
        EASING_BOUNCE_ADD_2,
        EASING_BOUNCE_ADD_3,
        EASING_ELASTIC_C4,
        EASING_ELASTIC_C5,
        EASING_ELASTIC_IN_OFFSET,
        EASING_ELASTIC_OUT_OFFSET,
        EASING_ELASTIC_IN_OUT_OFFSET,
    );
}

macro_rules! unary_math {
    ($method:ident, $func:ident) => { unary_math!(, $method, $func); };
    ($vis:vis, $method:ident, $func:ident) => {
        $vis fn $method(self) -> Self {
            Self::from_real(self.real().$func())
        }
    };
}
impl<const O: usize, const S: bool> Trigo<Self> for Fixed<O, S> {
    fn sin(self) -> Self {
        Self::from_real(self.real().sin_cos().0)
    }
    fn cos(self) -> Self {
        Self::from_real(self.real().sin_cos().1)
    }
    fn tan(self) -> Self {
        let (sin, cos) = self.real().sin_cos();
        Self::from_real(sin / cos)
    }
    unary_math!(sinh, sinh);
    unary_math!(cosh, cosh);
    unary_math!(tanh, tanh);
    unary_math!(asin, asin);
    unary_math!(acos, acos);
    unary_math!(atan, atan);
    fn cot(self) -> Self {
        let (sin, cos) = self.real().sin_cos();
        Self::from_real(cos / sin)
    }
    fn sin_cos(self) -> (Self, Self) {
        let (sin, cos) = self.real().sin_cos();
        (Self::from_real(sin), Self::from_real(cos))
    }
    fn atan2(self, x: Self) -> Self {
        Self::from_real(self.real().atan2(x.real()))
    }
}

impl<const O: usize, const S: bool> Pow for Fixed<O, S> {
    type Output = Self;
    fn pow(self, exp: Self) -> Self {
        if self == Self::MINUS_ONE && exp.is_finite() && exp.numerator() % Self::SCALE == 0 {
            return if (exp.numerator() / Self::SCALE) & 1 == 0 { Self::ONE } else { Self::MINUS_ONE };
        }
        let value = self.real().pow(exp.real());
        let result = Self::from_real(value);
        if result == Self::ONE && self > Self::ZERO && self != Self::ONE && exp != Self::ZERO {
            let below_one = (self < Self::ONE) == (exp > Self::ZERO);
            if below_one && value == 1.0 {
                return Self::from_bits((Self::SCALE - 1) as Raw);
            }
        }
        result
    }
}
macro_rules! float_methods {
    ($vis:vis fn) => {
        $vis const PI: Self = Self::from_float(std::f64::consts::PI);
        $vis const TWO_PI: Self = Self::from_float(std::f64::consts::TAU);
        $vis const HALF_PI: Self = Self::from_float(std::f64::consts::FRAC_PI_2);

        unary_math!($vis, exp, exp);
        unary_math!($vis, exp2, exp2);
        unary_math!($vis, ln, ln);
        unary_math!($vis, log2, log2);
        unary_math!($vis, log10, log10);
        $vis fn log(self, base: Self) -> Self {
            Self::from_real(self.real().ln() / base.real().ln())
        }
        $vis fn sqrt(self) -> Self {
            if !self.is_finite() && self.numerator() > 0 {
                return self;
            }
            if self.numerator() < 0 {
                return Self::nan_result();
            }
            Self::encode_magnitude(Wide::mul(self.numerator() as u64, Self::SCALE as u64).rounded_sqrt(), false)
        }
        $vis fn fract(self) -> Self {
            if !self.is_finite() {
                return Self::nan_result();
            }
            Self::encode(self.numerator() % Self::SCALE)
        }
        $vis fn trunc(self) -> Self {
            if !self.is_finite() {
                return self;
            }
            Self::encode(self.numerator() / Self::SCALE * Self::SCALE)
        }
        $vis fn floor(self) -> Self {
            if !self.is_finite() {
                return self;
            }
            Self::encode(self.numerator().div_euclid(Self::SCALE) * Self::SCALE)
        }
        $vis fn ceil(self) -> Self {
            if !self.is_finite() { return self; }
            let n = self.numerator();
            if n <= 0 {
                Self::encode(n / Self::SCALE * Self::SCALE)
            } else {
                let scale = Self::SCALE as u64;
                let magnitude = n as u64;
                let whole = magnitude / scale + u64::from(magnitude % scale != 0);
                Self::encode_wide(Wide::mul(whole, scale), false)
            }
        }
        $vis fn round(self) -> Self {
            if !self.is_finite() {
                return self;
            }
            let n = self.numerator();
            let scale = Self::SCALE as u64;
            let magnitude = n.unsigned_abs();
            let whole = magnitude / scale + u64::from(scale > 1 && magnitude % scale >= scale / 2);
            Self::encode_wide(Wide::mul(whole, scale), n < 0)
        }
        $vis fn signum(self) -> Self {
            if self.has_nan_encoding() {
                Self::nan_result()
            } else if self < Self::ZERO {
                Self::MINUS_ONE
            } else {
                Self::ONE
            }
        }
        $vis fn copysign(self, sign: Self) -> Self {
            if self.has_nan_encoding() { return self; }
            Self::encode_magnitude(self.numerator().unsigned_abs(), sign.numerator() < 0)
        }
        $vis fn total_cmp(&self, rhs: &Self) -> Ordering {
            self.numerator().cmp(&rhs.numerator())
        }
    };
}
impl<const O: usize, const S: bool> Floating for Fixed<O, S> {
    float_methods!(fn);
}

impl<const O: usize, const S: bool> ComponentLength for Fixed<O, S> {
    fn component_length<const N: usize>(components: [Self; N]) -> Self {
        let mut squared = Wide::from_u64(0);
        let mut infinite = false;
        for x in components {
            if x.has_nan_encoding() {
                return Self::nan_result();
            }
            infinite |= !x.is_finite();
            squared = squared.saturating_add(Wide::mul(x.numerator().unsigned_abs(), x.numerator().unsigned_abs()));
        }
        if infinite {
            Self::encode_magnitude(u64::MAX, false)
        } else {
            Self::encode_magnitude(squared.rounded_sqrt(), false)
        }
    }
    fn component_normalized<const N: usize>(components: [Self; N]) -> [Self; N] {
        let squared = components.iter().fold(0.0, |sum, x| {
            let value = x.real();
            sum + value * value
        });
        let length = squared.sqrt();
        if length == 0.0 {
            [Self::ZERO; N]
        } else {
            components.map(|x| Self::from_real(x.real() / length))
        }
    }
}
