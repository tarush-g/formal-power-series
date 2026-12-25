use crate::{FormalPowerSeries as Finite, LazyFormalPowerSeries as Lazy, Ring};
use std::ops::{Add, Mul, Neg, Sub};

impl<T: Ring> Finite<T> {
    fn zip_with(&self, other: &Self, f: impl Fn(T, T) -> T) -> Self {
        Self::new(
            self.coefficients()
                .iter()
                .cloned()
                .zip(other.coefficients().iter().cloned())
                .map(|(x, y)| f(x, y))
                .collect(),
        )
    }
    /// Multiply each coefficient by a scalar.
    pub fn scale(&self, scalar: T) -> Self {
        Self::new(
            self.coefficients()
                .iter()
                .map(|x| x.clone() * scalar.clone())
                .collect(),
        )
    }
}
impl<T: Ring> Add for &Finite<T> {
    type Output = Finite<T>;
    fn add(self, other: Self) -> Self::Output {
        self.zip_with(other, T::add)
    }
}
impl<T: Ring> Sub for &Finite<T> {
    type Output = Finite<T>;
    fn sub(self, other: Self) -> Self::Output {
        self.zip_with(other, T::sub)
    }
}
impl<T: Ring> Neg for &Finite<T> {
    type Output = Finite<T>;
    fn neg(self) -> Self::Output {
        Finite::new(self.coefficients().iter().cloned().map(T::neg).collect())
    }
}
impl<T: Ring> Mul for &Finite<T> {
    type Output = Finite<T>;
    fn mul(self, other: Self) -> Self::Output {
        let n = self.precision().min(other.precision());
        let a = self.coefficients();
        let b = other.coefficients();
        Finite::new(
            (0..n)
                .map(|k| (0..=k).fold(T::zero(), |s, i| s + a[i].clone() * b[k - i].clone()))
                .collect(),
        )
    }
}

impl<T: Ring + 'static> Lazy<T> {
    fn zip_with(&self, other: &Self, f: impl Fn(T, T) -> T + 'static) -> Self {
        let (a, b) = (self.clone(), other.clone());
        Self::try_recurrence(move |n, _| Ok(f(a.coefficient(n)?, b.coefficient(n)?)))
    }
    /// Lazily multiply each coefficient by a scalar.
    pub fn scale(&self, scalar: T) -> Self {
        let a = self.clone();
        Self::try_recurrence(move |n, _| Ok(a.coefficient(n)? * scalar.clone()))
    }
}
impl<T: Ring + 'static> Add for &Lazy<T> {
    type Output = Lazy<T>;
    fn add(self, other: Self) -> Self::Output {
        self.zip_with(other, T::add)
    }
}
impl<T: Ring + 'static> Sub for &Lazy<T> {
    type Output = Lazy<T>;
    fn sub(self, other: Self) -> Self::Output {
        self.zip_with(other, T::sub)
    }
}
impl<T: Ring + 'static> Neg for &Lazy<T> {
    type Output = Lazy<T>;
    fn neg(self) -> Self::Output {
        let a = self.clone();
        Lazy::try_recurrence(move |n, _| Ok(-a.coefficient(n)?))
    }
}
impl<T: Ring + 'static> Mul for &Lazy<T> {
    type Output = Lazy<T>;
    fn mul(self, other: Self) -> Self::Output {
        let (a, b) = (self.clone(), other.clone());
        Lazy::try_recurrence(move |n, _| {
            let mut sum = T::zero();
            for i in 0..=n {
                sum = sum + a.coefficient(i)? * b.coefficient(n - i)?;
            }
            Ok(sum)
        })
    }
}
