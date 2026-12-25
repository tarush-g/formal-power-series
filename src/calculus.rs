use crate::{
    ExactDiv, FormalPowerSeries as Finite, LazyFormalPowerSeries as Lazy, Ring, SeriesError,
};

impl<T: Ring> Finite<T> {
    /// Differentiate, losing one known coefficient unless precision is already zero.
    pub fn derivative(&self) -> Self {
        Self::new(
            self.coefficients()
                .iter()
                .enumerate()
                .skip(1)
                .map(|(i, a)| a.mul_usize(i))
                .collect(),
        )
    }
}
impl<T: ExactDiv> Finite<T> {
    /// Integrate with the specified constant, failing at the first non-exact division.
    pub fn integral(&self, constant: T) -> Result<Self, SeriesError> {
        let mut out = vec![constant];
        for (i, a) in self.coefficients().iter().enumerate() {
            let degree = i + 1;
            out.push(
                a.div_usize(degree)
                    .ok_or(SeriesError::InexactDivision(degree))?,
            );
        }
        Ok(Self::new(out))
    }
}
impl<T: Ring + 'static> Lazy<T> {
    /// Differentiate on demand. Degree n requires input through degree n+1.
    pub fn derivative(&self) -> Self {
        let a = self.clone();
        Self::try_recurrence(move |n, _| {
            let i = n.checked_add(1).ok_or(SeriesError::DegreeOverflow)?;
            Ok(a.coefficient(i)?.mul_usize(i))
        })
    }
}
impl<T: ExactDiv + 'static> Lazy<T> {
    /// Integrate on demand. Any division failure is reported when the term is read.
    pub fn integral(&self, constant: T) -> Self {
        let a = self.clone();
        Self::try_recurrence(move |n, _| {
            if n == 0 {
                return Ok(constant.clone());
            }
            a.coefficient(n - 1)?
                .div_usize(n)
                .ok_or(SeriesError::InexactDivision(n))
        })
    }
}
