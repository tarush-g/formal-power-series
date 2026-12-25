//! Compute the same generating function by division and by recurrence.
use formal_power_series::{BigInt, LazyFormalPowerSeries as Lazy, SeriesError};

fn main() -> Result<(), SeriesError> {
    let x = Lazy::new(|n| BigInt::from(u8::from(n == 1)));
    let denominator = &(&Lazy::one() - &x) - &x.pow(2);
    let quotient = x.divide(&denominator)?;

    let fibonacci = Lazy::recurrence(|n, terms: &[BigInt]| match n {
        0 | 1 => BigInt::from(n),
        _ => &terms[n - 1] + &terms[n - 2],
    });
    let first = quotient.truncate(12)?;
    assert_eq!(first, fibonacci.truncate(12)?);
    println!("First 12 Fibonacci numbers: {:?}", first.coefficients());
    Ok(())
}
