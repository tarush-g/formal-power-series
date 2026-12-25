use crate::{BigInt, BigRational};
use num_traits::{One, Zero};
use std::ops::{Add, Mul, Neg, Sub};

// A commutative ring with identity. Implementors are responsible for the laws.
// Primitive integer arithmetic requires all intermediate values to fit.
pub trait Ring:
    Clone
    + PartialEq
    + Zero
    + One
    + Add<Output = Self>
    + Sub<Output = Self>
    + Neg<Output = Self>
    + Mul<Output = Self>
{
    /// Multiply by a natural number via repeated doubling.
    fn mul_usize(&self, mut n: usize) -> Self {
        let mut term = self.clone();
        let mut out = Self::zero();
        while n != 0 {
            if n & 1 == 1 {
                out = out + term.clone();
            }
            n >>= 1;
            if n != 0 {
                term = term.clone() + term;
            }
        }
        out
    }
}

/// Coefficients for which units can be detected and inverted.
pub trait Units: Ring {
    /// Returns the multiplicative inverse exactly when this element is a unit.
    fn try_inv(&self) -> Option<Self>;
}

/// Every nonzero element is a unit and zero differs from one.
pub trait Field: Units {}

/// Independent capability used by integration, including in positive characteristic.
pub trait ExactDiv: Ring {
    /// Divide by n. Return None if the quotient is undefined or not unique.
    fn div_usize(&self, n: usize) -> Option<Self>;
}

macro_rules! integers {
    ($($t:ty),*) => {$(
        impl Ring for $t {}
        impl Units for $t {
            fn try_inv(&self) -> Option<Self> {
                (*self == Self::one() || *self == -Self::one()).then(|| self.clone())
            }
        }
        impl ExactDiv for $t {
            fn div_usize(&self, n: usize) -> Option<Self> {
                let a = BigInt::from(self.clone());
                if n == 0 || !(&a % n).is_zero() { return None; }
                (a / n).try_into().ok()
            }
        }
    )*};
}
integers!(i8, i16, i32, i64, i128, isize, BigInt);
impl Ring for BigRational {}
impl Units for BigRational {
    fn try_inv(&self) -> Option<Self> {
        (!self.is_zero()).then(|| self.recip())
    }
}
impl Field for BigRational {}
impl ExactDiv for BigRational {
    fn div_usize(&self, n: usize) -> Option<Self> {
        (n != 0).then(|| self / BigInt::from(n))
    }
}
