use formal_power_series::{
    BigInt, BigRational as Q, FormalPowerSeries as F, LazyFormalPowerSeries as L, SeriesError,
};
use proptest::prelude::*;

#[test]
fn units_depend_on_the_coefficient_ring() {
    assert_eq!(F::new(vec![2, 1]).inverse(), Err(SeriesError::NonUnit));
    let a = F::new(vec![Q::from_integer(2.into()), Q::from_integer(1.into())]);
    assert_eq!(&a * &a.inverse().unwrap(), F::one(2));
    let b = F::new(vec![BigInt::from(-1), BigInt::from(2)]);
    assert_eq!(b.divide(&b), Ok(F::one(2)));
}

#[test]
fn reject_missing_constants_and_nonunits() {
    assert_eq!(F::<i64>::zero(0).inverse(), Err(SeriesError::ZeroPrecision));
    assert_eq!(
        F::one(3).divide(&F::new(vec![0, 1])),
        Err(SeriesError::NonUnit)
    );
    assert!(matches!(L::constant(2).powi(-1), Err(SeriesError::NonUnit)));
    assert!(matches!(
        L::<i32>::one().divide(&L::zero()),
        Err(SeriesError::NonUnit)
    ));
}

#[test]
fn signed_exponents_and_precision() {
    let f = F::new(vec![1, -1, 0, 0, 0]);
    assert_eq!(f.pow(3), F::new(vec![1, -3, 3, -1, 0]));
    assert_eq!(f.powi(-2), Ok(F::new(vec![1, 2, 3, 4, 5])));
    assert_eq!(f.pow(0), F::one(5));
    assert_eq!(F::<i32>::one(2).powi(i64::MIN), Ok(F::one(2)));
    assert_eq!(F::one(2).divide(&f), Ok(F::new(vec![1, 1])));
}

#[test]
fn lazy_inverse_uses_only_required_input() {
    let a = L::new(|n| match n {
        0 => 1,
        1 | 2 => -1,
        _ => 0,
    });
    let b = a.inverse().unwrap();
    assert_eq!(a.cached_len(), 1);
    assert_eq!(b.cached_len(), 0);
    assert_eq!(b.take(7).unwrap(), vec![1, 1, 2, 3, 5, 8, 13]);
    assert_eq!(a.cached_len(), 7);
    assert_eq!(a.divide(&a).unwrap().truncate(9), Ok(F::one(9)));
}

proptest! {
    #[test]
    fn inverse_identity(mut v in prop::collection::vec(-2i64..3,1..12), sign in any::<bool>()) {
        v[0]=if sign {1} else {-1};
        let n=v.len();
        let a=F::new(v.clone());
        let b=L::new(move |i|v.get(i).copied().unwrap_or_default());
        prop_assert_eq!(&a*&a.inverse().unwrap(),F::one(n));
        prop_assert_eq!(a.powi(-2),b.powi(-2).unwrap().truncate(n));
        prop_assert_eq!(a.pow(3),b.pow(3).truncate(n).unwrap());
    }
}
