use formal_power_series::{LazyFormalPowerSeries as Lazy, SeriesError};

#[test]
fn fibonacci_shares_prefix() {
    let f = Lazy::recurrence(|n, a: &[i32]| match n {
        0 => 0,
        1 => 1,
        _ => a[n - 1] + a[n - 2],
    });
    let g = f.clone();
    assert_eq!(g.cached_len(), 0);
    assert_eq!(f.coefficient(6), Ok(8));
    assert_eq!(g.take(4), Ok(vec![0, 1, 1, 2]));
    assert_eq!(g.cached_len(), 7);
    assert_eq!(g.coefficient(usize::MAX), Err(SeriesError::DegreeOverflow));
}

#[test]
fn failed_generation_keeps_previous_terms() {
    let f = Lazy::try_recurrence(|n, _| {
        if n == 3 {
            Err(SeriesError::NonUnit)
        } else {
            Ok(n)
        }
    });
    assert_eq!(f.take(5), Err(SeriesError::NonUnit));
    assert_eq!(f.take(3), Ok(vec![0, 1, 2]));
}

#[test]
fn repeated_reads_do_not_call_the_generator_again() {
    use std::{cell::Cell, rc::Rc};
    let calls = Rc::new(Cell::new(0));
    let counter = calls.clone();
    let g = Lazy::new(move |n| {
        counter.set(counter.get() + 1);
        n
    });
    assert_eq!(g.coefficient(5), Ok(5));
    assert_eq!(g.clone().coefficient(5), Ok(5));
    assert_eq!(g.take(0), Ok(vec![]));
    assert_eq!(calls.get(), 6);
}

#[test]
fn reject_recursive_demand_without_panicking() {
    use std::{cell::OnceCell, rc::Rc};
    let slot = Rc::new(OnceCell::<Lazy<i32>>::new());
    let weak = Rc::downgrade(&slot);
    let f = Lazy::try_recurrence(move |n, _| weak.upgrade().unwrap().get().unwrap().coefficient(n));
    assert!(slot.set(f.clone()).is_ok());
    assert_eq!(f.take(1), Err(SeriesError::RecursiveDependency));
}
