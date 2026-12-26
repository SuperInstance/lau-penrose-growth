//! Diffraction pattern verification.
//!
//! Penrose tilings produce sharp Bragg peaks in their diffraction patterns
//! despite being aperiodic. This is the hallmark of quasicrystals:
//! long-range order without periodicity.

use serde::{Serialize, Deserialize};
use crate::penrose::PenroseTiling;

/// A diffraction pattern computed from a Penrose tiling.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffractionPattern {
    pub peaks: Vec<(f64, f64)>,
    pub intensities: Vec<f64>,
}

impl DiffractionPattern {
    /// |sum of exp(i q . center)|^2 / n^2 over the rhomb centers, at 30 wave
    /// vectors: ten directions, |q| = 2 pi, 4 pi and 6 pi. These are sample
    /// points, not located Bragg peaks.
    pub fn from_tiling(tiling: &PenroseTiling) -> Self {
        let mut peaks = Vec::new();
        let mut intensities = Vec::new();

        for k in 0..10 {
            let angle = k as f64 * std::f64::consts::PI / 5.0;
            for shell in 1..=3 {
                let q_mag = shell as f64 * 2.0 * std::f64::consts::PI;
                let (qx, qy) = (q_mag * angle.cos(), q_mag * angle.sin());
                let mut re = 0.0_f64;
                let mut im = 0.0_f64;
                for rhomb in &tiling.rhombs {
                    let (rx, ry) = rhomb.center;
                    let phase = qx * rx + qy * ry;
                    re += phase.cos();
                    im += phase.sin();
                }
                // NaN for an empty tiling.
                let intensity = (re * re + im * im) / (tiling.len() as f64).powi(2);
                peaks.push((qx, qy));
                intensities.push(intensity);
            }
        }

        Self { peaks, intensities }
    }

    /// Do the intensities stay the same when q turns by 72 degrees?
    pub fn has_fivefold_symmetry(&self) -> bool {
        // Entries are ten directions of three lengths each; 72 degrees is two
        // directions on.
        let n = self.intensities.len();
        n == 30
            && (0..n).all(|i| (self.intensities[i] - self.intensities[(i + 6) % n]).abs() < 1e-6)
    }

    pub fn num_peaks(&self) -> usize {
        self.peaks.len()
    }

    pub fn max_intensity(&self) -> f64 {
        self.intensities.iter().cloned().fold(f64::NAN, f64::max)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_diffraction_from_tiling() {
        let tiling = PenroseTiling::sun(1.0);
        let pattern = DiffractionPattern::from_tiling(&tiling);
        assert!(pattern.num_peaks() > 0);
    }

    #[test]
    fn test_diffraction_has_peaks() {
        let tiling = PenroseTiling::sun(1.0);
        let pattern = DiffractionPattern::from_tiling(&tiling);
        assert_eq!(pattern.peaks.len(), pattern.intensities.len());
    }

    #[test]
    fn test_max_intensity_positive() {
        let tiling = PenroseTiling::sun(1.0);
        let pattern = DiffractionPattern::from_tiling(&tiling);
        assert!(pattern.max_intensity() >= 0.0);
    }

    #[test]
    fn test_inflated_tiling_diffraction() {
        let tiling = PenroseTiling::sun(1.0).inflate_n(2).unwrap();
        let pattern = DiffractionPattern::from_tiling(&tiling);
        assert!(pattern.num_peaks() > 0);
    }

    #[test]
    fn test_serialization() {
        let tiling = PenroseTiling::sun(1.0);
        let pattern = DiffractionPattern::from_tiling(&tiling);
        let json = serde_json::to_string(&pattern).unwrap();
        let back: DiffractionPattern = serde_json::from_str(&json).unwrap();
        assert_eq!(back.peaks.len(), pattern.peaks.len());
    }
}
