use std::ops::{Add, Div, Mul, Neg, Sub};

/// Forward-mode dual number `val + deriv * eps` (`eps^2 = 0`) for exact machine-precision
/// partial derivatives and Jacobians with zero external autodiff runtime overhead.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Dual64 {
    pub val: f64,
    pub deriv: f64,
}

impl Dual64 {
    #[inline]
    pub const fn constant(val: f64) -> Self {
        Self { val, deriv: 0.0 }
    }

    #[inline]
    pub const fn variable(val: f64) -> Self {
        Self { val, deriv: 1.0 }
    }
}

impl Add for Dual64 {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self {
            val: self.val + rhs.val,
            deriv: self.deriv + rhs.deriv,
        }
    }
}

impl Sub for Dual64 {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Self {
            val: self.val - rhs.val,
            deriv: self.deriv - rhs.deriv,
        }
    }
}

impl Mul for Dual64 {
    type Output = Self;
    #[inline]
    fn mul(self, rhs: Self) -> Self {
        Self {
            val: self.val * rhs.val,
            deriv: self.deriv * rhs.val + self.val * rhs.deriv,
        }
    }
}

impl Div for Dual64 {
    type Output = Self;
    #[inline]
    fn div(self, rhs: Self) -> Self {
        let inv = 1.0 / rhs.val;
        Self {
            val: self.val * inv,
            deriv: (self.deriv * rhs.val - self.val * rhs.deriv) * (inv * inv),
        }
    }
}

impl Neg for Dual64 {
    type Output = Self;
    #[inline]
    fn neg(self) -> Self {
        Self {
            val: -self.val,
            deriv: -self.deriv,
        }
    }
}

/// Generic scalar abstraction so the exact same MnT-EU5 equations run in:
/// - `f64` (exact piecewise simulation & fast Monte Carlo), and
/// - `Dual64` (exact forward-mode automatic differentiation for Jacobians & sensitivities).
pub trait Scalar:
    Copy
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
{
    fn from_f64(x: f64) -> Self;
    fn val(self) -> f64;
    fn exp(self) -> Self;
    fn ln(self) -> Self;
    #[allow(dead_code)]
    fn sqrt(self) -> Self;
    #[allow(dead_code)]
    fn abs(self) -> Self;

    /// Smooth or exact maximum depending on `smooth_tau`:
    /// - `tau <= 0.0`: exact piecewise `max(a, b)` (subgradient at active branch).
    /// - `tau > 0.0`: C-infinity LogSumExp `max(a, b) + tau * ln(1 + exp(-|a - b| / tau))`.
    fn smax(self, other: Self, tau: f64) -> Self {
        if tau <= 0.0 {
            if self.val() >= other.val() { self } else { other }
        } else {
            let t = Self::from_f64(tau);
            let diff = self - other;
            if diff.val() >= 0.0 {
                let z = (-diff / t).exp();
                self + t * (Self::from_f64(1.0) + z).ln()
            } else {
                let z = (diff / t).exp();
                other + t * (Self::from_f64(1.0) + z).ln()
            }
        }
    }

    #[inline]
    fn smin(self, other: Self, tau: f64) -> Self {
        -((-self).smax(-other, tau))
    }

    #[inline]
    fn sclamp(self, lo: Self, hi: Self, tau: f64) -> Self {
        self.smax(lo, tau).smin(hi, tau)
    }

    #[inline]
    fn sigmoid(self) -> Self {
        let one = Self::from_f64(1.0);
        if self.val() >= 0.0 {
            one / (one + (-self).exp())
        } else {
            let e = self.exp();
            e / (one + e)
        }
    }
}

impl Scalar for f64 {
    #[inline]
    fn from_f64(x: f64) -> Self {
        x
    }
    #[inline]
    fn val(self) -> f64 {
        self
    }
    #[inline]
    fn exp(self) -> Self {
        f64::exp(self)
    }
    #[inline]
    fn ln(self) -> Self {
        f64::ln(self)
    }
    #[inline]
    fn sqrt(self) -> Self {
        f64::sqrt(self)
    }
    #[inline]
    fn abs(self) -> Self {
        f64::abs(self)
    }
}

impl Scalar for Dual64 {
    #[inline]
    fn from_f64(x: f64) -> Self {
        Dual64::constant(x)
    }
    #[inline]
    fn val(self) -> f64 {
        self.val
    }
    #[inline]
    fn exp(self) -> Self {
        let e = self.val.exp();
        Self {
            val: e,
            deriv: e * self.deriv,
        }
    }
    #[inline]
    fn ln(self) -> Self {
        Self {
            val: self.val.ln(),
            deriv: self.deriv / self.val,
        }
    }
    #[inline]
    fn sqrt(self) -> Self {
        let s = self.val.sqrt();
        Self {
            val: s,
            deriv: if s > 0.0 { 0.5 * self.deriv / s } else { 0.0 },
        }
    }
    #[inline]
    fn abs(self) -> Self {
        if self.val >= 0.0 { self } else { -self }
    }
}
