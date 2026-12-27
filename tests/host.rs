//! The functions vectors can't check, since every call differs (PORT-PLAN.md
//! §4.4): their ranges and shapes, and the `xrs::host` hook.
//!
//! `set_rng` is process-wide, so everything is in one test, in order: the
//! default generator first, then a hook.

use xrs::{ErrorCode, calc, host};

#[test]
fn random_functions() {
    // The default generator: in [0, 1), and not stuck.
    let xs: Vec<f64> = (0..1000).map(|_| calc::rand().unwrap()).collect();
    assert!(xs.iter().all(|x| (0.0..1.0).contains(x)), "{xs:?}");
    assert!(xs.iter().zip(&xs[1..]).any(|(a, b)| a != b));
    let mean = xs.iter().fold(0.0, |s, x| s + x) / 1000.0;
    assert!((0.4..0.6).contains(&mean), "mean {mean}");

    for _ in 0..1000 {
        let x = calc::rand_between(-5.0, 5.0).unwrap();
        assert!((-5.0..5.0).contains(&x), "{x}");
    }

    let a = calc::rand_array(3.0, 4.0, 10.0, 20.0, true).unwrap();
    assert_eq!(a.len(), 3);
    for row in &a {
        assert_eq!(row.len(), 4);
        assert!(
            row.iter()
                .all(|&x| x.fract() == 0.0 && (10.0..20.0).contains(&x)),
            "{row:?}"
        );
    }
    // 0 rows or columns means 1; other sizes are truncated.
    assert_eq!(
        shape(calc::rand_array(0.0, 0.0, 0.0, 1.0, false).unwrap()),
        (1, 1)
    );
    assert_eq!(
        shape(calc::rand_array(2.9, 1.5, 0.0, 1.0, false).unwrap()),
        (2, 1)
    );
    // Go's make panics on a negative size; with no rows, columns isn't used.
    for (rows, columns) in [(-1.0, 1.0), (f64::NAN, 1.0), (1.0, f64::INFINITY)] {
        let e = calc::rand_array(rows, columns, 0.0, 1.0, false).unwrap_err();
        assert_eq!(e.code, ErrorCode::Panic);
        assert_eq!(e.message, "runtime error: makeslice: len out of range");
    }
    assert!(
        calc::rand_array(0.5, -1.0, 0.0, 1.0, false)
            .unwrap()
            .is_empty()
    );

    // A hook replaces the source.
    host::set_rng(|| 0.5);
    assert_eq!(calc::rand().unwrap().to_bits(), 0.5_f64.to_bits());
    assert_eq!(
        calc::rand_between(10.0, 20.0).unwrap().to_bits(),
        15.0_f64.to_bits()
    );
    assert_eq!(
        calc::rand_array(1.0, 2.0, 0.0, 9.0, true).unwrap(),
        vec![vec![4.0, 4.0]],
        "whole numbers are truncated, as Go's int(x)"
    );
}

fn shape(m: Vec<Vec<f64>>) -> (usize, usize) {
    (m.len(), m.first().map_or(0, Vec::len))
}
