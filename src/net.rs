//! Single-sheet connectivity (SCHDOC-FORMAT v2.1 §8), good enough for net highlighting.

use std::collections::HashMap;

use crate::scene::{Conn, NamedKind, Scene, NONE, P};

#[derive(Clone, Debug)]
pub struct Net {
    pub name: String,
    pub objs: Vec<u32>,
    pub pins: Vec<u32>,
}

struct Dsu(Vec<usize>);
impl Dsu {
    fn find(&mut self, x: usize) -> usize {
        let mut r = x;
        while self.0[r] != r {
            r = self.0[r];
        }
        let mut c = x;
        while self.0[c] != r {
            let n = self.0[c];
            self.0[c] = r;
            c = n;
        }
        r
    }
    fn union(&mut self, a: usize, b: usize) {
        let (a, b) = (self.find(a), self.find(b));
        if a != b {
            self.0[a] = b;
        }
    }
}

/// Distance under which two connection points coincide, in DXP units (0.1 = 1 mil), with room for
/// the frac rounding (§10 step 14: compare coordinates exactly). Automatic junctions count items
/// only when they coincide (§8.3); for connection, metric sheets use `seg_tol` (§8.2 rule 5).
pub const TOL: f64 = 5e-6;
pub const EXACT: f64 = 5e-6;

/// How far a connection point (wire vertex, pin tip, power port, port end, net label, sheet entry)
/// may lie from a wire segment and still join it. On a metric sheet (odd Display_Unit: 1, 3, 5, 7)
/// a point joins within 0.2 units of the segment, ends included, in Chebyshev (x/y) distance; on an
/// imperial sheet only exactly (§8.2 rule 5). Automatic junctions are stricter (§8.3, scene.rs
/// auto_junctions).
pub fn seg_tol(display_unit: i64) -> f64 {
    // 0.2 itself joins: allow for the float sum of whole and frac
    if display_unit % 2 == 1 { 0.2 + EXACT } else { EXACT }
}

/// A wire's vertices for connectivity: only exact duplicate vertices are dropped.
pub fn clean_wire(pts: &[P]) -> Vec<P> {
    let mut out: Vec<P> = Vec::with_capacity(pts.len());
    for &p in pts {
        if !out.last().is_some_and(|q| (p[0] - q[0]).abs() <= TOL && (p[1] - q[1]).abs() <= TOL) {
            out.push(p);
        }
    }
    out
}

/// Group points within `tol` of each other in x and in y, transitively. Returns, per point, a
/// representative point index of its group (the first point of the group).
pub fn cluster(pts: &[P], tol: f64) -> Vec<usize> {
    let tol = tol.max(TOL);
    let cell = |p: P| ((p[0] / tol).floor() as i64, (p[1] / tol).floor() as i64);
    let mut grid: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
    let mut dsu = Dsu((0..pts.len()).collect());
    for (i, &p) in pts.iter().enumerate() {
        let c = cell(p);
        for dx in -1..=1 {
            for dy in -1..=1 {
                if let Some(v) = grid.get(&(c.0 + dx, c.1 + dy)) {
                    for &j in v {
                        let q = pts[j];
                        if (p[0] - q[0]).abs() <= tol && (p[1] - q[1]).abs() <= tol {
                            dsu.union(i, j);
                        }
                    }
                }
            }
        }
        grid.entry(c).or_default().push(i);
    }
    let mut first: HashMap<usize, usize> = HashMap::new();
    (0..pts.len()).map(|i| *first.entry(dsu.find(i)).or_insert(i)).collect()
}

/// Spatial index of segments (bounding boxes grown by `PAD`).
pub struct SegIndex {
    grid: HashMap<(i64, i64), Vec<usize>>,
    big: Vec<usize>,
}

const CELL: f64 = 50.0;
/// more than the largest connection tolerance (0.2 on metric sheets)
const PAD: f64 = 0.25;

impl SegIndex {
    pub fn new(segs: impl Iterator<Item = (P, P)>) -> Self {
        let mut grid: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
        let mut big = Vec::new();
        for (si, (a, b)) in segs.enumerate() {
            let f = |v: f64| (v / CELL).floor() as i64;
            let (x0, x1) = (f(a[0].min(b[0]) - PAD), f(a[0].max(b[0]) + PAD));
            let (y0, y1) = (f(a[1].min(b[1]) - PAD), f(a[1].max(b[1]) + PAD));
            if (x1 - x0 + 1) * (y1 - y0 + 1) > 4000 {
                big.push(si);
                continue;
            }
            for x in x0..=x1 {
                for y in y0..=y1 {
                    grid.entry((x, y)).or_default().push(si);
                }
            }
        }
        SegIndex { grid, big }
    }

    /// Candidate segments near `p`.
    pub fn near(&self, p: P) -> impl Iterator<Item = usize> + '_ {
        let c = ((p[0] / CELL).floor() as i64, (p[1] / CELL).floor() as i64);
        self.grid.get(&c).into_iter().flatten().chain(self.big.iter()).copied()
    }
}

/// Distance from `p` to the line through a, b, and the position of its foot along the segment
/// (in units from a); None for a degenerate segment.
fn foot(p: P, a: P, b: P) -> Option<(f64, f64, f64)> {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l = (dx * dx + dy * dy).sqrt();
    if l < 1e-9 {
        return None;
    }
    let cross = ((p[0] - a[0]) * dy - (p[1] - a[1]) * dx).abs() / l;
    let t = ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l;
    Some((cross, t, l))
}

/// Debug text: distance of `p` from the segment a-b, its foot from each end, the segment length.
pub fn seg_debug(p: P, a: P, b: P) -> String {
    match foot(p, a, b) {
        Some((d, t, l)) => format!("d{d:.5} t{t:.4} u{:.4} l{l:.4}", l - t),
        None => "degenerate".into(),
    }
}

/// Chebyshev (x/y) distance from `p` to the segment a-b: the smallest r such that some point of
/// the segment lies within r of `p` in x and in y: the distance of §8.2 rule 5.
pub fn cheb_seg(p: P, a: P, b: P) -> f64 {
    let (u, v) = (p[0] - a[0], p[1] - a[1]);
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let f = |t: f64| (u - t * dx).abs().max((v - t * dy).abs());
    // the minimum of this convex piecewise-linear function lies at an end or a break point
    let mut best = f(0.0).min(f(1.0));
    let mut try_t = |t: f64| {
        if t.is_finite() && t > 0.0 && t < 1.0 {
            best = best.min(f(t));
        }
    };
    try_t(u / dx);
    try_t(v / dy);
    try_t((u - v) / (dx - dy));
    try_t((u + v) / (dx + dy));
    best
}

fn cheb(p: P, q: P) -> f64 {
    (p[0] - q[0]).abs().max((p[1] - q[1]).abs())
}

/// `p` touches the segment a-b (ends included): within `tol` of it in x and in y.
pub fn on_seg(p: P, a: P, b: P, tol: f64) -> bool {
    cheb_seg(p, a, b) <= tol
}

/// `p` lies on the interior of the segment a-b within `tol`: within `tol` of it and more than
/// `tol` from either end: a segment passing through a point under §8.3.
pub fn in_seg(p: P, a: P, b: P, tol: f64) -> bool {
    let e = tol.max(TOL);
    cheb_seg(p, a, b) <= tol && cheb(p, a) > e && cheb(p, b) > e
}

pub fn compute(scene: &mut Scene) -> Vec<Net> {
    let conn: &Conn = &scene.conn;
    // nodes: each wire, each pin, each named object, each port, each entry
    let mut nodes: Vec<u32> = Vec::new(); // obj id per node
    let mut is_pin: Vec<bool> = Vec::new();
    let mut segs: Vec<(usize, P, P)> = Vec::new();
    let mut points: Vec<(usize, P)> = Vec::new(); // connection points of point-like nodes
    let mut wire_ends: Vec<(usize, P)> = Vec::new();
    for (o, pts) in &conn.wires {
        let n = nodes.len();
        nodes.push(*o);
        is_pin.push(false);
        for w in pts.windows(2) {
            segs.push((n, w[0], w[1]));
        }
        if let (Some(a), Some(b)) = (pts.first(), pts.last()) {
            wire_ends.push((n, *a));
            wire_ends.push((n, *b));
        }
        // inner vertices are connection points too
        for p in pts {
            points.push((n, *p));
        }
    }
    // Net naming with Altium Designer's default project options (SCHDOC-FORMAT v2.1 §8.4): net label 4,
    // off-sheet connector 3 (R), power port / hidden power pin 2, sheet entry 1; ports join
    // same-named ports but do not name nets (0). Sheet entries name only nets without pins: a net
    // with a pin and no label or power port takes the `Net<designator>_<pin>` name (§8.4). They do
    // not join by name (each leads into its own child instance).
    let mut names: Vec<(usize, String, u8)> = Vec::new(); // node, name, priority
    for (o, tip, hidden) in &conn.pins {
        let n = nodes.len();
        nodes.push(*o);
        is_pin.push(true);
        points.push((n, *tip));
        if let Some(h) = hidden {
            names.push((n, h.clone(), 2));
        }
    }
    for (o, p, name, kind) in &conn.named {
        let n = nodes.len();
        nodes.push(*o);
        is_pin.push(false);
        points.push((n, *p));
        if !name.is_empty() {
            let prio = match kind {
                NamedKind::NetLabel => 4,
                NamedKind::OffSheet => 3,
                NamedKind::Power => 2,
            };
            names.push((n, name.clone(), prio));
        }
    }
    for (o, a, b, name) in &conn.ports {
        let n = nodes.len();
        nodes.push(*o);
        is_pin.push(false);
        points.push((n, *a));
        points.push((n, *b));
        if !name.is_empty() {
            names.push((n, name.clone(), 0));
        }
    }
    for (o, p, name) in &conn.entries {
        let n = nodes.len();
        nodes.push(*o);
        is_pin.push(false);
        points.push((n, *p));
        if !name.is_empty() {
            names.push((n, name.clone(), 1));
        }
    }
    let mut junction_nodes: Vec<(usize, P)> = Vec::new();
    for (o, p) in &conn.junctions {
        let n = nodes.len();
        nodes.push(*o);
        is_pin.push(false);
        junction_nodes.push((n, *p));
    }
    let mut dsu = Dsu((0..nodes.len()).collect());
    // coincident points (within TOL)
    let all: Vec<(usize, P)> = points.iter().chain(junction_nodes.iter()).copied().collect();
    let pts: Vec<P> = all.iter().map(|x| x.1).collect();
    // within seg_tol on metric sheets, connection points join without a wire (§8.2 rule 5)
    for (i, r) in cluster(&pts, conn.seg_tol).into_iter().enumerate() {
        if r != i {
            dsu.union(all[i].0, all[r].0);
        }
    }
    // points (wire ends, pin tips, labels, ports, junctions) on wire segments
    let mut probe: Vec<(usize, P)> = wire_ends.clone();
    for (n, p) in points.iter().chain(junction_nodes.iter()) {
        if !nodes.is_empty() && *n < nodes.len() {
            probe.push((*n, *p));
        }
    }
    let index = SegIndex::new(segs.iter().map(|&(_, a, b)| (a, b)));
    for (n, p) in probe {
        for si in index.near(p) {
            let (wn, a, b) = segs[si];
            // any connection point joins a wire within seg_tol of a segment, ends included
            // (§8.2 rules 1, 2 and 5)
            if on_seg(p, a, b, conn.seg_tol.max(EXACT)) {
                dsu.union(n, wn);
            }
        }
    }
    // same names
    let mut by_name: HashMap<String, usize> = HashMap::new();
    for (n, name, prio) in &names {
        if *prio == 1 {
            continue; // sheet entries do not join by name
        }
        // net names are not case-sensitive (§8.4)
        let k = format!("{}{}", u8::from(*prio == 0), name.to_uppercase());
        match by_name.get(&k) {
            Some(&m) => dsu.union(*n, m),
            None => {
                by_name.insert(k, *n);
            }
        }
    }
    // collect groups
    let mut groups: HashMap<usize, Vec<usize>> = HashMap::new();
    for n in 0..nodes.len() {
        let r = dsu.find(n);
        groups.entry(r).or_default().push(n);
    }
    let mut name_of: HashMap<usize, (u8, String)> = HashMap::new();
    for (n, name, prio) in &names {
        if *prio == 0 {
            continue; // ports do not name nets by default
        }
        let r = dsu.find(*n);
        if *prio == 1 && groups[&r].iter().any(|&m| is_pin[m]) {
            continue; // a sheet entry never names a net that has a pin (§8.4)
        }
        let e = name_of.entry(r).or_insert((*prio, name.clone()));
        // higher priority wins; of equal names differing only in case the first is kept
        if *prio > e.0 || (*prio == e.0 && name.to_uppercase() < e.1.to_uppercase()) {
            *e = (*prio, name.clone());
        }
    }
    let mut nets = Vec::new();
    let mut keys: Vec<usize> = groups.keys().copied().collect();
    keys.sort();
    for r in keys {
        let members = &groups[&r];
        let pins: Vec<u32> = members.iter().filter(|&&n| is_pin[n]).map(|&n| nodes[n]).collect();
        let has_conductor = members.iter().any(|&n| !is_pin[n]);
        if pins.len() + usize::from(has_conductor) < 2 && name_of.get(&r).is_none() {
            continue;
        }
        let name = match name_of.get(&r) {
            Some((_, s)) => s.clone(),
            None => {
                // `Net<designator>_<pin>` of the pin whose designator sorts lowest by number
                // (C3 before C20, §8.4); ties by pin number (unresolved in the spec)
                let pin_label = pins
                    .iter()
                    .map(|&p| {
                        let o = &scene.objs[p as usize];
                        let comp = if o.parent != NONE { scene.objs[o.parent as usize].label.split_whitespace().next().unwrap_or("").to_string() } else { String::new() };
                        let pin = o.label.split_whitespace().next().unwrap_or("").to_string();
                        (comp, pin)
                    })
                    .min_by(|a, b| natord(&a.0, &b.0).then_with(|| natord(&a.1, &b.1)))
                    .map(|(comp, pin)| format!("Net{comp}_{pin}"))
                    .unwrap_or_else(|| format!("N{:05}", nets.len()));
                pin_label
            }
        };
        let objs: Vec<u32> = members.iter().map(|&n| nodes[n]).collect();
        nets.push(Net { name, objs, pins });
    }
    nets.sort_by(|a, b| natord(&a.name, &b.name));
    for (ni, net) in nets.iter().enumerate() {
        for &o in &net.objs {
            if let Some(ob) = scene.objs.get_mut(o as usize) {
                ob.net = ni as u32;
            }
        }
    }
    nets
}

/// Natural sort (U2 < U10).
pub fn natord(a: &str, b: &str) -> std::cmp::Ordering {
    let ka = nat_key(a);
    let kb = nat_key(b);
    ka.cmp(&kb)
}

fn nat_key(s: &str) -> Vec<(String, u64)> {
    let mut out = Vec::new();
    let mut txt = String::new();
    let mut num = String::new();
    for c in s.chars() {
        if c.is_ascii_digit() {
            num.push(c);
        } else {
            if !num.is_empty() {
                out.push((std::mem::take(&mut txt).to_uppercase(), num.parse().unwrap_or(0)));
                num.clear();
            }
            txt.push(c);
        }
    }
    out.push((txt.to_uppercase(), num.parse().unwrap_or(0)));
    out
}
