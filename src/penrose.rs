//! Penrose rhomb tiling (P3) — fat and thin rhombs with matching rules.
//!
//! The Penrose tiling is aperiodic: no translational symmetry, yet completely
//! deterministic. Local coordination rules (arrow matching on edges) determine
//! the entire global structure. Inflation/deflation transforms the tiling into
//! a coarser or finer version of itself at φ scale.

use crate::golden::GoldenRatio;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Largest patch `inflate` will build.
pub const MAX_RHOMBS: usize = 200_000;

/// Edge arrow direction for matching rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EdgeArrow {
    /// Arrow points from vertex A to vertex B.
    Forward,
    /// Arrow points from vertex B to vertex A.
    Backward,
}

/// A directed edge of a rhomb with arrow matching information.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Edge {
    /// Length of this edge (1.0 for unit rhombs).
    pub length: f64,
    /// Arrow direction for matching.
    pub arrow: EdgeArrow,
    /// Edge type: fat rhombs have two types of edges, thin rhombs two others.
    pub edge_type: u8,
}

impl Edge {
    pub fn new(length: f64, arrow: EdgeArrow, edge_type: u8) -> Self {
        Self {
            length,
            arrow,
            edge_type,
        }
    }

    /// Two edges match if they have the same type and opposite arrows.
    pub fn matches(&self, other: &Edge) -> bool {
        self.edge_type == other.edge_type && self.arrow != other.arrow
    }
}

/// Type of Penrose rhomb.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RhombType {
    /// Fat rhomb: interior angles 72° and 108°.
    Fat,
    /// Thin rhomb: interior angles 36° and 144°.
    Thin,
}

impl RhombType {
    /// The acute angle of this rhomb type in radians.
    pub fn acute_angle(&self) -> f64 {
        match self {
            RhombType::Fat => std::f64::consts::PI * 2.0 / 5.0, // 72°
            RhombType::Thin => std::f64::consts::PI / 5.0,      // 36°
        }
    }

    /// The obtuse angle of this rhomb type in radians.
    pub fn obtuse_angle(&self) -> f64 {
        std::f64::consts::PI - self.acute_angle()
    }

    /// Area of a unit-edge rhomb of this type.
    pub fn unit_area(&self) -> f64 {
        self.acute_angle().sin()
    }

    /// Ratio of areas: fat/thin = φ.
    pub fn area_ratio() -> f64 {
        RhombType::Fat.unit_area() / RhombType::Thin.unit_area()
    }
}

/// A single rhomb tile in the Penrose tiling.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rhomb {
    /// Type: fat or thin.
    pub rhomb_type: RhombType,
    /// Center position.
    pub center: (f64, f64),
    /// Rotation angle in radians.
    pub rotation: f64,
    /// Edge length.
    pub edge_length: f64,
    /// Edges with matching rules.
    pub edges: [Edge; 4],
}

impl Rhomb {
    /// Create a new rhomb at origin with given type and edge length.
    pub fn new(rhomb_type: RhombType, center: (f64, f64), rotation: f64, edge_length: f64) -> Self {
        let edges = Self::make_edges(rhomb_type, edge_length);
        Self {
            rhomb_type,
            center,
            rotation,
            edge_length,
            edges,
        }
    }

    /// Edge marks in the order of `vertices()`. Type 1 is the single arrow,
    /// type 2 the double arrow; `Forward` points counter-clockwise.
    fn make_edges(rhomb_type: RhombType, length: f64) -> [Edge; 4] {
        use EdgeArrow::{Backward, Forward};
        let marks = match rhomb_type {
            RhombType::Fat => [(1, Backward), (2, Forward), (2, Backward), (1, Forward)],
            RhombType::Thin => [(1, Forward), (1, Backward), (2, Backward), (2, Forward)],
        };
        marks.map(|(kind, arrow)| Edge::new(length, arrow, kind))
    }

    /// Corners, counter-clockwise, starting at the one in the `rotation`
    /// direction. Corners 0 and 2 are the acute ones.
    pub fn vertices(&self) -> [(f64, f64); 4] {
        let half = self.rhomb_type.acute_angle() / 2.0;
        let (along, across) = (self.edge_length * half.cos(), self.edge_length * half.sin());
        let (cos, sin) = (self.rotation.cos(), self.rotation.sin());
        let (cx, cy) = self.center;
        [
            (cx + along * cos, cy + along * sin),
            (cx - across * sin, cy + across * cos),
            (cx - along * cos, cy - along * sin),
            (cx + across * sin, cy - across * cos),
        ]
    }

    /// Do the two rhombs carry matching marks on an edge they share?
    /// False if they share no edge.
    pub fn edges_match(&self, other: &Rhomb) -> bool {
        let (a, b) = (self.vertices(), other.vertices());
        let tol = 1e-6 * self.edge_length.abs();
        let same = |p: (f64, f64), q: (f64, f64)| (p.0 - q.0).hypot(p.1 - q.1) <= tol;
        (0..4).any(|i| {
            (0..4).any(|j| {
                same(a[i], b[(j + 1) % 4])
                    && same(a[(i + 1) % 4], b[j])
                    && self.edges[i].matches(&other.edges[j])
            })
        })
    }

    pub fn area(&self) -> f64 {
        self.rhomb_type.unit_area() * self.edge_length * self.edge_length
    }

    /// The two Robinson triangles the rhomb is made of.
    fn halves(&self) -> [Triangle; 2] {
        let v = self.vertices().map(|(x, y)| P(x, y));
        match self.rhomb_type {
            // apexes are the obtuse corners, the base joins the acute ones
            RhombType::Fat => [
                Triangle(true, v[1], v[2], v[0]),
                Triangle(true, v[3], v[2], v[0]),
            ],
            // apexes are the acute corners, the base joins the obtuse ones
            RhombType::Thin => [
                Triangle(false, v[0], v[3], v[1]),
                Triangle(false, v[2], v[3], v[1]),
            ],
        }
    }

    /// Deflation: the rhombs, with edges 1/phi as long, that cover this one.
    /// Those on its border stick out past it.
    pub fn inflate(&self) -> Vec<Rhomb> {
        deflate_all(std::slice::from_ref(self))
    }
}

#[derive(Clone, Copy)]
struct P(f64, f64);

impl P {
    /// The point a 1/phi of the way from `self` to `to`.
    fn golden(self, to: P) -> P {
        let t = GoldenRatio::PHI_INV;
        P(self.0 + (to.0 - self.0) * t, self.1 + (to.1 - self.1) * t)
    }
}

/// Half a rhomb: (is from a fat one, apex, base start, base end).
struct Triangle(bool, P, P, P);

impl Triangle {
    fn split(&self, out: &mut Vec<Triangle>) {
        let Triangle(fat, a, b, c) = *self;
        if fat {
            let q = b.golden(a);
            let r = b.golden(c);
            out.push(Triangle(true, r, c, a));
            out.push(Triangle(true, q, r, b));
            out.push(Triangle(false, r, q, a));
        } else {
            let p = a.golden(b);
            out.push(Triangle(false, c, p, b));
            out.push(Triangle(true, p, c, a));
        }
    }

    /// The whole rhomb this triangle is half of.
    fn rhomb(&self) -> Rhomb {
        let Triangle(fat, a, b, c) = *self;
        let center = ((b.0 + c.0) / 2.0, (b.1 + c.1) / 2.0);
        let base = (c.1 - b.1).atan2(c.0 - b.0);
        let (kind, rotation) = if fat {
            (RhombType::Fat, base)
        } else {
            (RhombType::Thin, base - std::f64::consts::FRAC_PI_2)
        };
        Rhomb::new(kind, center, rotation, (a.0 - b.0).hypot(a.1 - b.1))
    }
}

/// Deflate every rhomb once and join the triangle halves back into rhombs.
fn deflate_all(rhombs: &[Rhomb]) -> Vec<Rhomb> {
    let mut triangles = Vec::new();
    for r in rhombs {
        for half in r.halves() {
            half.split(&mut triangles);
        }
    }
    let mut seen: HashMap<(i64, i64), Vec<(f64, f64)>> = HashMap::new();
    let mut out = Vec::new();
    for t in &triangles {
        let r = t.rhomb();
        // Two halves of one rhomb have the same center.
        let size = 0.1 * r.edge_length.abs();
        let (x, y) = r.center;
        let (i, j) = ((x / size).floor() as i64, (y / size).floor() as i64);
        let known = (-1..=1).any(|di| {
            (-1..=1).any(|dj| {
                seen.get(&(i.saturating_add(di), j.saturating_add(dj)))
                    .is_some_and(|c| {
                        c.iter()
                            .any(|c| (c.0 - x).hypot(c.1 - y) < 0.01 * size.abs())
                    })
            })
        });
        if !known {
            seen.entry((i, j)).or_default().push(r.center);
            out.push(r);
        }
    }
    out
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PenroseTiling {
    /// The rhombs in the tiling.
    pub rhombs: Vec<Rhomb>,
    /// Generation (number of inflation steps from the initial configuration).
    pub generation: u32,
}

impl PenroseTiling {
    fn five(edge_length: f64, turn: f64) -> Self {
        let acute = RhombType::Fat.acute_angle();
        let reach = edge_length * (acute / 2.0).cos();
        let rhombs = (0..5)
            .map(|i| {
                let angle = i as f64 * acute;
                let center = (reach * angle.cos(), reach * angle.sin());
                Rhomb::new(RhombType::Fat, center, angle + turn, edge_length)
            })
            .collect();
        Self {
            rhombs,
            generation: 0,
        }
    }

    /// The sun: five fat rhombs sharing an acute corner at the origin.
    pub fn sun(edge_length: f64) -> Self {
        Self::five(edge_length, 0.0)
    }

    /// The star: the same outline with the edge marks the other way round.
    pub fn star(edge_length: f64) -> Self {
        Self::five(edge_length, std::f64::consts::PI)
    }

    /// One deflation step (edges become 1/phi as long). `None` if the result
    /// could pass `MAX_RHOMBS`, or a rhomb has a non-finite number or an edge
    /// that is not positive.
    pub fn inflate(&self) -> Option<Self> {
        if self.rhombs.len() > MAX_RHOMBS / 4 || !self.rhombs.iter().all(usable) {
            return None;
        }
        Some(Self {
            rhombs: deflate_all(&self.rhombs),
            generation: self.generation.saturating_add(1),
        })
    }

    pub fn inflate_n(&self, n: u32) -> Option<Self> {
        let mut tiling = self.clone();
        for _ in 0..n {
            if tiling.is_empty() {
                return None;
            }
            tiling = tiling.inflate()?;
        }
        Some(tiling)
    }

    pub fn count_by_type(&self) -> (usize, usize) {
        let fat = self
            .rhombs
            .iter()
            .filter(|r| r.rhomb_type == RhombType::Fat)
            .count();
        let thin = self.rhombs.len() - fat;
        (fat, thin)
    }

    pub fn fat_thin_ratio(&self) -> f64 {
        let (fat, thin) = self.count_by_type();
        if thin == 0 {
            return f64::INFINITY;
        }
        fat as f64 / thin as f64
    }

    pub fn total_area(&self) -> f64 {
        self.rhombs.iter().map(|r| r.area()).sum()
    }

    /// True if every edge shared by two rhombs carries matching marks and no
    /// edge is shared by more. It does not look for overlaps or gaps away
    /// from shared edges. An empty tiling is not verified.
    pub fn verify_matching_rules(&self) -> bool {
        if self.rhombs.is_empty() || !self.rhombs.iter().all(usable) {
            return false;
        }
        let size = 0.1
            * self
                .rhombs
                .iter()
                .fold(f64::INFINITY, |m, r| m.min(r.edge_length));
        let mut cells: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
        // (start, end, mark, how many rhombs use it)
        let mut edges: Vec<((f64, f64), (f64, f64), Edge, u8)> = Vec::new();
        let near = |p: (f64, f64), q: (f64, f64)| (p.0 - q.0).hypot(p.1 - q.1) < 0.01 * size;
        for r in &self.rhombs {
            let v = r.vertices();
            for k in 0..4 {
                let (from, to, mark) = (v[k], v[(k + 1) % 4], r.edges[k]);
                let mid = ((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0);
                let (i, j) = ((mid.0 / size).floor() as i64, (mid.1 / size).floor() as i64);
                let found = (-1..=1)
                    .flat_map(|di| (-1..=1).map(move |dj| (di, dj)))
                    .flat_map(|(di, dj)| {
                        cells
                            .get(&(i.saturating_add(di), j.saturating_add(dj)))
                            .into_iter()
                            .flatten()
                    })
                    .copied()
                    .find(|&e| {
                        let (a, b, ..) = edges[e];
                        near(mid, ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0))
                    });
                match found {
                    None => {
                        cells.entry((i, j)).or_default().push(edges.len());
                        edges.push((from, to, mark, 1));
                    }
                    Some(e) => {
                        let (a, b, other, used) = edges[e];
                        if used != 1 || !near(a, to) || !near(b, from) || !other.matches(&mark) {
                            return false;
                        }
                        edges[e].3 = 2;
                    }
                }
            }
        }
        true
    }

    pub fn len(&self) -> usize {
        self.rhombs.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rhombs.is_empty()
    }

    /// Is every rhomb, turned by 72 degrees about the origin, another rhomb of
    /// the patch? Compares centers and types.
    pub fn has_fivefold_symmetry(&self) -> bool {
        if self.rhombs.is_empty() || !self.rhombs.iter().all(usable) {
            return false;
        }
        let (sin, cos) = (std::f64::consts::PI * 0.4).sin_cos();
        let mut by_x: Vec<(f64, f64, RhombType)> = self
            .rhombs
            .iter()
            .map(|r| (r.center.0, r.center.1, r.rhomb_type))
            .collect();
        by_x.sort_by(|a, b| a.0.total_cmp(&b.0));
        self.rhombs.iter().all(|r| {
            let (x, y) = r.center;
            let (tx, ty) = (x * cos - y * sin, x * sin + y * cos);
            let tol = 1e-6 * r.edge_length;
            let first = by_x.partition_point(|c| c.0 < tx - tol);
            by_x[first..]
                .iter()
                .take_while(|c| c.0 <= tx + tol)
                .any(|c| (c.1 - ty).abs() <= tol && c.2 == r.rhomb_type)
        })
    }
}

fn usable(r: &Rhomb) -> bool {
    r.edge_length > 0.0
        && [r.edge_length, r.center.0, r.center.1, r.rotation]
            .iter()
            .all(|v| v.abs() < 1e12)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rhomb_type_angles() {
        let fat_angle = RhombType::Fat.acute_angle().to_degrees();
        assert!((fat_angle - 72.0).abs() < 1e-10);

        let thin_angle = RhombType::Thin.acute_angle().to_degrees();
        assert!((thin_angle - 36.0).abs() < 1e-10);
    }

    #[test]
    fn test_rhomb_type_obtuse_angles() {
        assert!((RhombType::Fat.obtuse_angle().to_degrees() - 108.0).abs() < 1e-10);
        assert!((RhombType::Thin.obtuse_angle().to_degrees() - 144.0).abs() < 1e-10);
    }

    #[test]
    fn test_fat_thin_area_ratio() {
        let ratio = RhombType::area_ratio();
        assert!((ratio - GoldenRatio::PHI).abs() < 0.1);
    }

    #[test]
    fn test_edge_matching() {
        let e1 = Edge::new(1.0, EdgeArrow::Forward, 0);
        let e2 = Edge::new(1.0, EdgeArrow::Backward, 0);
        assert!(e1.matches(&e2));
    }

    #[test]
    fn test_edge_no_match_same_arrow() {
        let e1 = Edge::new(1.0, EdgeArrow::Forward, 0);
        let e2 = Edge::new(1.0, EdgeArrow::Forward, 0);
        assert!(!e1.matches(&e2));
    }

    #[test]
    fn test_edge_no_match_different_type() {
        let e1 = Edge::new(1.0, EdgeArrow::Forward, 0);
        let e2 = Edge::new(1.0, EdgeArrow::Backward, 1);
        assert!(!e1.matches(&e2));
    }

    #[test]
    fn test_rhomb_vertices() {
        let rhomb = Rhomb::new(RhombType::Fat, (0.0, 0.0), 0.0, 1.0);
        let verts = rhomb.vertices();
        assert_eq!(verts.len(), 4);
    }

    #[test]
    fn test_rhomb_area() {
        let fat = Rhomb::new(RhombType::Fat, (0.0, 0.0), 0.0, 1.0);
        let thin = Rhomb::new(RhombType::Thin, (0.0, 0.0), 0.0, 1.0);
        assert!(fat.area() > thin.area());
    }

    #[test]
    fn test_sun_tiling() {
        let tiling = PenroseTiling::sun(1.0);
        assert_eq!(tiling.len(), 5);
        assert_eq!(tiling.generation, 0);
    }

    #[test]
    fn test_star_tiling() {
        let tiling = PenroseTiling::star(1.0);
        assert_eq!(tiling.len(), 5);
    }

    #[test]
    fn test_inflation_grows() {
        let tiling = PenroseTiling::sun(1.0);
        let inflated = tiling.inflate().unwrap();
        assert!(inflated.len() >= tiling.len());
        assert_eq!(inflated.generation, 1);
    }

    #[test]
    fn test_inflate_n() {
        let tiling = PenroseTiling::sun(1.0);
        let inflated = tiling.inflate_n(3).unwrap();
        assert_eq!(inflated.generation, 3);
    }

    #[test]
    fn test_matching_rules_valid() {
        let tiling = PenroseTiling::sun(1.0);
        assert!(tiling.verify_matching_rules());
    }

    #[test]
    fn test_count_by_type_sun() {
        let tiling = PenroseTiling::sun(1.0);
        let (fat, thin) = tiling.count_by_type();
        assert_eq!(fat, 5);
        assert_eq!(thin, 0);
    }

    #[test]
    fn test_rhomb_edges_match() {
        let r1 = Rhomb::new(RhombType::Fat, (0.0, 0.0), 0.0, 1.0);
        let r2 = Rhomb::new(RhombType::Thin, (0.0, 0.0), 0.0, 1.0);
        // Fat and thin have different edge types, but matching arrow patterns
        assert!(!r1.edges_match(&r2)); // Different edge types → no match
    }

    #[test]
    fn test_rhomb_serialization() {
        let rhomb = Rhomb::new(RhombType::Fat, (1.0, 2.0), 0.5, 1.0);
        let json = serde_json::to_string(&rhomb).unwrap();
        let back: Rhomb = serde_json::from_str(&json).unwrap();
        assert_eq!(back.rhomb_type, RhombType::Fat);
        assert!((back.center.0 - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_tiling_serialization() {
        let tiling = PenroseTiling::sun(1.0);
        let json = serde_json::to_string(&tiling).unwrap();
        let back: PenroseTiling = serde_json::from_str(&json).unwrap();
        assert_eq!(back.len(), 5);
        assert_eq!(back.generation, 0);
    }
}
