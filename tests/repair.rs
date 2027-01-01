use lau_penrose_growth::*;

fn inside(r: &Rhomb, p: (f64, f64)) -> bool {
    let v = r.vertices();
    let side = |i: usize| {
        let (a, b) = (v[i], v[(i + 1) % 4]);
        (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0)
    };
    (0..4).all(|i| side(i) > 0.0) || (0..4).all(|i| side(i) < 0.0)
}

fn random(seed: &mut u64) -> f64 {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    (*seed >> 11) as f64 / (1u64 << 53) as f64
}

/// Every point near the middle lies in exactly one rhomb.
#[test]
fn deflated_patches_cover_without_overlap() {
    for seed_patch in [PenroseTiling::sun(1.0), PenroseTiling::star(1.0)] {
        let mut t = seed_patch;
        for _ in 0..4 {
            let mut seed = 7;
            for _ in 0..400 {
                let (a, r) = (
                    random(&mut seed) * std::f64::consts::TAU,
                    random(&mut seed).sqrt() * 0.7,
                );
                let p = (r * a.cos(), r * a.sin());
                let n = t.rhombs.iter().filter(|x| inside(x, p)).count();
                assert_eq!(n, 1, "generation {} point {p:?}", t.generation);
            }
            assert!(t.verify_matching_rules(), "generation {}", t.generation);
            assert!(t.has_fivefold_symmetry());
            t = t.inflate().unwrap();
        }
    }
}

#[test]
fn fat_to_thin_approaches_phi() {
    let t = PenroseTiling::sun(1.0).inflate_n(8).unwrap();
    assert!(
        (t.fat_thin_ratio() - 1.618).abs() < 0.05,
        "{}",
        t.fat_thin_ratio()
    );
}

#[test]
fn huge_requests_are_refused() {
    assert!(PenroseTiling::sun(1.0).inflate_n(u32::MAX).is_none());
    assert!(GoldenRatio::fibonacci(200).is_none());
    assert!(PenroseSequence::new(1000).is_none());
    assert!(FibonacciSequence::new().substitute_n(1000).is_none());
}

#[test]
fn a_repeating_word_is_not_aperiodic() {
    let s = FibonacciSequence {
        word: vec![0, 1, 0, 1, 0],
        generation: 0,
    };
    assert!(!s.is_aperiodic());
    assert!(s.contains(&[]));
}

#[test]
fn a_circle_has_an_arc_length() {
    let c = LogarithmicSpiral { a: 2.0, b: 0.0 };
    assert!((c.arc_length(0.0, 1.0) - 2.0).abs() < 1e-12);
}
