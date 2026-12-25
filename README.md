# formal-power-series

Compute with univariate formal power series over commutative rings in Rust. Use
a dense prefix when precision is known in advance, or a memoized generator when
you want to extend the result later.

## Quick start

From this directory with Rust and Cargo installed (tested on Rust 1.85.1):

```sh
cargo run --locked --example fibonacci
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo fmt --check
cargo doc --no-deps --open
```

The example computes the coefficients of x/(1 − x − x²) and independently
checks them against the Fibonacci recurrence. Expected output:

```text
First 12 Fibonacci numbers: [0, 1, 1, 2, 3, 5, 8, 13, 21, 34, 55, 89]
```

To use from a sibling project add this under its Cargo.toml dependencies:

```toml
formal-power-series = { path = "../formal-power-series" }
```

## Finite precision

```rust
use formal_power_series::{FormalPowerSeries as Series, SeriesError};

fn main() -> Result<(), SeriesError> {
    let f = Series::new(vec![1, -1, 0, 0, 0]);
    let g = f.inverse()?;
    assert_eq!(g.coefficients(), &[1, 1, 1, 1, 1]);
    assert_eq!(&f * &g, Series::one(5));
    assert_eq!(f.coefficient(5), None);
    Ok(())
}
```

Entry i is the coefficient of x^i. A vector of length n is known modulo x^n.
To represent 1 − x through degree four, supply all five entries as above.
Trailing zeros are significant. Equality includes precision. Truncation consumes
the value and caps precision without inventing coefficients.

## Lazy evaluation

```rust
use formal_power_series::{BigRational as Q, LazyFormalPowerSeries as Lazy, SeriesError};

fn main() -> Result<(), SeriesError> {
    let ones = Lazy::new(|_| Q::from_integer(1.into()));
    let log = ones.integral(Q::from_integer(0.into())); // -log(1-x)
    assert_eq!(ones.cached_len(), 0);
    assert_eq!(log.coefficient(3)?, Q::new(1.into(), 3.into()));
    assert_eq!(ones.cached_len(), 3);
    assert_eq!(log.derivative().truncate(8)?, ones.truncate(8)?);
    Ok(())
}
```

Use Lazy::new for a formula or Lazy::recurrence for a function of (degree,
earlier coefficients). Lazy::try_recurrence permits errors. Each successful
coefficient is computed once per shared cache. Clones share results via Rc.
Reading degree n fills the prefix through n. A failed term is retried on the
next demand. Use the supplied prefix for self-dependencies. Re-entering the
same generator via coefficient or take returns RecursiveDependency.
Call cached_len outside the generator. Generators must own their captured data
or borrow only static values.

## Operations

Both operands use the same representation. Convert a lazy expression with
truncate(n) to combine it with a finite prefix.

| Rust expression | Meaning | Finite result precision |
| --- | --- | --- |
| `&a + &b`, `&a - &b`, `&a * &b` | Sum, difference, Cauchy product | Smaller precision |
| `-&a`, `a.scale(c)` | Negation, scalar product | Unchanged |
| `a.derivative()` | Formal derivative | n − 1, floored at 0 |
| `a.integral(c)` | Antiderivative with constant c | n + 1 |
| `a.inverse()` | Multiplicative inverse | Unchanged |
| `a.divide(&b)` | Multiply by the inverse of b | Smaller precision |
| `a.pow(k)`, `a.powi(k)` | Unsigned or signed integer power | Unchanged |

Inversion, division and signed powers return Result. Inversion needs a unit
constant. Division requires positive common precision and a unit denominator.
A negative exponent requires an inverse. The zeroth power is one even for zero.
Lazy inversion checks the constant immediately. Further errors surface on reads.
Finite integration returns Result immediately. Lazy integration reports errors
when the requested prefix first requires an unavailable exact quotient.
