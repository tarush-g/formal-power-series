use crate::Ring;

/// A dense prefix modulo x^n. Every entry, including trailing zeros, is significant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormalPowerSeries<T> {
    coefficients: Vec<T>,
}

impl<T> FormalPowerSeries<T> {
    /// Construct from coefficients in ascending degree order.
    pub fn new(coefficients: Vec<T>) -> Self {
        Self { coefficients }
    }
    /// Number of known coefficients.
    pub fn precision(&self) -> usize {
        self.coefficients.len()
    }
    /// Borrow the full known prefix.
    pub fn coefficients(&self) -> &[T] {
        &self.coefficients
    }
    /// Extract the underlying storage.
    pub fn into_coefficients(self) -> Vec<T> {
        self.coefficients
    }
    /// Unknown coefficients return None.
    pub fn coefficient(&self, n: usize) -> Option<&T> {
        self.coefficients.get(n)
    }
    /// None at precision zero.
    pub fn constant_term(&self) -> Option<&T> {
        self.coefficient(0)
    }
    /// Reduce precision to at most n. Never extends the prefix.
    pub fn truncate(mut self, n: usize) -> Self {
        self.coefficients.truncate(n);
        self
    }
}

impl<T: Ring> FormalPowerSeries<T> {
    /// Zero modulo x^n.
    pub fn zero(n: usize) -> Self {
        Self::new(vec![T::zero(); n])
    }
    /// One modulo x^n.
    pub fn one(n: usize) -> Self {
        Self::constant(T::one(), n)
    }
    /// A constant modulo x^n.
    pub fn constant(value: T, n: usize) -> Self {
        let mut out = Self::zero(n);
        if n > 0 {
            out.coefficients[0] = value;
        }
        out
    }
}
