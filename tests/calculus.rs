use formal_power_series::{
    BigRational as Q, FormalPowerSeries as F, LazyFormalPowerSeries as L, SeriesError,
};
use proptest::prelude::*;

#[test]
fn rational_integration() {
    let one = Q::from_integer(1.into());
    let a = L::new(move |_| one.clone());
    let b = a.integral(Q::from_integer(0.into()));
    assert_eq!(b.coefficient(3).unwrap(), Q::new(1.into(), 3.into()));
    assert_eq!(a.cached_len(), 3);
    assert_eq!(b.derivative().truncate(10), a.truncate(10));
    assert_eq!(
        b.truncate(11),
        a.truncate(10).unwrap().integral(Q::from_integer(0.into()))
    );
}

#[test]
fn integer_division_is_checked() {
    let a = L::new(|_| 1);
    let b = a.integral(7);
    assert_eq!(b.take(2), Ok(vec![7, 1]));
    assert_eq!(b.take(3), Err(SeriesError::InexactDivision(2)));
    assert_eq!(
        a.truncate(3).unwrap().integral(0),
        Err(SeriesError::InexactDivision(2))
    );
    assert_eq!(F::<i32>::zero(0).derivative().precision(), 0);
    assert_eq!(F::zero(0).integral(9), Ok(F::new(vec![9])));
}

proptest! {
    #[test]
    fn recover_from_derivative(v in prop::collection::vec(-100i64..101,1..40)) {
        let c=v[0];
        let a=F::new(v);
        prop_assert_eq!(a.derivative().integral(c),Ok(a));
    }
}
