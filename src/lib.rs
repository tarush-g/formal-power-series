//! Formal power series with exact finite precision or memoized evaluation.
//!
//! ```
//! use formal_power_series::{FormalPowerSeries, LazyFormalPowerSeries};
//! let f = FormalPowerSeries::new(vec![1, -1, 0, 0, 0]);
//! let g = LazyFormalPowerSeries::new(|_| 1);
//! assert_eq!(f.inverse()?, g.truncate(5)?);
//! # Ok::<(), formal_power_series::SeriesError>(())

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod algebra;
mod arithmetic;
mod calculus;
mod series;
mod traits;
pub use num_bigint::BigInt;
pub use num_rational::BigRational;
pub use series::{FormalPowerSeries, LazyFormalPowerSeries};
pub use traits::{ExactDiv, Field, Ring, Units};

// Failures in operations
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SeriesError {
    ZeroPrecision,
    NonUnit,
    InexactDivision(usize),
    DegreeOverflow,
    RecursiveDependency,
}

impl std::fmt::Display for SeriesError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ZeroPrecision => write!(f, "unknown constant coefficient at precision zero"),
            Self::NonUnit => write!(f, "constant coefficient is not a unit"),
            Self::InexactDivision(n) => write!(f, "cannot divide exactly by {n} at degree {n}"),
            Self::DegreeOverflow => write!(f, "degree exceeds addressable precision"),
            Self::RecursiveDependency => write!(f, "cyclic coefficient dependency"),
        }
    }
}
impl std::error::Error for SeriesError {}
