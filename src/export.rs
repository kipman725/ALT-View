//! Device-independent page rendering of a sheet or library symbol, with two back ends:
//! a PDF writer (vector, embedded TrueType fonts, searchable text, one bookmark per page)
//! and, on Windows, a GDI printer surface.
//!
//! Text is laid out with the font file's own metrics (advance widths, ascender, descender,
//! line gap), the same metrics egui uses on screen, so justification matches the canvas.

use std::cell::RefCell;
use std::collections::HashMap;
use std::io::Write;
use std::path::Path;

use eframe::egui::Color32;

use crate::doc::{DocKind, Document};
use crate::draw::{frame_shapes, overbar, sheet_geom};
use crate::fonts::FontIndex;
use crate::scene::{em_units, just_frac, Scene, Shape, BB, P};

/// One page to render: a sheet, or the library symbol currently shown.
pub struct PageSrc<'a> {
    pub doc: &'a Document,
    pub scene: &'a Scene,
    pub title: String,
}

impl PageSrc<'_> {
    /// World area of the page: the whole sheet, or the symbol with a margin.
    pub fn area(&self) -> BB {
        match self.doc.kind {
            DocKind::Sheet => {
                let g = sheet_geom(self.doc);
                BB { min: [0.0, 0.0], max: [g.w, g.h] }
            }
            DocKind::Library => self.scene.bb.unwrap_or(BB { min: [-50.0, -50.0], max: [50.0, 50.0] }).grow(20.0),
        }
    }
}

// ---------------------------------------------------------------- fonts

pub struct FontFace {
    pub data: Vec<u8>,
    pub index: u32,
    /// Windows face name (for GDI).
    pub family: String,
    pub bold: bool,
    pub italic: bool,
    upem: f64,
    asc: f64,
    desc: f64,
    gap: f64,
    /// Windows cell height (usWinAscent + usWinDescent) in em: GDI sizes Altium fonts by it.
    pub cell: f64,
    /// Windows ascent (usWinAscent) in em: the top of the GDI cell above the baseline.
    pub wasc: f64,
    adv: RefCell<HashMap<char, f64>>,
}

impl FontFace {
    fn load(path: &Path, index: u32, family: &str, bold: bool, italic: bool) -> Option<FontFace> {
        let data = std::fs::read(path).ok()?;
        let f = ttf_parser::Face::parse(&data, index).ok()?;
        let (upem, asc, desc, gap) = (f.units_per_em() as f64, f.ascender() as f64, f.descender() as f64, f.line_gap() as f64);
        drop(f);
        let cell = crate::fonts::cell_of(&data, index);
        let wasc = ttf_parser::Face::parse(&data, index).ok().and_then(|f| f.tables().os2.map(|o| o.windows_ascender() as f64)).unwrap_or(asc) / upem;
        Some(FontFace { data, index, family: family.to_string(), bold, italic, upem, asc, desc, gap, cell, wasc, adv: RefCell::new(HashMap::new()) })
    }

    fn face(&self) -> Option<ttf_parser::Face<'_>> {
        ttf_parser::Face::parse(&self.data, self.index).ok()
    }

    /// Advance width of a character in em.
    pub fn advance(&self, ch: char) -> f64 {
        if let Some(a) = self.adv.borrow().get(&ch) {
            return *a;
        }
        let a = self
            .face()
            .and_then(|f| {
                let g = f.glyph_index(ch).or_else(|| f.glyph_index('?'))?;
                f.glyph_hor_advance(g)
            })
            .map(|a| a as f64 / self.upem)
            .unwrap_or(0.5);
        self.adv.borrow_mut().insert(ch, a);
        a
    }

    pub fn width(&self, s: &str) -> f64 {
        s.chars().map(|c| self.advance(c)).sum()
    }
    /// Ascender in em (positive).
    pub fn ascent(&self) -> f64 {
        self.asc / self.upem
    }
    /// Row height in em, as egui lays a text row out.
    pub fn row(&self) -> f64 {
        (self.asc - self.desc + self.gap) / self.upem
    }
}

/// The fonts used by the pages being rendered, keyed by Altium font name and style.
pub struct Fonts<'a> {
    index: &'a FontIndex,
    pub faces: Vec<FontFace>,
    map: HashMap<(String, bool, bool), usize>,
}

impl<'a> Fonts<'a> {
    pub fn new(index: &'a FontIndex) -> Self {
        Fonts { index, faces: Vec::new(), map: HashMap::new() }
    }

    /// Face index for a font; falls back to Times New Roman, then Arial.
    /// Font collections (.ttc) are skipped because a PDF cannot embed them as TrueType.
    pub fn get(&mut self, name: &str, bold: bool, italic: bool) -> usize {
        let key = (name.to_lowercase(), bold, italic);
        if let Some(&i) = self.map.get(&key) {
            return i;
        }
        let mut found = None;
        for cand in [name, "Times New Roman", "Arial"] {
            if let Some((path, idx)) = self.index.file_for(cand, bold, italic) {
                let is_ttc = path.extension().map(|e| e.eq_ignore_ascii_case("ttc")).unwrap_or(false);
                if is_ttc {
                    continue;
                }
                if let Some(f) = FontFace::load(&path, idx, cand, bold, italic) {
                    found = Some(f);
                    break;
                }
            }
        }
        let face = found.unwrap_or_else(|| FontFace {
            data: Vec::new(),
            index: 0,
            family: name.to_string(),
            bold,
            italic,
            upem: 1000.0,
            asc: 890.0,
            desc: -215.0,
            gap: 0.0,
            cell: 1.105,
            wasc: 0.891,
            adv: RefCell::new(HashMap::new()),
        });
        self.faces.push(face);
        let i = self.faces.len() - 1;
        self.map.insert(key, i);
        i
    }
}

// ---------------------------------------------------------------- surfaces

/// Device coordinates: y down, units chosen by the surface (PDF points, printer pixels).
pub trait Surface {
    fn polyline(&mut self, pts: &[[f64; 2]], width: f64, color: Color32, closed: bool);
    fn polygon(&mut self, pts: &[[f64; 2]], color: Color32);
    /// `origin` is the baseline start, `dir` the unit writing direction.
    fn text(&mut self, fonts: &Fonts, font: usize, em: f64, origin: [f64; 2], dir: [f64; 2], text: &str, color: Color32);
    /// `tl`, `tr`, `bl`: where the image's top-left, top-right and bottom-left corners go.
    fn image(&mut self, rgba: &image::RgbaImage, tl: [f64; 2], tr: [f64; 2], bl: [f64; 2]);
}

/// World (y up) to device (y down) affine map.
#[derive(Clone, Copy)]
pub struct Xf {
    /// dev = (a*x + c*y + e, b*x + d*y + f)
    pub m: [f64; 6],
}

impl Xf {
    pub fn ap(&self, p: P) -> [f64; 2] {
        let m = self.m;
        [m[0] * p[0] + m[2] * p[1] + m[4], m[1] * p[0] + m[3] * p[1] + m[5]]
    }
    fn lin(&self, v: P) -> [f64; 2] {
        let m = self.m;
        [m[0] * v[0] + m[2] * v[1], m[1] * v[0] + m[3] * v[1]]
    }
    fn scale(&self) -> f64 {
        let m = self.m;
        (m[0] * m[3] - m[1] * m[2]).abs().sqrt()
    }
    /// Fit `area` into a `w` x `h` device box (y down), centred; `rot` turns the drawing
    /// 90° clockwise (a landscape sheet on portrait paper).
    pub fn fit(area: &BB, w: f64, h: f64, rot: bool, fill: f64) -> Xf {
        let (aw, ah) = (area.max[0] - area.min[0], area.max[1] - area.min[1]);
        let (ew, eh) = if rot { (ah, aw) } else { (aw, ah) };
        let s = (w * fill / ew).min(h * fill / eh);
        let ox = (w - ew * s) / 2.0;
        let oy = (h - eh * s) / 2.0;
        if rot {
            // top-left of the sheet goes to the top-right of the paper
            Xf { m: [0.0, s, s, 0.0, ox - s * area.min[1], oy - s * area.min[0]] }
        } else {
            Xf { m: [s, 0.0, 0.0, -s, ox - s * area.min[0], oy + s * area.max[1]] }
        }
    }
}

/// Blend a translucent colour onto white paper (PDF and GDI paint opaque).
fn opaque(c: Color32) -> Color32 {
    let a = c.a() as f64 / 255.0;
    if a >= 0.999 {
        return Color32::from_rgb(c.r(), c.g(), c.b());
    }
    // egui colours are premultiplied
    let f = |v: u8| ((v as f64) + 255.0 * (1.0 - a)).round().min(255.0) as u8;
    Color32::from_rgb(f(c.r()), f(c.g()), f(c.b()))
}

/// Draws one page onto a surface. `hair` is the device width used for 0-width lines.
pub fn render_page(sf: &mut dyn Surface, fonts: &mut Fonts, src: &PageSrc, xf: &Xf, hair: f64) {
    let r = Renderer { doc: src.doc, xf: *xf, hair };
    for s in frame_shapes(src.doc) {
        r.shape(sf, fonts, &s);
    }
    for p in &src.scene.prims {
        r.shape(sf, fonts, &p.shape);
    }
}

struct Renderer<'a> {
    doc: &'a Document,
    xf: Xf,
    hair: f64,
}

impl Renderer<'_> {
    fn shape(&self, sf: &mut dyn Surface, fonts: &mut Fonts, s: &Shape) {
        match s {
            Shape::Line { pts, w, color, dash, closed } => {
                let c = opaque(*color);
                let wd = if *w <= 0.0 { self.hair } else { (*w as f64 * self.xf.scale()).max(self.hair) };
                let mut pts = pts.clone();
                if *closed && pts.len() > 2 {
                    pts.push(pts[0]);
                }
                if *dash == 0 {
                    let d: Vec<[f64; 2]> = pts.iter().map(|p| self.xf.ap(*p)).collect();
                    sf.polyline(&d, wd, c, false);
                } else {
                    let (on, off) = match dash {
                        1 => (4.0, 2.5),
                        2 => (0.8, 1.6),
                        _ => (5.0, 2.0),
                    };
                    for seg in dashes(&pts, on, off) {
                        let d: Vec<[f64; 2]> = seg.iter().map(|p| self.xf.ap(*p)).collect();
                        sf.polyline(&d, wd, c, false);
                    }
                }
            }
            Shape::Fill { pts, color } => {
                let d: Vec<[f64; 2]> = pts.iter().map(|p| self.xf.ap(*p)).collect();
                // translucent fills (Transparent rectangles) keep their alpha: the surface blends them
                sf.polygon(&d, *color);
            }
            Shape::Text { pos, text, font, orient, just, color, mirror, overbar: ob } => {
                self.text(sf, fonts, *pos, text, *font, *orient, *just, opaque(*color), *mirror, *ob);
            }
            Shape::TextBox { min, max, text, font, color, align, wrap, clip, margin } => {
                self.textbox(sf, fonts, *min, *max, text, *font, opaque(*color), *align, *wrap, *clip, *margin);
            }
            Shape::Image { min, max, key } => {
                let Some(data) = self.doc.images.get(key) else { return };
                let Ok(img) = image::load_from_memory_with_format(data, image::ImageFormat::Bmp) else { return };
                let rgba = img.to_rgba8();
                let (x0, x1) = (min[0].min(max[0]), min[0].max(max[0]));
                let (y0, y1) = (min[1].min(max[1]), min[1].max(max[1]));
                sf.image(&rgba, self.xf.ap([x0, y1]), self.xf.ap([x1, y1]), self.xf.ap([x0, y0]));
            }
        }
    }

    fn font(&self, fonts: &mut Fonts, font: i64) -> (usize, f64, bool) {
        let f = self.doc.font(font);
        let fi = fonts.get(&f.name, f.bold, f.italic);
        (fi, em_units(f.size) / fonts.faces[fi].cell, f.underline)
    }

    #[allow(clippy::too_many_arguments)]
    fn text(&self, sf: &mut dyn Surface, fonts: &mut Fonts, pos: P, text: &str, font: i64, orient: u8, just: u8, color: Color32, mirror: bool, ob: bool) {
        let (fi, em, underline) = self.font(fonts, font);
        let (disp, bars) = if ob { overbar(text) } else { (text.to_string(), vec![]) };
        if disp.is_empty() {
            return;
        }
        let face = &fonts.faces[fi];
        let w = face.width(&disp) * em;
        // §6.31.2: text is justified by its GDI cell (usWinAscent + usWinDescent)
        let h = face.cell * em;
        let (ax, ay) = just_frac(just, mirror);
        // writing direction and "down" (towards the next line) in world coordinates
        let o = orient as f64 * std::f64::consts::FRAC_PI_2;
        let dir = [o.cos(), o.sin()];
        let down = [dir[1], -dir[0]];
        let at = |u: f64, v: f64| [pos[0] + dir[0] * u + down[0] * v, pos[1] + dir[1] * u + down[1] * v];
        let (u0, v0) = (-ax * w, -ay * h); // text box top-left, in (along, down)
        let base = at(u0, v0 + face.wasc * em);
        let ddir = self.xf.lin(dir);
        let n = (ddir[0] * ddir[0] + ddir[1] * ddir[1]).sqrt().max(1e-9);
        let ddir = [ddir[0] / n, ddir[1] / n];
        let em_dev = em * self.xf.scale();
        let lw = (em_dev / 16.0).max(self.hair);
        sf.text(fonts, fi, em_dev, self.xf.ap(base), ddir, &disp, color);
        if bars.iter().any(|&b| b) {
            let chars: Vec<char> = disp.chars().collect();
            let mut x = vec![0.0];
            for c in &chars {
                x.push(x.last().unwrap() + face.advance(*c) * em);
            }
            let y = v0 + h * 0.12;
            let mut i = 0;
            while i < bars.len().min(chars.len()) {
                if bars[i] {
                    let s = i;
                    while i < bars.len().min(chars.len()) && bars[i] {
                        i += 1;
                    }
                    sf.polyline(&[self.xf.ap(at(u0 + x[s], y)), self.xf.ap(at(u0 + x[i], y))], lw, color, false);
                } else {
                    i += 1;
                }
            }
        }
        if underline {
            let y = v0 + (face.ascent() + 0.1) * em;
            sf.polyline(&[self.xf.ap(at(u0, y)), self.xf.ap(at(u0 + w, y))], (em_dev / 14.0).max(self.hair), color, false);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn textbox(&self, sf: &mut dyn Surface, fonts: &mut Fonts, min: P, max: P, text: &str, font: i64, color: Color32, align: u8, wrap: bool, clip: bool, margin: f64) {
        let (fi, em, _) = self.font(fonts, font);
        let (x0, x1) = (min[0].min(max[0]) + margin, min[0].max(max[0]) - margin);
        let (y0, y1) = (min[1].min(max[1]) + margin, min[1].max(max[1]) - margin);
        let width = (x1 - x0).max(1.0);
        let face = &fonts.faces[fi];
        let mut lines: Vec<String> = Vec::new();
        for para in text.replace("\r\n", "\n").split('\n') {
            if !wrap {
                lines.push(para.to_string());
                continue;
            }
            let mut cur = String::new();
            for word in para.split(' ') {
                let cand = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
                if !cur.is_empty() && face.width(&cand) * em > width {
                    lines.push(std::mem::take(&mut cur));
                    cur = word.to_string();
                } else {
                    cur = cand;
                }
            }
            lines.push(cur);
        }
        let h = face.row() * em;
        let mut top = y1;
        for line in lines {
            if clip && top - h < y0 - 0.01 {
                break;
            }
            let (x, just) = match align {
                1 => (x0, 6),
                2 => (x1, 8),
                _ => ((x0 + x1) / 2.0, 7),
            };
            self.text(sf, fonts, [x, top], &line, font, 0, just, color, false, false);
            top -= h;
        }
    }
}

/// Splits a polyline into dash segments (world units).
fn dashes(pts: &[P], on: f64, off: f64) -> Vec<Vec<P>> {
    let mut out = Vec::new();
    let mut cur: Vec<P> = Vec::new();
    let mut drawing = true;
    let mut left = on;
    for s in pts.windows(2) {
        let (a, b) = (s[0], s[1]);
        let len = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt();
        let mut t = 0.0;
        if drawing && cur.is_empty() {
            cur.push(a);
        }
        while len - t > 1e-9 {
            let step = left.min(len - t);
            t += step;
            left -= step;
            let p = [a[0] + (b[0] - a[0]) * t / len, a[1] + (b[1] - a[1]) * t / len];
            if drawing {
                cur.push(p);
            }
            if left <= 1e-9 {
                if drawing {
                    out.push(std::mem::take(&mut cur));
                } else {
                    cur.push(p);
                }
                drawing = !drawing;
                left = if drawing { on } else { off };
            }
        }
    }
    if drawing && cur.len() > 1 {
        out.push(cur);
    }
    out
}

// ---------------------------------------------------------------- PDF

/// 1 DXP unit = 10 mil = 0.72 pt.
const PT_PER_UNIT: f64 = 0.72;

struct PdfPage {
    w: f64,
    h: f64,
    content: Vec<u8>,
    fonts: Vec<usize>,
    images: Vec<usize>, // object ids
    alphas: Vec<u8>,
    title: String,
}

struct PdfSurface<'a> {
    page: &'a mut PdfPage,
    objs: &'a mut Vec<Vec<u8>>,
}

fn num(v: f64) -> String {
    let s = format!("{:.3}", v);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.to_string() }
}

fn rgb(c: Color32) -> String {
    format!("{} {} {}", num(c.r() as f64 / 255.0), num(c.g() as f64 / 255.0), num(c.b() as f64 / 255.0))
}

impl PdfSurface<'_> {
    fn y(&self, y: f64) -> f64 {
        self.page.h - y
    }
    fn path(&mut self, pts: &[[f64; 2]]) {
        let mut s = String::new();
        for (i, p) in pts.iter().enumerate() {
            s.push_str(&format!("{} {} {}\n", num(p[0]), num(self.y(p[1])), if i == 0 { "m" } else { "l" }));
        }
        self.page.content.extend_from_slice(s.as_bytes());
    }
}

impl Surface for PdfSurface<'_> {
    fn polyline(&mut self, pts: &[[f64; 2]], width: f64, color: Color32, closed: bool) {
        if pts.len() < 2 {
            return;
        }
        self.page.content.extend_from_slice(format!("{} RG {} w\n", rgb(color), num(width)).as_bytes());
        self.path(pts);
        self.page.content.extend_from_slice(if closed { b"h S\n" } else { b"S\n" });
    }

    fn polygon(&mut self, pts: &[[f64; 2]], color: Color32) {
        if pts.len() < 3 {
            return;
        }
        let [r, g, b, a] = color.to_srgba_unmultiplied();
        let c = Color32::from_rgb(r, g, b);
        if a < 255 {
            if !self.page.alphas.contains(&a) {
                self.page.alphas.push(a);
            }
            self.page.content.extend_from_slice(format!("q /GS{a} gs {} rg\n", rgb(c)).as_bytes());
            self.path(pts);
            self.page.content.extend_from_slice(b"h f Q\n");
        } else {
            self.page.content.extend_from_slice(format!("{} rg\n", rgb(c)).as_bytes());
            self.path(pts);
            self.page.content.extend_from_slice(b"h f\n");
        }
    }

    fn text(&mut self, _fonts: &Fonts, font: usize, em: f64, origin: [f64; 2], dir: [f64; 2], text: &str, color: Color32) {
        if !self.page.fonts.contains(&font) {
            self.page.fonts.push(font);
        }
        // PDF y is up: flip the direction's y
        let (c, s) = (dir[0], -dir[1]);
        let mut out = format!(
            "BT /F{} {} Tf {} rg {} {} {} {} {} {} Tm (",
            font,
            num(em),
            rgb(color),
            num(c),
            num(s),
            num(-s),
            num(c),
            num(origin[0]),
            num(self.y(origin[1]))
        )
        .into_bytes();
        let (bytes, _, _) = encoding_rs::WINDOWS_1252.encode(text);
        for &b in bytes.iter() {
            match b {
                b'(' | b')' | b'\\' => {
                    out.push(b'\\');
                    out.push(b);
                }
                b'\r' | b'\n' => out.push(b' '),
                _ => out.push(b),
            }
        }
        out.extend_from_slice(b") Tj ET\n");
        self.page.content.extend_from_slice(&out);
    }

    fn image(&mut self, rgba: &image::RgbaImage, tl: [f64; 2], tr: [f64; 2], bl: [f64; 2]) {
        let (w, h) = rgba.dimensions();
        let mut raw = Vec::with_capacity((w * h * 3) as usize);
        for p in rgba.pixels() {
            // composite onto white
            let a = p[3] as u32;
            for k in 0..3 {
                raw.push(((p[k] as u32 * a + 255 * (255 - a)) / 255) as u8);
            }
        }
        let data = deflate(&raw);
        let mut obj = format!(
            "<< /Type /XObject /Subtype /Image /Width {w} /Height {h} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /FlateDecode /Length {} >>\nstream\n",
            data.len()
        )
        .into_bytes();
        obj.extend_from_slice(&data);
        obj.extend_from_slice(b"\nendstream");
        self.objs.push(obj);
        let id = self.objs.len(); // 1-based object number
        self.page.images.push(id);
        // unit square: (0,0) bottom-left, (1,0) bottom-right, (0,1) top-left of the image
        let tl = [tl[0], self.y(tl[1])];
        let tr = [tr[0], self.y(tr[1])];
        let bl = [bl[0], self.y(bl[1])];
        let m = [tr[0] - tl[0], tr[1] - tl[1], tl[0] - bl[0], tl[1] - bl[1], bl[0], bl[1]];
        self.page
            .content
            .extend_from_slice(format!("q {} {} {} {} {} {} cm /Im{} Do Q\n", num(m[0]), num(m[1]), num(m[2]), num(m[3]), num(m[4]), num(m[5]), id).as_bytes());
    }
}

fn deflate(data: &[u8]) -> Vec<u8> {
    let mut e = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    let _ = e.write_all(data);
    e.finish().unwrap_or_default()
}

fn pdf_text_string(s: &str) -> String {
    let mut out = String::from("<FEFF");
    for u in s.encode_utf16() {
        out.push_str(&format!("{u:04X}"));
    }
    out.push('>');
    out
}

/// PostScript-style font name for the PDF (no spaces).
fn ps_name(f: &FontFace) -> String {
    let base: String = f.family.chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    match (f.bold, f.italic) {
        (true, true) => format!("{base},BoldItalic"),
        (true, false) => format!("{base},Bold"),
        (false, true) => format!("{base},Italic"),
        _ => base,
    }
}

/// Writes the pages as one PDF, one page per source, each page the size of its sheet
/// (1:1 scale; libraries: the symbol plus a margin). Returns the page count.
pub fn write_pdf(path: &Path, pages: &[PageSrc], index: &FontIndex) -> Result<usize, String> {
    let mut fonts = Fonts::new(index);
    let mut objs: Vec<Vec<u8>> = Vec::new();
    let mut out_pages = Vec::new();
    for src in pages {
        let area = src.area();
        let w = (area.max[0] - area.min[0]) * PT_PER_UNIT;
        let h = (area.max[1] - area.min[1]) * PT_PER_UNIT;
        let xf = Xf { m: [PT_PER_UNIT, 0.0, 0.0, -PT_PER_UNIT, -area.min[0] * PT_PER_UNIT, area.max[1] * PT_PER_UNIT] };
        let mut page = PdfPage { w, h, content: b"1 J 1 j\n".to_vec(), fonts: Vec::new(), images: Vec::new(), alphas: Vec::new(), title: src.title.clone() };
        {
            let mut sf = PdfSurface { page: &mut page, objs: &mut objs };
            render_page(&mut sf, &mut fonts, src, &xf, 0.12); // the smallest line width, about 0.17 units (§6.31.6) = 0.12 pt
        }
        out_pages.push(page);
    }
    // fonts
    let mut font_ids: HashMap<usize, usize> = HashMap::new();
    for (fi, f) in fonts.faces.iter().enumerate() {
        let widths: Vec<String> = (32u8..=255)
            .map(|b| {
                let byte = [b];
                let (s, _, _) = encoding_rs::WINDOWS_1252.decode(&byte);
                let ch = s.chars().next().unwrap_or(' ');
                format!("{}", (f.advance(ch) * 1000.0).round() as i64)
            })
            .collect();
        let name = ps_name(f);
        let mut desc_extra = String::new();
        if !f.data.is_empty() {
            let comp = deflate(&f.data);
            let mut obj = format!("<< /Length {} /Length1 {} /Filter /FlateDecode >>\nstream\n", comp.len(), f.data.len()).into_bytes();
            obj.extend_from_slice(&comp);
            obj.extend_from_slice(b"\nendstream");
            objs.push(obj);
            desc_extra = format!(" /FontFile2 {} 0 R", objs.len());
        }
        let (bbox, cap) = f
            .face()
            .map(|t| {
                let b = t.global_bounding_box();
                let k = 1000.0 / f.upem;
                (
                    format!("[{} {} {} {}]", (b.x_min as f64 * k) as i64, (b.y_min as f64 * k) as i64, (b.x_max as f64 * k) as i64, (b.y_max as f64 * k) as i64),
                    t.capital_height().map(|c| (c as f64 * k) as i64).unwrap_or(700),
                )
            })
            .unwrap_or(("[0 -250 1000 900]".into(), 700));
        let flags = 32 + if f.italic { 64 } else { 0 };
        objs.push(
            format!(
                "<< /Type /FontDescriptor /FontName /{name} /Flags {flags} /FontBBox {bbox} /ItalicAngle {} /Ascent {} /Descent {} /CapHeight {cap} /StemV {}{desc_extra} >>",
                if f.italic { -12 } else { 0 },
                (f.asc / f.upem * 1000.0) as i64,
                (f.desc / f.upem * 1000.0) as i64,
                if f.bold { 140 } else { 80 }
            )
            .into_bytes(),
        );
        let desc_id = objs.len();
        objs.push(
            format!(
                "<< /Type /Font /Subtype /TrueType /BaseFont /{name} /FirstChar 32 /LastChar 255 /Widths [{}] /Encoding /WinAnsiEncoding /FontDescriptor {desc_id} 0 R >>",
                widths.join(" ")
            )
            .into_bytes(),
        );
        font_ids.insert(fi, objs.len());
    }
    // pages: reserve the Pages object id first
    objs.push(Vec::new());
    let pages_id = objs.len();
    let mut page_ids = Vec::new();
    for p in &out_pages {
        let comp = deflate(&p.content);
        let mut obj = format!("<< /Length {} /Filter /FlateDecode >>\nstream\n", comp.len()).into_bytes();
        obj.extend_from_slice(&comp);
        obj.extend_from_slice(b"\nendstream");
        objs.push(obj);
        let content_id = objs.len();
        let fonts_res: String = p.fonts.iter().map(|f| format!("/F{f} {} 0 R ", font_ids[f])).collect();
        let imgs_res: String = p.images.iter().map(|i| format!("/Im{i} {i} 0 R ")).collect();
        let gs_res: String = p.alphas.iter().map(|a| format!("/GS{a} << /Type /ExtGState /ca {} >> ", num(*a as f64 / 255.0))).collect();
        objs.push(
            format!(
                "<< /Type /Page /Parent {pages_id} 0 R /MediaBox [0 0 {} {}] /Contents {content_id} 0 R /Resources << /Font << {fonts_res}>> /XObject << {imgs_res}>> /ExtGState << {gs_res}>> >> >>",
                num(p.w),
                num(p.h)
            )
            .into_bytes(),
        );
        page_ids.push(objs.len());
    }
    objs[pages_id - 1] = format!(
        "<< /Type /Pages /Kids [{}] /Count {} >>",
        page_ids.iter().map(|i| format!("{i} 0 R")).collect::<Vec<_>>().join(" "),
        page_ids.len()
    )
    .into_bytes();
    // bookmarks: one per page
    objs.push(Vec::new());
    let outlines_id = objs.len();
    let first_item = objs.len() + 1;
    let n = out_pages.len();
    for (k, p) in out_pages.iter().enumerate() {
        let id = first_item + k;
        let mut s = format!("<< /Title {} /Parent {outlines_id} 0 R /Dest [{} 0 R /Fit]", pdf_text_string(&p.title), page_ids[k]);
        if k > 0 {
            s.push_str(&format!(" /Prev {} 0 R", id - 1));
        }
        if k + 1 < n {
            s.push_str(&format!(" /Next {} 0 R", id + 1));
        }
        s.push_str(" >>");
        objs.push(s.into_bytes());
    }
    objs[outlines_id - 1] = if n > 0 {
        format!("<< /Type /Outlines /First {first_item} 0 R /Last {} 0 R /Count {n} >>", first_item + n - 1).into_bytes()
    } else {
        b"<< /Type /Outlines /Count 0 >>".to_vec()
    };
    objs.push(format!("<< /Type /Catalog /Pages {pages_id} 0 R /Outlines {outlines_id} 0 R /PageMode /UseOutlines >>").into_bytes());
    let catalog = objs.len();
    let title = out_pages.first().map(|p| p.title.clone()).unwrap_or_default();
    objs.push(format!("<< /Producer {} /Title {} >>", pdf_text_string("Altium Schematic Viewer"), pdf_text_string(&title)).into_bytes());
    let info = objs.len();
    // serialise
    let mut buf: Vec<u8> = b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let mut offs = Vec::new();
    for (i, o) in objs.iter().enumerate() {
        offs.push(buf.len());
        buf.extend_from_slice(format!("{} 0 obj\n", i + 1).as_bytes());
        buf.extend_from_slice(o);
        buf.extend_from_slice(b"\nendobj\n");
    }
    let xref = buf.len();
    buf.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1).as_bytes());
    for o in offs {
        buf.extend_from_slice(format!("{o:010} 00000 n \n").as_bytes());
    }
    buf.extend_from_slice(format!("trailer\n<< /Size {} /Root {catalog} 0 R /Info {info} 0 R >>\nstartxref\n{xref}\n%%EOF\n", objs.len() + 1).as_bytes());
    std::fs::write(path, buf).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(n)
}

// ---------------------------------------------------------------- printing (Windows GDI)

#[cfg(windows)]
pub mod print {
    use super::*;
    use windows_sys::Win32::Foundation::{GlobalFree, POINT};
    use windows_sys::Win32::System::Memory::{GlobalLock, GlobalUnlock};
    use windows_sys::Win32::Graphics::Gdi::*;
    use windows_sys::Win32::Storage::Xps::{EndDoc, EndPage, StartDocW, StartPage, DOCINFOW};
    use windows_sys::Win32::UI::Controls::Dialogs::*;

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn colorref(c: Color32) -> u32 {
        c.r() as u32 | (c.g() as u32) << 8 | (c.b() as u32) << 16
    }

    struct GdiSurface {
        hdc: HDC,
        fonts: HashMap<(usize, i32, i32), HFONT>,
    }

    impl GdiSurface {
        fn pts(pts: &[[f64; 2]]) -> Vec<POINT> {
            pts.iter().map(|p| POINT { x: p[0].round() as i32, y: p[1].round() as i32 }).collect()
        }
    }

    impl Surface for GdiSurface {
        fn polyline(&mut self, pts: &[[f64; 2]], width: f64, color: Color32, closed: bool) {
            if pts.len() < 2 {
                return;
            }
            let mut p = Self::pts(pts);
            if closed {
                p.push(p[0]);
            }
            unsafe {
                let lb = LOGBRUSH { lbStyle: BS_SOLID, lbColor: colorref(color), lbHatch: 0 };
                let pen = ExtCreatePen((PS_GEOMETRIC | PS_SOLID | PS_ENDCAP_ROUND | PS_JOIN_ROUND) as u32, width.round().max(1.0) as u32, &lb, 0, std::ptr::null());
                let old = SelectObject(self.hdc, pen);
                Polyline(self.hdc, p.as_ptr(), p.len() as i32);
                SelectObject(self.hdc, old);
                DeleteObject(pen);
            }
        }

        fn polygon(&mut self, pts: &[[f64; 2]], color: Color32) {
            if pts.len() < 3 {
                return;
            }
            let p = Self::pts(pts);
            let [r, g, b, a] = color.to_srgba_unmultiplied();
            let translucent = a < 255;
            // GDI has no alpha: a translucent fill is mixed with white and ANDed with what is
            // below (like multiply), so text under a Transparent rectangle stays visible.
            let mix = |v: u8| ((v as u32 * a as u32 + 255 * (255 - a as u32)) / 255) as u8;
            let color = Color32::from_rgb(mix(r), mix(g), mix(b));
            unsafe {
                let old_rop = if translucent { SetROP2(self.hdc, R2_MASKPEN) } else { 0 };
                let br = CreateSolidBrush(colorref(color));
                let oldb = SelectObject(self.hdc, br);
                let oldp = SelectObject(self.hdc, GetStockObject(NULL_PEN));
                Polygon(self.hdc, p.as_ptr(), p.len() as i32);
                SelectObject(self.hdc, oldp);
                SelectObject(self.hdc, oldb);
                DeleteObject(br);
                if translucent {
                    SetROP2(self.hdc, old_rop);
                }
            }
        }

        fn text(&mut self, fonts: &Fonts, font: usize, em: f64, origin: [f64; 2], dir: [f64; 2], text: &str, color: Color32) {
            let h = em.round().max(1.0) as i32;
            // escapement: tenths of a degree counter-clockwise (device y is down)
            let esc = ((-dir[1]).atan2(dir[0]).to_degrees() * 10.0).round() as i32;
            let face = &fonts.faces[font];
            let key = (font, h, esc);
            let hf = *self.fonts.entry(key).or_insert_with(|| unsafe {
                let name = wide(&face.family);
                CreateFontW(-h, 0, esc, esc, if face.bold { 700 } else { 400 }, face.italic as u32, 0, 0, DEFAULT_CHARSET as u32, OUT_TT_PRECIS as u32, CLIP_DEFAULT_PRECIS as u32, DEFAULT_QUALITY as u32, 0, name.as_ptr())
            });
            let w: Vec<u16> = text.encode_utf16().collect();
            unsafe {
                let old = SelectObject(self.hdc, hf);
                SetTextColor(self.hdc, colorref(color));
                TextOutW(self.hdc, origin[0].round() as i32, origin[1].round() as i32, w.as_ptr(), w.len() as i32);
                SelectObject(self.hdc, old);
            }
        }

        fn image(&mut self, rgba: &image::RgbaImage, tl: [f64; 2], tr: [f64; 2], bl: [f64; 2]) {
            // GDI cannot rotate: turn the pixels so the image's x axis matches the device's.
            let xa = [tr[0] - tl[0], tr[1] - tl[1]];
            let img = if xa[0].abs() >= xa[1].abs() {
                if xa[0] >= 0.0 { rgba.clone() } else { image::imageops::rotate180(rgba) }
            } else if xa[1] > 0.0 {
                image::imageops::rotate90(rgba)
            } else {
                image::imageops::rotate270(rgba)
            };
            let br = [tr[0] + bl[0] - tl[0], tr[1] + bl[1] - tl[1]];
            let xs = [tl[0], tr[0], bl[0], br[0]];
            let ys = [tl[1], tr[1], bl[1], br[1]];
            let x0 = xs.iter().cloned().fold(f64::MAX, f64::min);
            let x1 = xs.iter().cloned().fold(f64::MIN, f64::max);
            let y0 = ys.iter().cloned().fold(f64::MAX, f64::min);
            let y1 = ys.iter().cloned().fold(f64::MIN, f64::max);
            let (w, h) = img.dimensions();
            let mut bgra = Vec::with_capacity((w * h * 4) as usize);
            for p in img.pixels() {
                let a = p[3] as u32;
                let c = |v: u8| ((v as u32 * a + 255 * (255 - a)) / 255) as u8;
                bgra.extend_from_slice(&[c(p[2]), c(p[1]), c(p[0]), 0]);
            }
            unsafe {
                let mut bmi: BITMAPINFO = std::mem::zeroed();
                bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
                bmi.bmiHeader.biWidth = w as i32;
                bmi.bmiHeader.biHeight = -(h as i32); // top-down
                bmi.bmiHeader.biPlanes = 1;
                bmi.bmiHeader.biBitCount = 32;
                bmi.bmiHeader.biCompression = BI_RGB;
                SetStretchBltMode(self.hdc, HALFTONE);
                StretchDIBits(
                    self.hdc,
                    x0.round() as i32,
                    y0.round() as i32,
                    (x1 - x0).round() as i32,
                    (y1 - y0).round() as i32,
                    0,
                    0,
                    w as i32,
                    h as i32,
                    bgra.as_ptr() as *const _,
                    &bmi,
                    DIB_RGB_COLORS,
                    SRCCOPY,
                );
            }
        }
    }

    /// Shows the Windows print dialog and prints the chosen pages, each sheet fitted to the
    /// paper (turned 90° when its orientation differs). Ok(None) when cancelled.
    pub fn print_pages(pages: &[PageSrc], index: &FontIndex, doc_name: &str) -> Result<Option<usize>, String> {
        if pages.is_empty() {
            return Ok(Some(0));
        }
        let n = pages.len().min(u16::MAX as usize) as u16;
        let mut pd: PRINTDLGW = unsafe { std::mem::zeroed() };
        pd.lStructSize = std::mem::size_of::<PRINTDLGW>() as u32;
        // Start from the default printer's settings, with the paper turned to suit the sheets
        // (landscape when most pages are wider than tall), as Altium does.
        pd.Flags = PD_RETURNDEFAULT;
        if unsafe { PrintDlgW(&mut pd) } != 0 && !pd.hDevMode.is_null() {
            let wide_pages = pages.iter().filter(|p| { let a = p.area(); a.max[0] - a.min[0] > a.max[1] - a.min[1] }).count();
            unsafe {
                let dm = GlobalLock(pd.hDevMode) as *mut DEVMODEW;
                if !dm.is_null() {
                    (*dm).dmFields |= DM_ORIENTATION;
                    (*dm).Anonymous1.Anonymous1.dmOrientation = if wide_pages * 2 >= pages.len() { DMORIENT_LANDSCAPE } else { DMORIENT_PORTRAIT } as i16;
                    GlobalUnlock(pd.hDevMode);
                }
            }
        }
        pd.Flags = PD_RETURNDC | PD_NOSELECTION | PD_USEDEVMODECOPIESANDCOLLATE | if n > 1 { 0 } else { PD_NOPAGENUMS };
        pd.nMinPage = 1;
        pd.nMaxPage = n;
        pd.nFromPage = 1;
        pd.nToPage = n;
        pd.nCopies = 1;
        let ok = unsafe { PrintDlgW(&mut pd) };
        unsafe {
            if !pd.hDevMode.is_null() {
                GlobalFree(pd.hDevMode);
            }
            if !pd.hDevNames.is_null() {
                GlobalFree(pd.hDevNames);
            }
        }
        if ok == 0 {
            let err = unsafe { CommDlgExtendedError() };
            return if err == 0 { Ok(None) } else { Err(format!("print dialog failed (error {err:#x})")) };
        }
        let hdc = pd.hDC;
        if hdc.is_null() {
            return Err("the printer returned no device context".into());
        }
        let (from, to) = if pd.Flags & PD_PAGENUMS != 0 { (pd.nFromPage.max(1) as usize, (pd.nToPage as usize).min(pages.len())) } else { (1, pages.len()) };
        let result = print_to_dc(hdc, &pages[from - 1..to], index, doc_name, None);
        unsafe { DeleteDC(hdc) };
        result.map(Some)
    }
    /// Prints silently to a named printer (testing: "Microsoft Print to PDF" with `output`).
    pub fn print_to_printer(printer: &str, output: Option<&str>, pages: &[PageSrc], index: &FontIndex, doc_name: &str) -> Result<usize, String> {
        let name = wide(printer);
        let hdc = unsafe { CreateDCW(std::ptr::null(), name.as_ptr(), std::ptr::null(), std::ptr::null()) };
        if hdc.is_null() {
            return Err(format!("printer '{printer}' not found"));
        }
        let r = print_to_dc(hdc, pages, index, doc_name, output);
        unsafe { DeleteDC(hdc) };
        r
    }

    fn print_to_dc(hdc: HDC, pages: &[PageSrc], index: &FontIndex, doc_name: &str, output: Option<&str>) -> Result<usize, String> {
        let name = wide(doc_name);
        let out = output.map(wide);
        let di = DOCINFOW {
            cbSize: std::mem::size_of::<DOCINFOW>() as i32,
            lpszDocName: name.as_ptr(),
            lpszOutput: out.as_ref().map(|o| o.as_ptr()).unwrap_or(std::ptr::null()),
            lpszDatatype: std::ptr::null(),
            fwType: 0,
        };
        unsafe {
            if StartDocW(hdc, &di) <= 0 {
                return Err("could not start the print job".to_string());
            }
        }
        let (w, h, dpi) = unsafe { (GetDeviceCaps(hdc, HORZRES as i32) as f64, GetDeviceCaps(hdc, VERTRES as i32) as f64, GetDeviceCaps(hdc, LOGPIXELSX as i32) as f64) };
        let mut fonts = Fonts::new(index);
        let mut count = 0;
        for src in pages {
            let area = src.area();
            let landscape_sheet = area.max[0] - area.min[0] > area.max[1] - area.min[1];
            let rot = landscape_sheet != (w > h);
            let xf = Xf::fit(&area, w, h, rot, 0.98);
            unsafe {
                if StartPage(hdc) <= 0 {
                    EndDoc(hdc);
                    return Err("the printer refused a page".into());
                }
                // StartPage resets the DC on some drivers
                SetGraphicsMode(hdc, GM_ADVANCED);
                SetBkMode(hdc, TRANSPARENT as i32);
                SetTextAlign(hdc, TA_BASELINE | TA_LEFT);
                SetPolyFillMode(hdc, ALTERNATE);
            }
            let mut sf = GdiSurface { hdc, fonts: HashMap::new() };
            render_page(&mut sf, &mut fonts, src, &xf, (dpi * 0.3 / 72.0).max(1.0));
            for (_, f) in sf.fonts.drain() {
                unsafe { DeleteObject(f) };
            }
            unsafe { EndPage(hdc) };
            count += 1;
        }
        unsafe { EndDoc(hdc) };
        Ok(count)
    }
}
