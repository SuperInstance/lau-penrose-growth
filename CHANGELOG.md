# Changelog

## 0.2.0

- Fixed: the tiling was not a tiling (ten rhombs on one center, overlapping children). Seeds and subdivision are now Penrose P3 deflation, tested for exactly-once coverage and matching edge marks.
- Fixed: rhomb corners, edge marks, arc length of a circle, curvature sign, panics and unbounded work on large arguments, `is_aperiodic` for repeating words.
- Changed (breaking): `sun` and `star` have 5 rhombs; `inflate`, `inflate_n`, `substitute_n`, `PenroseSequence::new`, `grow_skill`, `grow`, `golden_fixpoint`, `fibonacci` and `evaluate_cf` return `Option`.
- Removed (breaking): functions that always returned `true` (`growth_law_is_constructor`, `growth_is_computation`, `is_constitutive`), `Rhomb::deflate`, `PenroseTiling::is_aperiodic`, `has_sharp_peaks`, `is_quasicrystalline`, `golden_indexing`.
- Tests that expected ten rhombs, or covered removed functions, were corrected.
