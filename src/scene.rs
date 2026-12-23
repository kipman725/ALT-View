//! Converts records into drawable primitives and selectable objects (world units = DXP, y up).

use std::collections::HashMap;

use eframe::egui::Color32;

use crate::doc::{Document, Rec};
use crate::props::{decode_tilde, tcolor, Props};

pub type P = [f64; 2];
pub const NONE: u32 = u32::MAX;

#[derive(Clone, Copy, Debug)]
pub struct BB {
    pub min: P,
    pub max: P,
}

impl BB {
    pub const EMPTY: BB = BB { min: [f64::INFINITY; 2], max: [f64::NEG_INFINITY; 2] };
    pub fn add(&mut self, p: P) {
        self.min[0] = self.min[0].min(p[0]);
        self.min[1] = self.min[1].min(p[1]);
        self.max[0] = self.max[0].max(p[0]);
        self.max[1] = self.max[1].max(p[1]);
    }
    pub fn union(&mut self, o: &BB) {
        if o.is_valid() {
            self.add(o.min);
            self.add(o.max);
        }
    }
    pub fn is_valid(&self) -> bool {
        self.min[0] <= self.max[0] && self.min[1] <= self.max[1]
    }
    pub fn grow(&self, d: f64) -> BB {
        BB { min: [self.min[0] - d, self.min[1] - d], max: [self.max[0] + d, self.max[1] + d] }
    }
    pub fn contains(&self, p: P) -> bool {
        p[0] >= self.min[0] && p[0] <= self.max[0] && p[1] >= self.min[1] && p[1] <= self.max[1]
    }
    pub fn intersects(&self, o: &BB) -> bool {
        self.min[0] <= o.max[0] && self.max[0] >= o.min[0] && self.min[1] <= o.max[1] && self.max[1] >= o.min[1]
    }
    pub fn of(pts: &[P]) -> BB {
        let mut b = BB::EMPTY;
        for p in pts {
            b.add(*p);
        }
        b
    }
}

#[derive(Clone, Debug)]
pub enum Shape {
    /// Polyline; `w` in world units (0 = hairline); dash: 0 solid, 1 dashed, 2 dotted, 3 dash-dot.
    Line { pts: Vec<P>, w: f32, color: Color32, dash: u8, closed: bool },
    /// Filled simple polygon.
    Fill { pts: Vec<P>, color: Color32 },
    /// Single-line text. `font` is a 1-based font id of the document font table.
    Text { pos: P, text: String, font: i64, orient: u8, just: u8, color: Color32, mirror: bool, overbar: bool },
    /// Multi-line text in a box (text frame / note).
    TextBox { min: P, max: P, text: String, font: i64, color: Color32, align: u8, wrap: bool, clip: bool, margin: f64 },
    Image { min: P, max: P, key: String },
}

#[derive(Clone, Debug)]
pub struct Prim {
    pub shape: Shape,
    pub obj: u32,
    pub sub: u32,
    pub bb: BB,
}

#[derive(Clone, Debug)]
pub struct Obj {
    pub rec: usize,
    pub kind: &'static str,
    pub label: String,
    pub bb: BB,
    pub parent: u32,
    pub net: u32,
}

#[derive(Clone, Debug, Default)]
pub struct Conn {
    pub wires: Vec<(u32, Vec<P>)>,
    pub buses: Vec<(u32, Vec<P>)>,
    pub pins: Vec<(u32, P, Option<String>)>,
    /// point objects with a name: (obj, point, name, kind)
    pub named: Vec<(u32, P, String, NamedKind)>,
    pub junctions: Vec<(u32, P)>,
    pub ports: Vec<(u32, P, P, String)>,
    pub entries: Vec<(u32, P, String)>,
    /// How far a hot spot or wire end may lie off a wire segment's interior and still join it:
    /// 0.2 units on a metric sheet, exact on an imperial one (SCHDOC-FORMAT v2.0 §8.2 rule 5)
    pub seg_tol: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NamedKind {
    NetLabel,
    Power,
    /// Off-sheet connector (17 with `IsCrossSheetConnector=T`).
    OffSheet,
}

#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub prims: Vec<Prim>,
    pub objs: Vec<Obj>,
    pub bb: Option<BB>,
    pub conn: Conn,
    pub junctions: JunctionStats,
    /// Diagnostics for the corpus test: `extra:SIG` / `missed:SIG` per junction disagreeing with
    /// the stored automatic junctions (SIG = item counts at the point).
    pub junction_debug: Vec<String>,
}

/// How the automatic junctions of a sheet were rebuilt (SCHDOC-FORMAT v2.0 §8.3).
#[derive(Clone, Copy, Debug, Default)]
pub struct JunctionStats {
    /// Stored junctions with `Locked=T` (user junctions, drawn as stored).
    pub locked: usize,
    /// Stored junctions without `Locked=T` (Altium drops them on load).
    pub stored_auto: usize,
    /// Junctions the viewer generated.
    pub computed: usize,
    /// Generated junctions that coincide with a stored unlocked one.
    pub matched: usize,
}

/// `Obj::rec` of an object the viewer generated (automatic junction) that has no stored record.
pub const NO_REC: usize = usize::MAX;

/// Font em height in world units for a point size. Altium draws schematic text with
/// one point per DXP unit (10 pt -> 100 mil em, about 66 mil cap height), not at
/// true typographic scale (which would be 139 mil).
/// Which ends of a port are pointed, (location end, far end), from its IOType and which ends
/// are connected (see `Ctx::port_arrows`).
pub fn port_ends(io: i64, vertical: bool, ca: bool, cb: bool) -> (bool, bool) {
    if io == 3 {
        return (true, true);
    }
    match (ca, cb) {
        (false, false) => if vertical { (true, false) } else { (false, true) },
        (true, false) => match io { 1 => (false, true), 2 => (true, false), _ => (false, false) },
        (false, true) => match io { 1 => (true, false), 2 => (false, true), _ => (false, false) },
        (true, true) => (false, false),
    }
}

/// Outline of a port body with pointed ends (a0 at the location, a1 at the far end).
pub fn port_outline(loc: P, vertical: bool, width: f64, h: f64, (a0, a1): (bool, bool)) -> Vec<P> {
    let d = if vertical { [0.0, 1.0] } else { [1.0, 0.0] };
    let l = |x: f64, y: f64| local(loc, d, x, y);
    let tip = h.min(width / 2.0);
    let mut pts = Vec::new();
    if a0 {
        pts.push(l(0.0, 0.0));
        pts.push(l(h, tip));
    } else {
        pts.push(l(h, 0.0));
    }
    if a1 {
        pts.push(l(h, width - tip));
        pts.push(l(0.0, width));
        pts.push(l(-h, width - tip));
    } else {
        pts.push(l(h, width));
        pts.push(l(-h, width));
    }
    if a0 {
        pts.push(l(-h, tip));
    } else {
        pts.push(l(-h, 0.0));
    }
    pts
}

/// Splits a special-string expression at `+` outside quotes.
fn split_expr(e: &str) -> Vec<String> {
    let (mut out, mut cur, mut q) = (Vec::new(), String::new(), false);
    for c in e.chars() {
        if c == '\'' {
            q = !q;
        }
        if c == '+' && !q {
            out.push(std::mem::take(&mut cur));
        } else {
            cur.push(c);
        }
    }
    out.push(cur);
    out
}

pub fn em_units(size_pt: f32) -> f64 {
    size_pt as f64
}

pub fn line_w(size: i64) -> f32 {
    match size {
        1 => 1.0,
        2 => 3.0,
        3 => 5.0,
        _ => 0.0,
    }
}

fn rot(q: i64) -> P {
    match q.rem_euclid(4) {
        0 => [1.0, 0.0],
        1 => [0.0, 1.0],
        2 => [-1.0, 0.0],
        _ => [0.0, -1.0],
    }
}

fn add(a: P, b: P) -> P {
    [a[0] + b[0], a[1] + b[1]]
}
fn mul(a: P, s: f64) -> P {
    [a[0] * s, a[1] * s]
}

/// Local frame: `y` along direction `d`, `x` to the right of it.
fn local(origin: P, d: P, x: f64, y: f64) -> P {
    let perp = [d[1], -d[0]];
    [origin[0] + d[0] * y + perp[0] * x, origin[1] + d[1] * y + perp[1] * x]
}

pub fn arc_pts(c: P, rx: f64, ry: f64, a0: f64, a1: f64) -> Vec<P> {
    let mut s = a0.rem_euclid(360.0);
    let mut e = a1;
    if (a1 - a0).abs() >= 360.0 - 1e-9 || (a0.rem_euclid(360.0) == 0.0 && (a1 - 360.0).abs() < 1e-9) {
        s = 0.0;
        e = 360.0;
    } else {
        e = e.rem_euclid(360.0);
        if e <= s {
            e += 360.0;
        }
    }
    let sweep = e - s;
    let r = rx.max(ry).max(0.01);
    let n = ((sweep / 360.0) * (24.0 + r.sqrt() * 8.0)).ceil().clamp(4.0, 256.0) as usize;
    (0..=n)
        .map(|i| {
            let a = (s + sweep * i as f64 / n as f64).to_radians();
            [c[0] + rx * a.cos(), c[1] + ry * a.sin()]
        })
        .collect()
}

fn bezier_pts(cp: &[P]) -> Vec<P> {
    let mut out = Vec::new();
    if cp.len() < 2 {
        return cp.to_vec();
    }
    if cp.len() < 4 {
        return cp.to_vec();
    }
    let mut k = 0;
    while k + 3 < cp.len() {
        let (p0, p1, p2, p3) = (cp[k], cp[k + 1], cp[k + 2], cp[k + 3]);
        for i in 0..=32 {
            if k > 0 && i == 0 {
                continue;
            }
            let t = i as f64 / 32.0;
            let u = 1.0 - t;
            let f = |a: f64, b: f64, c: f64, d: f64| u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d;
            out.push([f(p0[0], p1[0], p2[0], p3[0]), f(p0[1], p1[1], p2[1], p3[1])]);
        }
        k += 3;
    }
    out
}

fn rrect_pts(a: P, b: P, rx: f64, ry: f64) -> Vec<P> {
    let (x0, x1) = (a[0].min(b[0]), a[0].max(b[0]));
    let (y0, y1) = (a[1].min(b[1]), a[1].max(b[1]));
    let rx = rx.abs().min((x1 - x0) / 2.0);
    let ry = ry.abs().min((y1 - y0) / 2.0);
    if rx <= 0.0 || ry <= 0.0 {
        return vec![[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
    }
    let mut v = Vec::new();
    v.extend(arc_pts([x1 - rx, y0 + ry], rx, ry, 270.0, 360.0));
    v.extend(arc_pts([x1 - rx, y1 - ry], rx, ry, 0.0, 90.0));
    v.extend(arc_pts([x0 + rx, y1 - ry], rx, ry, 90.0, 180.0));
    v.extend(arc_pts([x0 + rx, y0 + ry], rx, ry, 180.0, 270.0));
    v
}

fn line_style(p: &Props) -> u8 {
    if p.has("LineStyleExt") { p.int("LineStyleExt") as u8 } else { p.int("LineStyle") as u8 }
}

/// Strip the overbar markers (`\` after a barred character) for plain display.
pub fn plain_overbar(s: &str) -> String {
    s.replace('\\', "")
}

pub struct Ctx<'a> {
    pub doc: &'a Document,
    pub recs: &'a [Rec],
    pub children: Vec<Vec<usize>>,
    pub scene: Scene,
    pub lib_mode: bool,
    pub part: u32,
    pub mode: u32,
    pub show_pin_dir: bool,
    /// Stored junctions without `Locked=T`: (record, location).
    pub stored_auto: Vec<(usize, P)>,
    /// Ports whose arrow shape depends on what connects to their ends (see `port_arrows`).
    pub port_shapes: Vec<PortShape>,
}

/// A port drawn as a placeholder: the prims to reshape once the sheet's connectivity is known.
pub struct PortShape {
    pub prims: Vec<usize>,
    pub loc: P,
    pub vertical: bool,
    pub width: f64,
    pub h: f64,
    pub io: i64,
}

pub struct Settings {
    pub show_pin_dir: bool,
}

pub fn build_sheet(doc: &Document, st: &Settings) -> Scene {
    let mut c = Ctx::new(doc, &doc.recs, false, 1, 0, st);
    c.scene.conn.seg_tol = crate::net::seg_tol(doc.sheet.int("Display_Unit"));
    let mut top: Vec<usize> = (1..doc.recs.len()).filter(|&i| doc.recs[i].owner == Some(0)).collect();
    top.sort_by_key(|&i| {
        let p = &doc.recs[i].p;
        let k = if p.has("IndexInSheet") { p.int("IndexInSheet") } else { -1 };
        (if k < 0 { i64::MAX / 2 } else { k }, i)
    });
    for i in top {
        c.top_level(i);
    }
    c.port_arrows();
    c.auto_junctions();
    c.finish()
}

pub fn build_lib(doc: &Document, comp: usize, part: u32, mode: u32, st: &Settings) -> Scene {
    let Some(lc) = doc.lib.get(comp) else { return Scene::default() };
    let mut c = Ctx::new(doc, &lc.recs, true, part, mode, st);
    c.component(0, lc.parts);
    c.finish()
}

impl<'a> Ctx<'a> {
    fn new(doc: &'a Document, recs: &'a [Rec], lib_mode: bool, part: u32, mode: u32, st: &Settings) -> Self {
        let mut children = vec![Vec::new(); recs.len()];
        for (i, r) in recs.iter().enumerate() {
            if let Some(o) = r.owner {
                if o < recs.len() && o != i {
                    children[o].push(i);
                }
            }
        }
        Ctx { doc, recs, children, scene: Scene::default(), lib_mode, part, mode, show_pin_dir: st.show_pin_dir, stored_auto: Vec::new(), port_shapes: Vec::new() }
    }

    fn finish(mut self) -> Scene {
        let mut bb = BB::EMPTY;
        for o in &mut self.scene.objs {
            o.bb = BB::EMPTY;
        }
        for p in &self.scene.prims {
            if p.bb.is_valid() {
                bb.union(&p.bb);
                if (p.obj as usize) < self.scene.objs.len() {
                    self.scene.objs[p.obj as usize].bb.union(&p.bb);
                }
                if (p.sub as usize) < self.scene.objs.len() {
                    self.scene.objs[p.sub as usize].bb.union(&p.bb);
                }
            }
        }
        self.scene.bb = if bb.is_valid() { Some(bb) } else { None };
        self.scene
    }

    /// Reshape every port's arrows from what connects to its two ends (§6.18.1): Bidirectional
    /// points at both ends; with one end connected Output points away from it, Input points at it
    /// and Unspecified is a plain box; unconnected ports point at the far end (horizontal) or the
    /// location end (vertical). Connections are found with the hot-spot rules of §8.1/§8.2.
    fn port_arrows(&mut self) {
        let conn = &self.scene.conn;
        let mut hot: Vec<P> = Vec::new();
        for (_, pts) in conn.wires.iter().chain(conn.buses.iter()) {
            hot.extend(pts.iter().copied());
        }
        hot.extend(conn.pins.iter().map(|x| x.1));
        hot.extend(conn.named.iter().filter(|x| x.3 != NamedKind::NetLabel).map(|x| x.1));
        hot.extend(conn.entries.iter().map(|x| x.1));
        let shapes = std::mem::take(&mut self.port_shapes);
        let tol = conn.seg_tol.max(crate::net::EXACT);
        let close = |h: &P, q: P| (h[0] - q[0]).abs() <= tol && (h[1] - q[1]).abs() <= tol;
        let near = |q: P, skip: Option<usize>, ports: &[(u32, P, P, String)]| {
            hot.iter().any(|h| close(h, q))
                || ports.iter().enumerate().any(|(k, x)| Some(k) != skip && [x.1, x.2].iter().any(|h| close(h, q)))
        };
        let mut fixes = Vec::new();
        for (k, ps) in shapes.iter().enumerate() {
            let b = if ps.vertical { [ps.loc[0], ps.loc[1] + ps.width] } else { [ps.loc[0] + ps.width, ps.loc[1]] };
            let (ca, cb) = (near(ps.loc, Some(k), &conn.ports), near(b, Some(k), &conn.ports));
            fixes.push((port_outline(ps.loc, ps.vertical, ps.width, ps.h, port_ends(ps.io, ps.vertical, ca, cb)), ps.prims.clone()));
        }
        for (pts, prims) in fixes {
            for i in prims {
                let pr = &mut self.scene.prims[i];
                match &mut pr.shape {
                    Shape::Fill { pts: p, .. } => *p = pts.clone(),
                    Shape::Line { pts: p, .. } => *p = pts.clone(),
                    _ => {}
                }
            }
        }
    }

    /// Regenerate automatic junctions by the junction rule of §8.3: at every connection point,
    /// count 1 per wire end vertex, 2 per middle vertex, 2 per wire segment passing through the
    /// point, and 1 per pin tip, power port, port end and sheet entry; three or more make a
    /// junction. Net labels do not count, buses get none, and a locked junction at the point
    /// suppresses it. Points closer than `net::TOL` are one point.
    fn auto_junctions(&mut self) {
        use crate::net::{cluster, in_seg, SegIndex, EXACT, TOL};
        // categories: 0 wire end, 1 middle vertex, 2 segment through, 3 pin tip, 4 net label,
        // 5 power port, 6 port end, 7 sheet entry. Net labels add nothing; a sheet entry counts where it
        // meets wire ends but not on a wire's interior (§8.3 consequence 5)
        const W: [u32; 8] = [1, 2, 2, 1, 0, 1, 1, 1];
        let conn = &self.scene.conn;
        let mut items: Vec<(P, usize)> = Vec::new();
        for (_, pts) in &conn.wires {
            let n = pts.len();
            for (j, &p) in pts.iter().enumerate() {
                items.push((p, if j == 0 || j + 1 == n { 0 } else { 1 }));
            }
        }
        let first_hot = items.len();
        for (_, p, _) in &conn.pins {
            items.push((*p, 3));
        }
        for (_, p, _, kind) in &conn.named {
            items.push((*p, if *kind == NamedKind::NetLabel { 4 } else { 5 }));
        }
        for (_, a, b, _) in &conn.ports {
            items.push((*a, 6));
            items.push((*b, 6));
        }
        for (_, p, _) in &conn.entries {
            items.push((*p, 7));
        }
        let pts: Vec<P> = items.iter().map(|x| x.0).collect();
        let reps = cluster(&pts, EXACT);
        // per group: counts and location (a hot spot's location wins over a wire vertex's)
        let mut groups: HashMap<usize, (P, [u16; 8])> = HashMap::new();
        for (i, &(p, c)) in items.iter().enumerate() {
            let g = groups.entry(reps[i]).or_insert((p, [0; 8]));
            if i >= first_hot && g.1[3..].iter().all(|&n| n == 0) {
                g.0 = p;
            }
            g.1[c] += 1;
        }
        let segs: Vec<(P, P)> = conn.wires.iter().flat_map(|(_, pts)| pts.windows(2).map(|w| (w[0], w[1]))).collect();
        let index = SegIndex::new(segs.iter().copied());
        let locked: Vec<P> = conn.junctions.iter().map(|x| x.1).collect();
        let mut out: Vec<(P, [u16; 8])> = Vec::new();
        let mut all: Vec<(P, [u16; 8])> = Vec::new();
        for (_, (p, mut c)) in groups {
            // a segment passes through the point when the point lies on its interior within seg_tol
            // (metric sheets) and more than seg_tol from its ends; other items only count when they
            // coincide exactly (§8.2 rule 5, §8.3)
            let tol = conn.seg_tol.max(EXACT);
            // a segment passing a point made only of net labels and sheet entries adds nothing: no
            // junction for an entry on a wire's interior, one where it meets wire ends (§8.3)
            if c[0] + c[1] + c[3] + c[5] + c[6] > 0 {
                c[2] = index.near(p).filter(|&si| in_seg(p, segs[si].0, segs[si].1, tol)).count() as u16;
            }
            let d: u32 = c.iter().zip(W).map(|(&n, w)| n as u32 * w).sum();
            // a point made only of segments and net labels is a plain crossing
            let own: u32 = c.iter().zip(W).enumerate().filter(|(k, _)| *k != 2).map(|(_, (&n, w))| n as u32 * w).sum();
            if d >= 3 && own > 0 && !locked.iter().any(|q| (p[0] - q[0]).abs() <= TOL && (p[1] - q[1]).abs() <= TOL) {
                out.push((p, c));
            }
            all.push((p, c));
        }
        out.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        let sig = |c: &[u16; 8]| {
            const N: [&str; 8] = ["e", "m", "s", "p", "n", "w", "o", "t"];
            c.iter().zip(N).filter(|(n, _)| **n > 0).map(|(n, l)| format!("{l}{n}")).collect::<String>()
        };
        // diagnostics only: stored automatic junctions are matched within one unit
        let near = |a: P, b: P| (a[0] - b[0]).abs() <= 1.0 && (a[1] - b[1]).abs() <= 1.0;
        let mut st = JunctionStats {
            locked: locked.len(),
            stored_auto: self.stored_auto.len(),
            computed: out.len(),
            matched: 0,
        };
        for &(_, p) in &self.stored_auto {
            if !out.iter().any(|(q, _)| near(p, *q)) {
                let s = all.iter().filter(|(q, _)| near(p, *q)).map(|(_, c)| sig(c)).collect::<Vec<_>>().join("+");
                let s = if s.is_empty() { "none".to_string() } else { s };
                self.scene.junction_debug.push(format!("missed:{s}@{:.2}/{:.2}", p[0], p[1]));
            }
        }
        let color = Color32::from_rgb(128, 0, 0);
        let mut used = vec![false; self.stored_auto.len()];
        for (p, c) in out {
            let hit = (0..self.stored_auto.len()).find(|&j| !used[j] && near(self.stored_auto[j].1, p));
            let rec = match hit {
                Some(j) => {
                    used[j] = true;
                    st.matched += 1;
                    self.scene.junction_debug.push(format!("ok:{}", sig(&c)));
                    self.stored_auto[j].0
                }
                None => {
                    let segd: Vec<String> = index
                        .near(p)
                        .filter(|&si| in_seg(p, segs[si].0, segs[si].1, 0.25))
                        .map(|si| crate::net::seg_debug(p, segs[si].0, segs[si].1))
                        .collect();
                    self.scene.junction_debug.push(format!("extra:{}@{:.2}/{:.2}[{}]", sig(&c), p[0], p[1], segd.join(";")));
                    NO_REC
                }
            };
            let o = self.new_obj(rec, "Junction", "(automatic)".into(), NONE);
            self.poly(o, NONE, arc_pts(p, 2.0, 2.0, 0.0, 360.0), Some(color), None, 0);
            self.scene.conn.junctions.push((o, p));
        }
        self.scene.junctions = st;
    }

    fn new_obj(&mut self, rec: usize, kind: &'static str, label: String, parent: u32) -> u32 {
        self.scene.objs.push(Obj { rec, kind, label, bb: BB::EMPTY, parent, net: NONE });
        (self.scene.objs.len() - 1) as u32
    }

    // ---------- primitive emitters ----------

    fn emit(&mut self, obj: u32, sub: u32, shape: Shape) {
        let bb = match &shape {
            Shape::Line { pts, w, .. } => BB::of(pts).grow(*w as f64 / 2.0),
            Shape::Fill { pts, .. } => BB::of(pts),
            Shape::Text { pos, text, font, orient, just, mirror, .. } => {
                text_bb(*pos, text, self.doc.font(*font).size, *orient, *just, *mirror)
            }
            Shape::TextBox { min, max, .. } => BB { min: *min, max: *max },
            Shape::Image { min, max, .. } => BB::of(&[*min, *max]),
        };
        self.scene.prims.push(Prim { shape, obj, sub, bb });
    }

    fn line(&mut self, o: u32, s: u32, pts: Vec<P>, w: f32, color: Color32) {
        if pts.len() >= 2 {
            self.emit(o, s, Shape::Line { pts, w, color, dash: 0, closed: false });
        }
    }

    fn poly(&mut self, o: u32, s: u32, pts: Vec<P>, fill: Option<Color32>, stroke: Option<(f32, Color32)>, dash: u8) {
        if pts.len() < 2 {
            return;
        }
        if let Some(f) = fill {
            if pts.len() >= 3 {
                self.emit(o, s, Shape::Fill { pts: pts.clone(), color: f });
            }
        }
        if let Some((w, c)) = stroke {
            self.emit(o, s, Shape::Line { pts, w, color: c, dash, closed: true });
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn text(&mut self, o: u32, s: u32, pos: P, text: String, font: i64, orient: i64, just: i64, color: Color32, mirror: bool, overbar: bool) {
        if text.is_empty() {
            return;
        }
        self.emit(
            o,
            s,
            Shape::Text { pos, text, font, orient: orient.rem_euclid(4) as u8, just: just.clamp(0, 8) as u8, color, mirror, overbar },
        );
    }

    fn fill_alpha(p: &Props) -> Option<Color32> {
        if !p.bool("IsSolid") {
            return None;
        }
        let c = p.color("AreaColor");
        Some(if p.bool("Transparent") { Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), 128) } else { c })
    }

    /// Graphic primitives shared by sheets, components and templates.
    fn graphic(&mut self, i: usize, o: u32, s: u32) -> bool {
        let p = &self.recs[i].p;
        let color = p.color("Color");
        let w = line_w(p.int("LineWidth"));
        let loc = [p.coord("Location.X"), p.coord("Location.Y")];
        let corner = [p.coord("Corner.X"), p.coord("Corner.Y")];
        match p.id() {
            3 => {
                let sym = p.int("Symbol");
                let sc = p.coord("ScaleFactor").max(1.0);
                let d = rot(p.int("Orientation"));
                let mut v = Vec::new();
                ieee_glyph(&mut v, sym, loc, d, sc, p.bool("Mirror"));
                for (pts, closed) in v {
                    self.emit(o, s, Shape::Line { pts, w, color, dash: 0, closed });
                }
            }
            4 | 226 => {
                let t = self.special(&p.str("Text"));
                let (u, f, or, j, m) = (p.has("URL"), p.int_or("FontID", 1), p.int("Orientation"), p.int("Justification"), p.bool("IsMirrored"));
                let _ = u;
                if !p.bool("IsHidden") {
                    self.text(o, s, loc, t, f, or, j, color, m, false);
                }
            }
            5 => {
                let pts = bezier_pts(&p.points());
                self.line(o, s, pts, w, color);
            }
            6 => {
                let pts = p.points();
                let dash = line_style(p);
                if pts.len() >= 2 {
                    let sz = p.int("LineShapeSize");
                    let (sh0, sh1) = (p.int("StartLineShape"), p.int("EndLineShape"));
                    let n = pts.len();
                    let (a, b, c2, d2) = (pts[1], pts[0], pts[n - 2], pts[n - 1]);
                    self.emit(o, s, Shape::Line { pts, w, color, dash, closed: false });
                    self.line_end(o, s, a, b, sh0, sz, w, color);
                    self.line_end(o, s, c2, d2, sh1, sz, w, color);
                }
            }
            7 => {
                let pts = p.points();
                self.poly(o, s, pts, Self::fill_alpha(p), Some((w, color)), 0);
            }
            8 => {
                let pts = arc_pts(loc, p.coord("Radius"), p.coord("SecondaryRadius"), 0.0, 360.0);
                self.poly(o, s, pts, Self::fill_alpha(p), Some((w, color)), 0);
            }
            9 => {
                let r = p.coord("Radius");
                let mut pts = arc_pts(loc, r, r, p.float("StartAngle"), p.float("EndAngle"));
                let full = pts.len() > 2 && (pts[0][0] - pts[pts.len() - 1][0]).abs() < 1e-6 && (pts[0][1] - pts[pts.len() - 1][1]).abs() < 1e-6;
                if !full {
                    pts.push(loc);
                }
                self.poly(o, s, pts, Self::fill_alpha(p), Some((w, color)), 0);
            }
            10 => {
                let pts = rrect_pts(loc, corner, p.coord("CornerXRadius"), p.coord("CornerYRadius"));
                self.poly(o, s, pts, Self::fill_alpha(p), Some((w, color)), 0);
            }
            11 | 12 => {
                let r = p.coord("Radius");
                let ry = if p.id() == 11 { p.coord("SecondaryRadius") } else { r };
                let pts = arc_pts(loc, r, ry, p.float("StartAngle"), p.float("EndAngle"));
                self.line(o, s, pts, w, color);
            }
            13 => {
                let dash = line_style(p);
                self.emit(o, s, Shape::Line { pts: vec![loc, corner], w, color, dash, closed: false });
            }
            14 => {
                let pts = vec![loc, [corner[0], loc[1]], corner, [loc[0], corner[1]]];
                let dash = line_style(p);
                self.poly(o, s, pts, Self::fill_alpha(p), Some((w, color)), dash);
            }
            28 | 209 => {
                let (min, max) = ([loc[0].min(corner[0]), loc[1].min(corner[1])], [loc[0].max(corner[0]), loc[1].max(corner[1])]);
                let note = p.id() == 209;
                let fill = if p.bool("IsSolid") || note { Some(p.color_or("AreaColor", if note { 9895935 } else { 16777215 })) } else { None };
                // note `LineWidth` is dropped on load (§6.209)
                let border = if note { Some((0.0, color)) } else if p.bool("ShowBorder") { Some((w, color)) } else { None };
                if note && p.bool("Collapsed") {
                    let a = [min[0], max[1] - 10.0];
                    let b = [min[0] + 10.0, max[1]];
                    let pts = vec![a, [b[0], a[1]], b, [a[0], b[1]]];
                    self.poly(o, s, pts, fill, Some((0.0, color)), 0);
                    return true;
                }
                let rect = vec![min, [max[0], min[1]], max, [min[0], max[1]]];
                if note {
                    // folded top-right corner
                    let f = 10.0f64.min((max[0] - min[0]) / 3.0).min((max[1] - min[1]) / 3.0);
                    let pts = vec![min, [max[0], min[1]], [max[0], max[1] - f], [max[0] - f, max[1]], [min[0], max[1]]];
                    self.poly(o, s, pts, fill, border, 0);
                    let fold = vec![[max[0] - f, max[1]], [max[0] - f, max[1] - f], [max[0], max[1] - f]];
                    self.poly(o, s, fold, None, Some((0.0, color)), 0);
                } else {
                    self.poly(o, s, rect, fill, border, 0);
                }
                let tc = if p.has("TextColor") { p.color("TextColor") } else { Color32::BLACK };
                // absent margin: text frame 5 raw units, note 5 (50 mil) (§10 step 11)
                let margin = if p.has("TextMargin") || p.has("TextMargin_Frac") {
                    p.coord("TextMargin")
                } else if note {
                    5.0
                } else {
                    0.00005
                };
                let txt = decode_tilde(&p.str("Text"));
                let txt = if note { txt } else { self.special(&txt) };
                self.emit(
                    o,
                    s,
                    Shape::TextBox {
                        min,
                        max,
                        text: txt,
                        font: p.int_or("FontID", 1),
                        color: tc,
                        align: p.int("Alignment") as u8,
                        wrap: p.bool("WordWrap"),
                        clip: p.bool("ClipToRect"),
                        margin,
                    },
                );
            }
            30 => {
                let (min, max) = ([loc[0].min(corner[0]), loc[1].min(corner[1])], [loc[0].max(corner[0]), loc[1].max(corner[1])]);
                let mut key = p.str("FileName").to_lowercase();
                let q = p.int("Orientation");
                if q != 0 {
                    let rk = format!("filename={}|orientation={} degrees", key, q * 90);
                    if self.doc.images.contains_key(&rk) {
                        key = rk;
                    }
                }
                self.emit(o, s, Shape::Image { min, max, key });
                if p.bool("IsSolid") {
                    let pts = vec![min, [max[0], min[1]], max, [min[0], max[1]]];
                    self.poly(o, s, pts, None, Some((w, color)), 0);
                }
            }
            _ => return false,
        }
        true
    }

    #[allow(clippy::too_many_arguments)]
    fn line_end(&mut self, o: u32, s: u32, from: P, at: P, shape: i64, size: i64, w: f32, color: Color32) {
        if shape == 0 {
            return;
        }
        let dx = at[0] - from[0];
        let dy = at[1] - from[1];
        let l = (dx * dx + dy * dy).sqrt();
        if l < 1e-9 {
            return;
        }
        let d = [dx / l, dy / l];
        let k = [2.0, 3.0, 5.0, 7.0][size.clamp(0, 3) as usize] + w as f64;
        // local: y along d toward the end point
        match shape {
            1 | 2 => {
                let pts = vec![local(at, d, -k / 2.0, -k), at, local(at, d, k / 2.0, -k)];
                if shape == 2 {
                    self.poly(o, s, pts, Some(color), Some((0.0, color)), 0);
                } else {
                    self.line(o, s, pts, w, color);
                }
            }
            3 | 4 => {
                let pts = vec![local(at, d, -k / 2.0, 0.0), local(at, d, 0.0, -k), local(at, d, k / 2.0, 0.0)];
                if shape == 4 {
                    self.poly(o, s, pts, Some(color), Some((0.0, color)), 0);
                } else {
                    self.line(o, s, pts, w, color);
                }
            }
            5 => {
                let pts = arc_pts(at, k / 2.0, k / 2.0, 0.0, 360.0);
                self.poly(o, s, pts, Some(color), Some((0.0, color)), 0);
            }
            6 => {
                let h = k / 2.0;
                let pts = vec![local(at, d, -h, -h), local(at, d, h, -h), local(at, d, h, h), local(at, d, -h, h)];
                self.poly(o, s, pts, Some(color), Some((0.0, color)), 0);
            }
            _ => {}
        }
    }

    /// Special strings (`=Title`, `=CurrentDate` …) of labels and text frames (§6.41). Names
    /// are case-insensitive, a value that is itself a special string is resolved again
    /// (`Title` = `=documentname`), and `'text'` + name expressions are joined.
    fn special(&self, t: &str) -> String {
        self.special_depth(t, 0)
    }

    fn special_depth(&self, t: &str, depth: u32) -> String {
        let Some(expr) = t.strip_prefix('=') else { return t.to_string() };
        if depth > 8 {
            return t.to_string();
        }
        let mut out = String::new();
        for part in split_expr(expr) {
            let part = part.trim();
            if part.len() >= 2 && part.starts_with('\'') && part.ends_with('\'') {
                out.push_str(&part[1..part.len() - 1]);
                continue;
            }
            let ln = part.to_lowercase();
            match self.doc.params.get(&ln) {
                Some(v) if v.starts_with('=') => out.push_str(&self.special_depth(v, depth + 1)),
                Some(v) if v != "*" && !v.is_empty() => out.push_str(v),
                _ => match ln.as_str() {
                    "documentname" => out.push_str(&self.doc.name),
                    "documentfullpathandname" => out.push_str(&self.doc.path.display().to_string()),
                    "currentdate" | "date" => out.push_str(&today()),
                    "sheetnumber" | "sheettotal" => out.push('1'),
                    "variantname" => out.push_str("[No Variations]"),
                    _ if self.doc.params.contains_key(&ln) => out.push('*'),
                    _ => return t.to_string(),
                },
            }
        }
        out
    }

    // ---------- sheet objects ----------

    fn top_level(&mut self, i: usize) {
        let r = &self.recs[i];
        if r.skip {
            return;
        }
        let p = &r.p;
        let id = p.id();
        let color = p.color("Color");
        let loc = [p.coord("Location.X"), p.coord("Location.Y")];
        let kind: &'static str = kind_name(id, p);
        match id {
            1 => {
                let parts = (p.int_or("PartCount", 2) - 1).max(1) as u32;
                self.component(i, parts);
            }
            2 => {
                // a pin owned by the sheet itself (§5.2: any owner/child combination): draw it alone
                let sf = self.doc.system_font();
                self.pin(i, NONE, false, sf);
            }
            39 => {
                let o = self.new_obj(i, "Template", p.str("FileName"), NONE);
                for c in self.children[i].clone() {
                    if !self.recs[c].skip {
                        if !self.graphic(c, o, NONE) && self.recs[c].id() == 27 {
                            let w = line_w(self.recs[c].p.int("LineWidth"));
                            let col = self.recs[c].p.color("Color");
                            let pts = self.recs[c].p.points();
                            self.line(o, NONE, pts, w, col);
                        }
                    }
                }
            }
            27 | 26 | 218 => {
                let pts = p.points();
                let lw = p.int("LineWidth");
                let w = match id {
                    27 => line_w(lw).max(0.0),
                    26 => [2.0, 3.0, 5.0, 7.0][lw.clamp(0, 3) as usize],
                    _ => [2.0, 4.0, 6.0, 8.0][lw.clamp(0, 3) as usize],
                };
                let o = self.new_obj(i, kind, String::new(), NONE);
                match id {
                    27 => self.scene.conn.wires.push((o, crate::net::clean_wire(&pts))),
                    26 => self.scene.conn.buses.push((o, crate::net::clean_wire(&pts))),
                    _ => {}
                }
                self.line(o, NONE, pts, w, color);
            }
            37 => {
                let o = self.new_obj(i, kind, String::new(), NONE);
                let c = [p.coord("Corner.X"), p.coord("Corner.Y")];
                self.line(o, NONE, vec![loc, c], [1.0, 1.0, 3.0, 5.0][p.int("LineWidth").clamp(0, 3) as usize], color);
            }
            29 => {
                if !p.bool("Locked") {
                    // a junction without `Locked=T` is automatic: dropped on load and regenerated
                    // by the junction rule (§6.29, §8.3)
                    self.stored_auto.push((i, loc));
                    return;
                }
                let o = self.new_obj(i, kind, String::new(), NONE);
                let r = [2.0, 2.5, 3.5, 5.0][p.int("Size").clamp(0, 3) as usize];
                let pts = arc_pts(loc, r, r, 0.0, 360.0);
                self.poly(o, NONE, pts, Some(color), None, 0);
                self.scene.conn.junctions.push((o, loc));
            }
            25 => {
                let t = p.str("Text");
                let o = self.new_obj(i, kind, plain_overbar(&t), NONE);
                self.text(o, NONE, loc, t.clone(), p.int_or("FontID", 1), p.int("Orientation"), p.int("Justification"), color, p.bool("IsMirrored"), true);
                self.scene.conn.named.push((o, loc, t, NamedKind::NetLabel));
            }
            17 => self.power_port(i),
            18 => self.port(i),
            22 => {
                let o = self.new_obj(i, kind, String::new(), NONE);
                let d = rot(p.int("Orientation"));
                // text enum, by name or by index 0-4 (§6.22, §10 step 6); absent = Thin Cross
                let sym = match p.str("Symbol").trim().to_lowercase().as_str() {
                    "1" => "thick cross".to_string(),
                    "2" => "small cross".to_string(),
                    "3" => "checkbox".to_string(),
                    "4" => "triangle".to_string(),
                    s => s.to_string(),
                };
                let col = if p.bool_or("IsActive", true) { color } else { Color32::GRAY };
                let k = if sym.contains("small") { 2.5 } else { 4.0 };
                let w = if sym.contains("thick") { 1.5 } else { 0.0 };
                if sym.contains("checkbox") {
                    let pts = vec![local(loc, d, -3.0, -3.0), local(loc, d, 3.0, -3.0), local(loc, d, 3.0, 3.0), local(loc, d, -3.0, 3.0)];
                    self.poly(o, NONE, pts, None, Some((0.0, col)), 0);
                    self.line(o, NONE, vec![local(loc, d, -2.0, 0.0), local(loc, d, -0.5, -1.5), local(loc, d, 2.0, 2.0)], 0.0, col);
                } else if sym.contains("triangle") {
                    let pts = vec![loc, local(loc, d, -3.0, 5.0), local(loc, d, 3.0, 5.0)];
                    self.poly(o, NONE, pts, None, Some((0.0, col)), 0);
                } else {
                    self.line(o, NONE, vec![[loc[0] - k, loc[1] - k], [loc[0] + k, loc[1] + k]], w, col);
                    self.line(o, NONE, vec![[loc[0] - k, loc[1] + k], [loc[0] + k, loc[1] - k]], w, col);
                }
            }
            23 => {
                let o = self.new_obj(i, kind, String::new(), NONE);
                let pts = arc_pts(loc, 3.0, 3.0, 0.0, 360.0);
                self.poly(o, NONE, pts, None, Some((1.0, color)), 0);
            }
            41 => {
                if !p.bool("IsHidden") {
                    let o = self.new_obj(i, "Parameter", p.str("Name"), NONE);
                    let t = param_text(p, None);
                    self.text(o, NONE, loc, t, p.int_or("FontID", 1), p.int("Orientation"), p.int("Justification"), color, p.bool("IsMirrored"), false);
                }
            }
            43 | 210 => {
                // Altium draws a parameter set as a pole from the hot spot to a circle
                // holding an "i", with the name beyond the circle (Large style only).
                let name = p.str("Name");
                let o = self.new_obj(i, kind, name.clone(), NONE);
                let d = rot(p.int("Orientation"));
                let tiny = p.int("Style") == 1;
                let (pole, r) = if tiny { (3.0, 1.2) } else { (5.0, 2.0) };
                let w = if tiny { 0.0 } else { 0.3 };
                self.line(o, NONE, vec![loc, local(loc, d, 0.0, pole)], w, color);
                let c = local(loc, d, 0.0, pole + r);
                self.poly(o, NONE, arc_pts(c, r, r, 0.0, 360.0), None, Some((w, color)), 0);
                // the "i", always upright: a dot over a short stem
                let k = r / 2.0;
                self.line(o, NONE, vec![[c[0], c[1] - 1.1 * k], [c[0], c[1] + 0.25 * k]], w, color);
                self.poly(o, NONE, arc_pts([c[0], c[1] + 0.8 * k], 0.22 * k, 0.22 * k, 0.0, 360.0), Some(color), None, 0);
                if !tiny && !name.is_empty() {
                    let tp = local(loc, d, 0.0, pole + 2.0 * r + 1.0);
                    // justification by pole direction: up -> bottom centre, down -> top centre,
                    // right -> centre left, left -> centre right
                    let just = match p.int("Orientation").rem_euclid(4) { 0 => 3, 1 => 1, 2 => 5, _ => 7 };
                    self.text(o, NONE, tp, name, self.doc.system_font(), 0, just, color, false, false);
                }
                for c in self.children[i].clone() {
                    let cp = &self.recs[c].p;
                    if cp.id() == 41 && !cp.bool("IsHidden") {
                        let t = param_text(cp, None);
                        let l = [cp.coord("Location.X"), cp.coord("Location.Y")];
                        self.text(o, NONE, l, t, cp.int_or("FontID", 1), cp.int("Orientation"), cp.int("Justification"), cp.color("Color"), false, false);
                    }
                }
            }
            211 => {
                let o = self.new_obj(i, kind, String::new(), NONE);
                let c = [p.coord("Corner.X"), p.coord("Corner.Y")];
                let a = p.color("AreaColor");
                if p.bool("Collapsed") {
                    let pts = vec![[loc[0], c[1]], [loc[0] + 10.0, c[1]], [loc[0], c[1] - 10.0]];
                    self.poly(o, NONE, pts, Some(a), Some((0.0, color)), 0);
                } else {
                    let pts = vec![loc, [c[0], loc[1]], c, [loc[0], c[1]]];
                    self.poly(o, NONE, pts, Some(Color32::from_rgba_unmultiplied(a.r(), a.g(), a.b(), 110)), Some((line_w(p.int("LineWidth")), color)), 0);
                }
            }
            225 => {
                let o = self.new_obj(i, kind, String::new(), NONE);
                let pts = p.points();
                if p.bool("Collapsed") {
                    let a = [loc[0], p.coord("Corner.Y")];
                    let pts = vec![a, [a[0] + 10.0, a[1]], [a[0], a[1] - 10.0]];
                    self.poly(o, NONE, pts, None, Some((0.0, color)), 0);
                } else {
                    let dash = line_style(p).max(1);
                    self.poly(o, NONE, pts, None, Some((line_w(p.int("LineWidth")), color)), dash);
                }
            }
            15 | 220 => self.sheet_symbol(i),
            215 => self.harness_connector(i),
            32 | 33 | 34 | 217 | 222 | 223 => {
                // label-like records normally owned by a sheet symbol, component or harness
                // connector, here stored free-standing: drawn as labels (§5.2: any owner/child
                // combination; label keys as §6.4)
                if !p.bool("IsHidden") {
                    let t = p.str("Text");
                    let o = self.new_obj(i, kind, t.clone(), NONE);
                    self.text(o, NONE, loc, t, p.int_or("FontID", 1), p.int("Orientation"), p.int("Justification"), color, p.bool("IsMirrored"), false);
                }
            }
            _ => {
                let o = self.new_obj(i, kind, String::new(), NONE);
                if !self.graphic(i, o, NONE) {
                    self.scene.objs.pop();
                }
            }
        }
    }

    fn power_port(&mut self, i: usize) {
        let p = &self.recs[i].p;
        let color = p.color("Color");
        let hot = [p.coord("Location.X"), p.coord("Location.Y")];
        let q = p.int("Orientation");
        let d = rot(q);
        let style = p.int("Style");
        let text = p.str("Text");
        let cross = p.bool("IsCrossSheetConnector");
        // old files: `GNDBUS[..]` / `VCCBUS[..]` are shown as GND / VCC (§6.17, R); the net keeps the stored name
        let up = text.to_ascii_uppercase();
        let shown = if up.starts_with("GNDBUS") { "GND".to_string() } else if up.starts_with("VCCBUS") { "VCC".to_string() } else { text.clone() };
        let o = self.new_obj(i, if cross { "Off Sheet Connector" } else { "Power Port" }, plain_overbar(&text), NONE);
        let l = |x: f64, y: f64| local(hot, d, x, y);
        let mut lines: Vec<Vec<P>> = Vec::new();
        let mut fills: Vec<Vec<P>> = Vec::new();
        let top;
        if cross {
            lines.push(vec![l(-4.0, 0.0), l(0.0, 4.0), l(4.0, 0.0)]);
            lines.push(vec![l(-4.0, 4.0), l(0.0, 8.0), l(4.0, 4.0)]);
            top = 9.0;
        } else {
            match style {
                0 => {
                    lines.push(vec![l(0.0, 0.0), l(0.0, 5.0)]);
                    let mut c = arc_pts(l(0.0, 7.5), 2.5, 2.5, 0.0, 360.0);
                    c.push(c[0]);
                    lines.push(c);
                    top = 10.0;
                }
                1 => {
                    lines.push(vec![l(0.0, 0.0), l(0.0, 6.0)]);
                    lines.push(vec![l(-3.0, 6.0), l(0.0, 10.0), l(3.0, 6.0), l(-3.0, 6.0)]);
                    top = 10.0;
                }
                3 => {
                    lines.push(vec![l(0.0, 0.0), l(0.0, 6.0)]);
                    let mut w = Vec::new();
                    for k in 0..=24 {
                        let t = k as f64 / 24.0;
                        w.push(l(-6.0 + 12.0 * t, 8.0 + 2.0 * (t * std::f64::consts::TAU).sin()));
                    }
                    lines.push(w);
                    top = 10.0;
                }
                4 => {
                    lines.push(vec![l(0.0, 0.0), l(0.0, 10.0)]);
                    lines.push(vec![l(-10.0, 10.0), l(10.0, 10.0)]);
                    lines.push(vec![l(-7.0, 13.0), l(7.0, 13.0)]);
                    lines.push(vec![l(-4.0, 16.0), l(4.0, 16.0)]);
                    lines.push(vec![l(-1.0, 19.0), l(1.0, 19.0)]);
                    top = 19.0;
                }
                5 => {
                    lines.push(vec![l(0.0, 0.0), l(0.0, 10.0)]);
                    lines.push(vec![l(-10.0, 10.0), l(10.0, 10.0), l(0.0, 20.0), l(-10.0, 10.0)]);
                    top = 20.0;
                }
                6 | 9 => {
                    lines.push(vec![l(0.0, 0.0), l(0.0, 10.0)]);
                    lines.push(vec![l(-10.0, 10.0), l(10.0, 10.0)]);
                    for x in [-10.0, 0.0, 10.0] {
                        lines.push(vec![l(x, 10.0), l(x - 5.0, 16.0)]);
                    }
                    top = 16.0;
                }
                7 => {
                    lines.push(vec![l(0.0, 0.0), l(0.0, 6.0)]);
                    fills.push(vec![l(-3.0, 6.0), l(0.0, 12.0), l(3.0, 6.0)]);
                    top = 12.0;
                }
                8 => {
                    lines.push(vec![l(0.0, 0.0), l(0.0, 10.0)]);
                    lines.push(vec![l(-10.0, 10.0), l(10.0, 10.0)]);
                    lines.push(vec![l(-6.0, 14.0), l(6.0, 14.0)]);
                    top = 14.0;
                }
                _ => {
                    lines.push(vec![l(0.0, 0.0), l(0.0, 10.0)]);
                    lines.push(vec![l(-10.0, 10.0), l(10.0, 10.0)]);
                    top = 10.0;
                }
            }
        }
        for pts in lines {
            self.line(o, NONE, pts, 1.0, color);
        }
        for pts in fills {
            self.poly(o, NONE, pts, Some(color), None, 0);
        }
        if p.bool_or("ShowNetName", true) && !text.is_empty() {
            let tp = l(0.0, top + 2.0);
            let just = match q.rem_euclid(4) {
                0 => 3,
                1 => 1,
                2 => 5,
                _ => 7,
            };
            self.text(o, NONE, tp, shown, p.int_or("FontID", 1), 0, just, color, false, true);
        }
        self.scene.conn.named.push((o, hot, text, if cross { NamedKind::OffSheet } else { NamedKind::Power }));
    }

    fn port(&mut self, i: usize) {
        let p = &self.recs[i].p;
        let loc = [p.coord("Location.X"), p.coord("Location.Y")];
        let width = p.coord("Width");
        let mut height = p.coord("Height");
        if height <= 0.0 {
            height = 10.0;
        }
        let h = height / 2.0;
        let style = p.int("Style");
        let io = p.int("IOType");
        let vertical = (4..=7).contains(&style);
        let name = p.str("Name");
        let o = self.new_obj(i, "Port", plain_overbar(&name), NONE);
        // The arrow shape follows `IOType` and what connects to the port's ends (§6.18.1)
        // with "Port Direction" on (see `port_arrows`); here an unconnected shape, fixed later.
        let d = if vertical { [0.0, 1.0] } else { [1.0, 0.0] };
        // local: y along d, x perpendicular (right of d)
        let l = |x: f64, y: f64| local(loc, d, x, y);
        let tip = h.min(width / 2.0);
        let pts = port_outline(loc, vertical, width, h, port_ends(io, vertical, false, false));
        let bw = line_w(p.int("BorderWidth"));
        let first = self.scene.prims.len();
        self.poly(o, NONE, pts, Some(p.color("AreaColor")), Some((bw, p.color("Color"))), 0);
        let prims = (first..self.scene.prims.len()).collect();
        self.port_shapes.push(PortShape { prims, loc, vertical, width, h, io });
        if !p.bool("PortNameIsHidden") && !name.is_empty() {
            // ASCII files may spell it `ALIGMENT` (§6.18)
            let align = if p.has("Alignment") { p.int("Alignment") } else { p.int("Aligment") };
            // §6.18.1: Alignment 1/2 put the name 10 units (100 mil) from the end, pointed or not;
            // on a vertical port the text reads upwards and Alignment 1 is the top end.
            let left = if vertical { align == 2 } else { align == 1 };
            let right = if vertical { align == 1 } else { align == 2 };
            let (y, just) = if left {
                (10.0f64.min(width / 2.0), 3)
            } else if right {
                ((width - 10.0).max(width / 2.0), 5)
            } else {
                (width / 2.0, 4)
            };
            let _ = tip;
            let tp = l(0.0, y);
            self.text(o, NONE, tp, name.clone(), p.int_or("FontID", 1), if vertical { 1 } else { 0 }, just, p.color("TextColor"), false, true);
        }
        self.scene.conn.ports.push((o, loc, l(0.0, width), name));
    }

    fn sheet_symbol(&mut self, i: usize) {
        let p = &self.recs[i].p;
        let loc = [p.coord("Location.X"), p.coord("Location.Y")];
        let (w, h) = (p.coord("XSize"), p.coord("YSize"));
        let mut name = String::new();
        for &c in &self.children[i] {
            if matches!(self.recs[c].id(), 32 | 222) {
                name = self.recs[c].p.str("Text");
            }
        }
        let o = self.new_obj(i, if p.id() == 15 { "Sheet Symbol" } else { "Code Symbol" }, name, NONE);
        let pts = vec![[loc[0], loc[1] - h], [loc[0] + w, loc[1] - h], [loc[0] + w, loc[1]], loc];
        let fill = if p.bool_or("IsSolid", true) { Some(p.color("AreaColor")) } else { None };
        self.poly(o, NONE, pts, fill, Some((line_w(p.int("LineWidth")), p.color("Color"))), 0);
        for c in self.children[i].clone() {
            if self.recs[c].skip {
                continue;
            }
            let cp = &self.recs[c].p;
            match cp.id() {
                16 | 221 => self.sheet_entry(c, loc, w, h, o, false),
                32 | 33 | 222 | 223 | 41 => {
                    if !cp.bool("IsHidden") {
                        let l = [cp.coord("Location.X"), cp.coord("Location.Y")];
                        let t = if cp.id() == 41 { param_text(cp, None) } else { cp.str("Text") };
                        let s = self.new_obj(c, kind_name(cp.id(), cp), t.clone(), o);
                        self.text(o, s, l, t, cp.int_or("FontID", 1), cp.int("Orientation"), cp.int("Justification"), cp.color("Color"), cp.bool("IsMirrored"), false);
                    }
                }
                _ => {}
            }
        }
    }

    fn sheet_entry(&mut self, c: usize, sloc: P, w: f64, h: f64, o: u32, harness: bool) {
        let cp = &self.recs[c].p;
        let side = cp.int("Side");
        let dist = cp.int("DistanceFromTop") as f64 * 10.0 + cp.int("DistanceFromTop_Frac1") as f64 / 100000.0;
        let (pt, inward): (P, P) = match side {
            1 => ([sloc[0] + w, sloc[1] - dist], [-1.0, 0.0]),
            2 => ([sloc[0] + dist, sloc[1]], [0.0, -1.0]),
            3 => ([sloc[0] + dist, sloc[1] - h], [0.0, 1.0]),
            _ => ([sloc[0], sloc[1] - dist], [1.0, 0.0]),
        };
        let name = cp.str("Name");
        let s = self.new_obj(c, if harness { "Harness Entry" } else { "Sheet Entry" }, plain_overbar(&name), o);
        let col = cp.color("Color");
        let tc = cp.color_or("TextColor", cp.int("Color"));
        let font = cp.int_or("TextFontID", cp.int_or("FontID", 1));
        let vertical = side >= 2;
        let tp;
        if harness {
            let tri = vec![add(pt, [inward[1] * 2.0, -inward[0] * 2.0]), add(pt, mul(inward, 3.0)), add(pt, [-inward[1] * 2.0, inward[0] * 2.0])];
            self.poly(o, s, tri, Some(col), None, 0);
            tp = add(pt, mul(inward, 5.0));
        } else {
            let len = 10.0;
            let hh = 3.5;
            let l = |x: f64, y: f64| local(pt, inward, x, y);
            let io = cp.int("IOType");
            // pointed outward (toward the edge) / inward; sheet-entry `Style` is dropped on load,
            // so the shape follows `IOType` only (§6.16, §9.4)
            let (out_pt, in_pt) = match io {
                1 => (true, false),
                2 => (false, true),
                3 => (true, true),
                _ => (false, false),
            };
            let mut pts = Vec::new();
            if out_pt {
                pts.push(l(0.0, 0.0));
                pts.push(l(hh, hh));
            } else {
                pts.push(l(hh, 0.0));
            }
            if in_pt {
                pts.push(l(hh, len - hh));
                pts.push(l(0.0, len));
                pts.push(l(-hh, len - hh));
            } else {
                pts.push(l(hh, len));
                pts.push(l(-hh, len));
            }
            if out_pt {
                pts.push(l(-hh, hh));
            } else {
                pts.push(l(-hh, 0.0));
            }
            self.poly(o, s, pts, Some(cp.color("AreaColor")), Some((0.0, col)), 0);
            tp = l(0.0, len + 2.0);
        }
        let just = match side {
            1 => 5,
            2 => 5,
            3 => 3,
            _ => 3,
        };
        let orient = if vertical { 1 } else { 0 };
        self.text(o, s, tp, name.clone(), font, orient, just, tc, false, true);
        self.scene.conn.entries.push((s, pt, name));
    }

    fn harness_connector(&mut self, i: usize) {
        let p = &self.recs[i].p;
        let loc = [p.coord("Location.X"), p.coord("Location.Y")];
        let (w, h) = (p.coord("XSize"), p.coord("YSize"));
        let o = self.new_obj(i, "Harness Connector", String::new(), NONE);
        let b = 3.0f64.min(w / 4.0).min(h / 4.0);
        let (x0, y0, x1, y1) = (loc[0], loc[1] - h, loc[0] + w, loc[1]);
        let pts = vec![[x0 + b, y0], [x1 - b, y0], [x1, y0 + b], [x1, y1 - b], [x1 - b, y1], [x0 + b, y1], [x0, y1 - b], [x0, y0 + b]];
        self.poly(o, NONE, pts, Some(p.color("AreaColor")), Some((line_w(p.int("LineWidth")), p.color("Color"))), 0);
        // bundle line
        let side = p.int("HarnessConnectorSide");
        let pos = p.coord("PrimaryConnectionPosition");
        let (a, bpt) = match side {
            0 => ([x0, y1 - pos], [x0 - 5.0, y1 - pos]),
            2 => ([x0 + pos, y1], [x0 + pos, y1 + 5.0]),
            3 => ([x0 + pos, y0], [x0 + pos, y0 - 5.0]),
            _ => ([x1, y1 - pos], [x1 + 5.0, y1 - pos]),
        };
        self.line(o, NONE, vec![a, bpt], 2.0, p.color("Color"));
        for c in self.children[i].clone() {
            if self.recs[c].skip {
                continue;
            }
            let cp = &self.recs[c].p;
            match cp.id() {
                216 => self.sheet_entry(c, loc, w, h, o, true),
                217 => {
                    if !cp.bool("IsHidden") {
                        let l = [cp.coord("Location.X"), cp.coord("Location.Y")];
                        let t = cp.str("Text");
                        let s = self.new_obj(c, "Harness Type", t.clone(), o);
                        self.text(o, s, l, t, cp.int_or("FontID", 1), cp.int("Orientation"), cp.int("Justification"), cp.color("Color"), false, false);
                    }
                }
                _ => {}
            }
        }
    }

    // ---------- components ----------

    fn component(&mut self, i: usize, parts: u32) {
        let p = &self.recs[i].p;
        let (cur, disp) = if self.lib_mode {
            (self.part as i64, self.mode as i64)
        } else {
            (p.int_or("CurrentPartId", 1), p.int("DisplayMode"))
        };
        let show_hidden = p.bool("ShowHiddenPins");
        // parameter map for `=Name` indirection
        let mut params: HashMap<String, String> = HashMap::new();
        let mut designator = String::new();
        for &c in &self.children[i] {
            if self.recs[c].skip {
                continue;
            }
            let cp = &self.recs[c].p;
            match cp.id() {
                41 => {
                    params.insert(cp.str("Name").to_lowercase(), cp.str("Text"));
                }
                34 => designator = cp.str("Text"),
                _ => {}
            }
        }
        let suffix = if parts > 1 { part_suffix(cur) } else { String::new() };
        let full_des = format!("{designator}{suffix}");
        let comment = params.get("comment").map(|c| resolve_param(c, &params)).unwrap_or_default();
        let comp_obj = if self.lib_mode {
            NONE
        } else {
            let lab = format!("{full_des}  {}", if comment.is_empty() { p.str("LibReference") } else { comment.clone() });
            self.new_obj(i, "Component", lab, NONE)
        };
        let sysfont = self.doc.system_font();
        for c in self.children[i].clone() {
            let r = &self.recs[c];
            if r.skip {
                continue;
            }
            let cp = &r.p;
            let id = cp.id();
            let opid = cp.int("OwnerPartId");
            let mode = cp.int("OwnerPartDisplayMode");
            let active = (opid <= 0 || opid == cur) && mode == disp;
            match id {
                2 => {
                    if !active {
                        continue;
                    }
                    self.pin(c, comp_obj, show_hidden, sysfont);
                }
                34 => {
                    if cp.bool("IsHidden") {
                        continue;
                    }
                    let l = [cp.coord("Location.X"), cp.coord("Location.Y")];
                    let (o, s) = self.child_obj(c, "Designator", full_des.clone(), comp_obj);
                    self.text(o, s, l, full_des.clone(), cp.int_or("FontID", 1), cp.int("Orientation"), cp.int("Justification"), cp.color("Color"), cp.bool("IsMirrored"), false);
                }
                41 => {
                    if cp.bool("IsHidden") {
                        continue;
                    }
                    let l = [cp.coord("Location.X"), cp.coord("Location.Y")];
                    let t = param_text(cp, Some(&params));
                    let name = cp.str("Name");
                    let (o, s) = self.child_obj(c, if name.eq_ignore_ascii_case("comment") { "Comment" } else { "Parameter" }, name, comp_obj);
                    self.text(o, s, l, t, cp.int_or("FontID", 1), cp.int("Orientation"), cp.int("Justification"), cp.color("Color"), cp.bool("IsMirrored"), false);
                }
                44..=48 => {}
                _ => {
                    if !active {
                        continue;
                    }
                    let (o, s) = self.child_obj(c, kind_name(id, cp), String::new(), comp_obj);
                    let s2 = if self.lib_mode { NONE } else { s };
                    if !self.graphic(c, o, s2) && self.lib_mode {
                        self.scene.objs.pop();
                    }
                }
            }
        }
    }

    /// In a library each child is its own object; on a sheet it is a sub-object of the component.
    fn child_obj(&mut self, c: usize, kind: &'static str, label: String, comp: u32) -> (u32, u32) {
        if self.lib_mode {
            (self.new_obj(c, kind, label, NONE), NONE)
        } else {
            let s = self.new_obj(c, kind, label, comp);
            (comp, s)
        }
    }

    fn pin(&mut self, c: usize, comp: u32, show_hidden: bool, sysfont: i64) {
        let p = &self.recs[c].p;
        let cong = p.int("PinConglomerate");
        let hidden = cong & 0x04 != 0;
        let name = p.str("Name");
        let des = p.str("Designator");
        let loc = [p.coord("Location.X"), p.coord("Location.Y")];
        let len = p.coord("PinLength");
        let d = rot(cong & 3);
        let tip = add(loc, mul(d, len));
        let hidden_net = if hidden {
            self.children[c]
                .iter()
                .find(|&&k| self.recs[k].id() == 41 && self.recs[k].p.str("Name").eq_ignore_ascii_case("HiddenNetName"))
                .map(|&k| self.recs[k].p.str("Text"))
        } else {
            None
        };
        let label = if name.is_empty() || name == des { des.clone() } else { format!("{des} ({})", plain_overbar(&name)) };
        let (o, s) = self.child_obj(c, "Pin", label, comp);
        let pin_ref = if s == NONE { o } else { s };
        self.scene.conn.pins.push((pin_ref, tip, hidden_net));
        if hidden && !show_hidden {
            return;
        }
        let color = p.color("Color");
        let inner = [p.int("SymBol_Inner"), p.int("SymBol_InnerEdge")];
        let outer_edge = p.int("SymBol_OuterEdge");
        let outer = p.int("SymBol_Outer");
        let sw = line_w(p.int("SymBol_LineWidth"));
        // pin line (shortened by a negation dot)
        let dot = outer_edge == 1;
        let start = if dot { add(loc, mul(d, 6.0)) } else { loc };
        self.line(o, s, vec![start, tip], 1.0, color);
        let back = mul(d, -1.0);
        let l_out = |x: f64, y: f64| local(loc, d, x, y); // y along pin outward
        if dot {
            let mut cpts = arc_pts(add(loc, mul(d, 3.0)), 3.0, 3.0, 0.0, 360.0);
            cpts.push(cpts[0]);
            self.line(o, s, cpts, sw, color);
        }
        // "below" side of a horizontal pin: x of the local frame points to the right of d
        let below = if d[0] > 0.0 { 1.0 } else { -1.0 };
        match outer_edge {
            4 => self.line(o, s, vec![loc, l_out(below * 3.0, 0.0), l_out(0.0, 6.0)], sw, color),
            17 => self.line(o, s, vec![l_out(below * 3.0, 0.0), l_out(0.0, 6.0)], sw, color),
            _ => {}
        }
        let mut name_margin: f64 = 5.0;
        for sym in inner {
            if sym == 3 {
                // clock: triangle inside the body edge
                let pts = vec![local(loc, back, -3.0, 0.0), local(loc, back, 0.0, 4.0), local(loc, back, 3.0, 0.0)];
                self.line(o, s, pts, sw, color);
                name_margin = name_margin.max(6.0);
            } else if sym != 0 {
                let mut v = Vec::new();
                ieee_glyph(&mut v, sym, add(loc, mul(back, 8.0)), back, 5.0, false);
                for (pts, closed) in v {
                    self.emit(o, s, Shape::Line { pts, w: sw, color, dash: 0, closed });
                }
                name_margin = name_margin.max(13.0);
            }
        }
        if outer != 0 {
            let mut v = Vec::new();
            ieee_glyph(&mut v, outer, add(loc, mul(d, if dot { 10.0 } else { 6.0 })), d, 4.0, false);
            for (pts, closed) in v {
                self.emit(o, s, Shape::Line { pts, w: sw, color, dash: 0, closed });
            }
        }
        // pin direction marker by electrical type
        if self.show_pin_dir {
            let e = p.int("Electrical");
            let a = add(loc, mul(d, 1.5));
            let b = add(loc, mul(d, 5.5));
            let tri = |from: P, to: P| -> Vec<P> {
                let dd = [to[0] - from[0], to[1] - from[1]];
                let l = (dd[0] * dd[0] + dd[1] * dd[1]).sqrt();
                let u = [dd[0] / l, dd[1] / l];
                vec![local(from, u, -1.5, 0.0), to, local(from, u, 1.5, 0.0)]
            };
            let dir_col = Color32::from_rgb(0, 0, 0);
            match e {
                0 => self.poly(o, s, tri(b, a), Some(dir_col), None, 0),
                2 => self.poly(o, s, tri(a, b), Some(dir_col), None, 0),
                1 => {
                    let m = add(loc, mul(d, 3.5));
                    self.poly(o, s, tri(m, a), Some(dir_col), None, 0);
                    self.poly(o, s, tri(m, b), Some(dir_col), None, 0);
                }
                _ => {}
            }
        }
        let vertical = d[1] != 0.0;
        let orient = if vertical { 1 } else { 0 };
        // name inside the body
        let name_cong = p.int("PinName_PositionConglomerate");
        let des_cong = p.int("PinDesignator_PositionConglomerate");
        if cong & 0x08 != 0 && !name.is_empty() {
            let m = if name_cong & 1 != 0 { p.coord("Name_CustomPosition_Margin") } else { name_margin };
            let font = if name_cong & 0x10 != 0 && p.int("Name_CustomFontID") > 0 { p.int("Name_CustomFontID") } else { sysfont };
            let col = if name_cong & 0x10 != 0 && p.has("Name_CustomColor") { p.color("Name_CustomColor") } else { color };
            let pos = add(loc, mul(back, m));
            // text end nearest the pin sits at `pos`
            let toward_body_positive = back[0] + back[1] > 0.0;
            let just = if toward_body_positive { 3 } else { 5 };
            self.text(o, s, pos, name, font, orient, just, col, false, true);
        }
        if cong & 0x10 != 0 && !des.is_empty() {
            let m = if des_cong & 1 != 0 { p.coord("Designator_CustomPosition_Margin") } else { 8.0 };
            let font = if des_cong & 0x10 != 0 && p.int("Designator_CustomFontID") > 0 { p.int("Designator_CustomFontID") } else { sysfont };
            let col = if des_cong & 0x10 != 0 && p.has("Designator_CustomColor") { p.color("Designator_CustomColor") } else { color };
            let along = add(loc, mul(d, m));
            let outward_positive = d[0] + d[1] > 0.0;
            // above the pin line (left of a vertical pin, in reading direction)
            let pos = if vertical { add(along, [-1.0, 0.0]) } else { add(along, [0.0, 1.0]) };
            let just = if outward_positive { 0 } else { 2 };
            self.text(o, s, pos, des, font, orient, just, col, false, false);
        }
    }
}

/// IEEE symbol glyph; `d` = direction the glyph "reads" along, `sz` = nominal size in units.
pub fn ieee_glyph(out: &mut Vec<(Vec<P>, bool)>, sym: i64, at: P, d: P, sz: f64, mirror: bool) {
    let mx = if mirror { -1.0 } else { 1.0 };
    let l = |x: f64, y: f64| local(at, d, x * mx * sz / 6.0, y * sz / 6.0);
    let circle = |c: (f64, f64), r: f64| {
        let ctr = l(c.0, c.1);
        let mut v = arc_pts(ctr, r * sz / 6.0, r * sz / 6.0, 0.0, 360.0);
        v.push(v[0]);
        v
    };
    match sym {
        1 => out.push((circle((0.0, 0.0), 3.0), false)),
        2 => {
            out.push((vec![l(0.0, -3.0), l(0.0, 3.0)], false));
            out.push((vec![l(-1.5, -1.0), l(0.0, -3.0), l(1.5, -1.0)], true));
        }
        33 => {
            out.push((vec![l(0.0, -3.0), l(0.0, 3.0)], false));
            out.push((vec![l(-1.5, 1.0), l(0.0, 3.0), l(1.5, 1.0)], true));
        }
        34 => {
            out.push((vec![l(0.0, -3.0), l(0.0, 3.0)], false));
            out.push((vec![l(-1.5, 1.0), l(0.0, 3.0), l(1.5, 1.0)], true));
            out.push((vec![l(-1.5, -1.0), l(0.0, -3.0), l(1.5, -1.0)], true));
        }
        3 => out.push((vec![l(-3.0, 0.0), l(0.0, 4.0), l(3.0, 0.0)], false)),
        4 => out.push((vec![l(0.0, -3.0), l(3.0, -3.0), l(0.0, 3.0)], true)),
        17 => out.push((vec![l(3.0, -3.0), l(0.0, 3.0)], false)),
        5 => {
            let mut v = Vec::new();
            for k in 0..=16 {
                let t = k as f64 / 16.0;
                v.push(l(1.5 * (t * std::f64::consts::TAU).sin(), -3.0 + 6.0 * t));
            }
            out.push((v, false));
        }
        6 => {
            out.push((vec![l(-2.0, -2.0), l(2.0, 2.0)], false));
            out.push((vec![l(-2.0, 2.0), l(2.0, -2.0)], false));
        }
        9 | 22 | 23 | 24 | 32 => {
            out.push((vec![l(0.0, -2.5), l(2.5, 0.0), l(0.0, 2.5), l(-2.5, 0.0)], true));
            match sym {
                9 => out.push((vec![l(-2.5, -3.0), l(2.5, -3.0)], false)),
                22 => {
                    out.push((vec![l(-2.5, -3.0), l(2.5, -3.0)], false));
                    out.push((vec![l(-2.5, 0.0), l(2.5, 0.0)], false));
                }
                23 => out.push((vec![l(-2.5, 3.0), l(2.5, 3.0)], false)),
                24 => {
                    out.push((vec![l(-2.5, 3.0), l(2.5, 3.0)], false));
                    out.push((vec![l(-2.5, 0.0), l(2.5, 0.0)], false));
                }
                _ => {}
            }
        }
        10 => out.push((vec![l(-2.5, 2.0), l(2.5, 2.0), l(0.0, -2.0)], true)),
        11 => out.push((vec![l(-2.5, -2.0), l(2.5, -2.0), l(0.0, 2.0)], true)),
        12 => out.push((vec![l(-2.0, -3.0), l(-2.0, 0.0), l(2.0, 0.0), l(2.0, 3.0)], false)),
        13 => {
            out.push((vec![l(-3.0, -2.0), l(1.0, -2.0), l(1.0, 2.0), l(3.0, 2.0)], false));
            out.push((vec![l(-3.0, -2.0), l(-1.0, -2.0), l(-1.0, 2.0), l(3.0, 2.0)], false));
        }
        14 => out.push((vec![l(-2.0, -3.0), l(2.0, -3.0), l(2.0, 3.0), l(-2.0, 3.0)], false)),
        7 | 30 => out.push((vec![l(-2.0, -3.0), l(2.0, 0.0), l(-2.0, 3.0)], false)),
        35 | 36 => {
            // pull resistor zig-zag
            let mut v = vec![l(0.0, -3.0)];
            for k in 0..5 {
                v.push(l(if k % 2 == 0 { 1.5 } else { -1.5 }, -2.0 + k as f64));
            }
            v.push(l(0.0, 3.0));
            out.push((v, false));
            if sym == 35 {
                out.push((vec![l(-1.5, 3.0), l(1.5, 3.0)], false));
            } else {
                out.push((vec![l(-1.5, -3.0), l(1.5, -3.0)], false));
            }
        }
        _ => {}
    }
}

fn part_suffix(n: i64) -> String {
    if n <= 0 {
        return String::new();
    }
    let mut n = n;
    let mut s = Vec::new();
    while n > 0 {
        n -= 1;
        s.push((b'A' + (n % 26) as u8) as char);
        n /= 26;
    }
    s.iter().rev().collect()
}

/// Resolve `=Name` / `=A+' '+B` parameter indirection against the owner's parameters.
pub fn resolve_param(t: &str, params: &HashMap<String, String>) -> String {
    let Some(expr) = t.strip_prefix('=') else { return t.to_string() };
    let mut out = String::new();
    for part in expr.split('+') {
        let part = part.trim();
        if part.len() >= 2 && part.starts_with('\'') && part.ends_with('\'') {
            out.push_str(&part[1..part.len() - 1]);
        } else {
            let name = part.trim_matches('"').to_lowercase();
            match params.get(&name) {
                Some(v) if !v.starts_with('=') => out.push_str(v),
                Some(v) => out.push_str(v),
                None => return t.to_string(),
            }
        }
    }
    out
}

fn param_text(p: &Props, params: Option<&HashMap<String, String>>) -> String {
    let t = p.str("Text");
    let v = match params {
        Some(m) => resolve_param(&t, m),
        None => t,
    };
    if p.bool("ShowName") { format!("{}: {}", p.str("Name"), v) } else { v }
}

pub fn text_bb(pos: P, text: &str, size: f32, orient: u8, just: u8, mirror: bool) -> BB {
    let em = em_units(size);
    let n = text.chars().filter(|&c| c != '\\').count().max(1) as f64;
    let w = n * em * 0.55;
    let h = em * 1.15;
    let (ax, ay) = just_frac(just, mirror);
    // local box relative to anchor (y up)
    let x0 = -ax * w;
    let y0 = -(1.0 - ay) * h; // ay: 0 top .. 1 bottom in screen terms
    let corners = [[x0, y0], [x0 + w, y0], [x0 + w, y0 + h], [x0, y0 + h]];
    let d = rot(orient as i64);
    let mut bb = BB::EMPTY;
    for c in corners {
        bb.add([pos[0] + c[0] * d[0] - c[1] * d[1], pos[1] + c[0] * d[1] + c[1] * d[0]]);
    }
    bb
}

/// Anchor as fractions of the text box: x 0 left .. 1 right, y 0 top .. 1 bottom.
pub fn just_frac(just: u8, mirror: bool) -> (f64, f64) {
    let mut hx = (just % 3) as f64 / 2.0;
    if mirror {
        hx = 1.0 - hx;
    }
    let vy = match just / 3 {
        0 => 1.0,
        1 => 0.5,
        _ => 0.0,
    };
    (hx, vy)
}

pub fn kind_name(id: i32, p: &Props) -> &'static str {
    match id {
        1 => "Component",
        2 => "Pin",
        3 => "IEEE Symbol",
        4 => {
            if p.has("URL") { "Hyperlink" } else { "Text String" }
        }
        5 => "Bezier",
        6 => "Polyline",
        7 => "Polygon",
        8 => "Ellipse",
        9 => "Pie",
        10 => "Round Rectangle",
        11 => "Elliptical Arc",
        12 => "Arc",
        13 => "Line",
        14 => "Rectangle",
        15 => "Sheet Symbol",
        16 => "Sheet Entry",
        17 => "Power Port",
        18 => "Port",
        22 => "No ERC",
        23 => "Error Marker",
        25 => "Net Label",
        26 => "Bus",
        27 => "Wire",
        28 => "Text Frame",
        29 => "Junction",
        30 => "Image",
        31 => "Sheet",
        32 => "Sheet Name",
        33 => "Sheet File Name",
        34 => "Designator",
        37 => "Bus Entry",
        39 => "Template",
        41 => "Parameter",
        43 => "Parameter Set",
        44 => "Implementation List",
        45 => "Implementation",
        209 => "Note",
        210 => "Probe",
        211 => "Compile Mask",
        215 => "Harness Connector",
        216 => "Harness Entry",
        217 => "Harness Type",
        218 => "Signal Harness",
        220 => "Code Symbol",
        221 => "Code Entry",
        222 => "Code Symbol Name",
        223 => "Code Symbol File Name",
        225 => "Blanket",
        226 => "Hyperlink",
        _ => "Object",
    }
}

pub fn today() -> String {
    // days since epoch → civil date (no external crate)
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) as i64;
    let z = secs / 86400 + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    // §6.31.6: the date is month/day/year regardless of the regional date order
    format!("{m:02}/{d:02}/{y}")
}

#[allow(dead_code)]
pub fn color_of(v: i64) -> Color32 {
    tcolor(v)
}
