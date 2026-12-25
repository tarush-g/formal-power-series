use crate::{FormalPowerSeries, Ring, SeriesError};
use std::{cell::RefCell, rc::Rc};

type Generator<T> = dyn Fn(usize, &[T]) -> Result<T, SeriesError>;
struct Inner<T> {
    generate: Box<Generator<T>>,
    cache: RefCell<Vec<T>>,
}

/// A single-threaded, memoized series. Clones share the same computed prefix.
/// Use the recurrence constructor for generators that need previous terms.
#[derive(Clone)]
pub struct LazyFormalPowerSeries<T>(Rc<Inner<T>>);

impl<T: Clone> LazyFormalPowerSeries<T> {
    /// Define a series by its nth coefficient. Generators should be deterministic.
    pub fn new(f: impl Fn(usize) -> T + 'static) -> Self {
        Self::recurrence(move |n, _| f(n))
    }
    /// Define a series from the degree and all earlier coefficients.
    pub fn recurrence(f: impl Fn(usize, &[T]) -> T + 'static) -> Self {
        Self::try_recurrence(move |n, prev| Ok(f(n, prev)))
    }
    /// Fallible recurrence. An error preserves the successfully computed prefix.
    pub fn try_recurrence(f: impl Fn(usize, &[T]) -> Result<T, SeriesError> + 'static) -> Self {
        Self(Rc::new(Inner {
            generate: Box::new(f),
            cache: RefCell::new(Vec::new()),
        }))
    }
    fn ensure(&self, count: usize) -> Result<(), SeriesError> {
        let mut cache = self
            .0
            .cache
            .try_borrow_mut()
            .map_err(|_| SeriesError::RecursiveDependency)?;
        while cache.len() < count {
            let next = (self.0.generate)(cache.len(), &cache)?;
            cache.push(next);
        }
        Ok(())
    }
    /// Generate through degree n, inclusive, or reuse a cached value.
    pub fn coefficient(&self, n: usize) -> Result<T, SeriesError> {
        self.ensure(n.checked_add(1).ok_or(SeriesError::DegreeOverflow)?)?;
        Ok(self.0.cache.borrow()[n].clone())
    }
    /// Read the first n coefficients without consuming this series.
    pub fn take(&self, n: usize) -> Result<Vec<T>, SeriesError> {
        self.ensure(n)?;
        Ok(self.0.cache.borrow()[..n].to_vec())
    }
    /// Materialize exactly n coefficients, preserving the lazy series.
    pub fn truncate(&self, n: usize) -> Result<FormalPowerSeries<T>, SeriesError> {
        self.take(n).map(FormalPowerSeries::new)
    }
    /// Number of coefficients computed so far. Call outside the generator.
    pub fn cached_len(&self) -> usize {
        self.0.cache.borrow().len()
    }
}

impl<T: Ring + 'static> LazyFormalPowerSeries<T> {
    /// Infinite zero series.
    pub fn zero() -> Self {
        Self::new(|_| T::zero())
    }
    /// Multiplicative identity.
    pub fn one() -> Self {
        Self::constant(T::one())
    }
    /// A constant followed by zeros.
    pub fn constant(c: T) -> Self {
        Self::new(move |n| if n == 0 { c.clone() } else { T::zero() })
    }
}
