use crate::{FormalPowerSeries as Finite, LazyFormalPowerSeries as Lazy, Ring, SeriesError, Units};
use std::ops::Mul;

fn power<S: Clone>(base: &S, mut n: u64, one: S) -> S
where
    for<'a> &'a S: Mul<&'a S, Output = S>,
{
    let mut result = one;
    let mut factor = base.clone();
    while n > 0 {
        if n & 1 == 1 {
            result = &result * &factor;
        }
        n >>= 1;
        if n > 0 {
            factor = &factor * &factor;
        }
    }
    result
}

impl<T: Ring> Finite<T> {
    /// Exponentiation by squaring at the current precision. The zeroth power is one.
    pub fn pow(&self, n: u64) -> Self {
        power(self, n, Self::one(self.precision()))
    }
}
impl<T: Units> Finite<T> {
    /// Invert a series with a known unit constant coefficient.
    pub fn inverse(&self) -> Result<Self, SeriesError> {
        let inv = self
            .constant_term()
            .ok_or(SeriesError::ZeroPrecision)?
            .try_inv()
            .ok_or(SeriesError::NonUnit)?;
        let a = self.coefficients();
        let mut b = Vec::with_capacity(a.len());
        b.push(inv.clone());
        // Solve [x^n](a*b) = 0 for b[n], with a[0] inverted once.
        for n in 1..a.len() {
            let sum = (1..=n).fold(T::zero(), |s, i| s + a[i].clone() * b[n - i].clone());
            b.push(-sum * inv.clone());
        }
        Ok(Self::new(b))
    }
    /// Divide by a unit at the smaller input precision.
    pub fn divide(&self, denominator: &Self) -> Result<Self, SeriesError> {
        let n = self.precision().min(denominator.precision());
        if n == 0 {
            return Err(SeriesError::ZeroPrecision);
        }
        let prefix = Self::new(denominator.coefficients()[..n].to_vec());
        Ok(self * &prefix.inverse()?)
    }
    
    /// Negative exponents require a unit.
    pub fn powi(&self, n: i64) -> Result<Self, SeriesError> {
        if n < 0 {
            Ok(self.inverse()?.pow(n.unsigned_abs()))
        } else {
            Ok(self.pow(n as u64))
        }
    }
}

impl<T: Ring + 'static> Lazy<T> {
    /// Lazy exponentiation by squaring. The zeroth power is one.
    pub fn pow(&self, n: u64) -> Self {
        power(self, n, Self::one())
    }
}
impl<T: Units + 'static> Lazy<T> {
    /// Check the constant immediately, then generate inverse coefficients as needed.
    pub fn inverse(&self) -> Result<Self, SeriesError> {
        let inv = self.coefficient(0)?.try_inv().ok_or(SeriesError::NonUnit)?;
        let a = self.clone();
        Ok(Self::try_recurrence(move |n, b| {
            if n == 0 {
                return Ok(inv.clone());
            }
            let mut sum = T::zero();
            for i in 1..=n {
                sum = sum + a.coefficient(i)? * b[n - i].clone();
            }
            Ok(-sum * inv.clone())
        }))
    }
    /// Check the denominator's constant now and defer the product.
    pub fn divide(&self, denominator: &Self) -> Result<Self, SeriesError> {
        Ok(self * &denominator.inverse()?)
    }
    /// Negative exponents require a unit.
    pub fn powi(&self, n: i64) -> Result<Self, SeriesError> {
        if n < 0 {
            Ok(self.inverse()?.pow(n.unsigned_abs()))
        } else {
            Ok(self.pow(n as u64))
        }
    }
}
