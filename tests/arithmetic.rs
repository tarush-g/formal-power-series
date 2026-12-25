use formal_power_series::{FormalPowerSeries as F, LazyFormalPowerSeries as L};
use proptest::prelude::*;

#[test]
fn precision_never_grows() {
    let a = F::new(vec![1, 2, 3, 4]);
    let b = F::new(vec![1, -1, 0]);
    assert_eq!((&a * &b).coefficients(), &[1, 1, 1]);
    assert_eq!((&a + &b).coefficients(), &[2, 1, 3]);
    assert_eq!((&a - &b).coefficients(), &[0, 3, 3]);
    assert_eq!(b.coefficient(3), None);
    assert_eq!(b.truncate(10).precision(), 3);
    assert_eq!(&a * &F::zero(0), F::zero(0));
    assert_eq!(a.truncate(0).constant_term(), None);
}

#[test]
fn lazy_expressions_do_no_work_until_read() {
    let a = L::new(|_| 1);
    let b = &a * &a;
    let c = &b - &a;
    assert_eq!(a.cached_len(), 0);
    assert_eq!(c.take(4).unwrap(), vec![0, 1, 2, 3]);
    assert_eq!(a.cached_len(), 4);
    assert_eq!((&c + &(-&c)).take(4).unwrap(), vec![0; 4]);
    assert_eq!(b.scale(2).take(3).unwrap(), vec![2, 4, 6]);
}

proptest! {
    #[test]
    fn ring_laws(a in prop::collection::vec(-5i64..6,0..15),
                 b in prop::collection::vec(-5i64..6,0..15),
                 c in prop::collection::vec(-5i64..6,0..15)) {
        let (a,b,c)=(F::new(a),F::new(b),F::new(c));
        prop_assert_eq!(&a*&(&b+&c), &(&a*&b)+&(&a*&c));
        prop_assert_eq!(&(&a*&b)*&c, &a*&(&b*&c));
        prop_assert_eq!(&a*&b, &b*&a);
        prop_assert_eq!(&a+&(-&a), F::zero(a.precision()));
        prop_assert_eq!(&a+&a, a.scale(2));
    }
}
