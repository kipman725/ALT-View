//! Painting a scene into an egui painter.

use std::collections::{HashMap, HashSet};
use std::f32::consts::FRAC_PI_2;

use eframe::egui::{
    self, epaint::TextShape, text::CCursor, text::LayoutJob, Align, Color32, ColorImage, FontId, Mesh, Painter, Pos2, Rect,
    Shape as EShape, Stroke, TextFormat, TextureHandle, TextureOptions, Vec2,
};

use crate::doc::{DocKind, Document};
use crate::fonts::FontIndex;
use crate::scene::{em_units, just_frac, Prim, Scene, Shape, BB, NONE, P};

/// egui font size per em (calibrated: egui sizes fonts by ascent − descent, not by the em).
pub const EGUI_SIZE_PER_EM: f32 = 1.0;

#[derive(Clone, Copy, Debug)]
pub struct View {
    pub center: P,
    /// screen points per world unit
    pub zoom: f64,
}

impl View {
    pub fn to_screen(&self, r: Rect, p: P) -> Pos2 {
        let c = r.center();
        Pos2::new(c.x + ((p[0] - self.center[0]) * self.zoom) as f32, c.y - ((p[1] - self.center[1]) * self.zoom) as f32)
    }
    pub fn to_world(&self, r: Rect, s: Pos2) -> P {
        let c = r.center();
        [self.center[0] + (s.x - c.x) as f64 / self.zoom, self.center[1] - (s.y - c.y) as f64 / self.zoom]
    }
    pub fn world_rect(&self, r: Rect) -> BB {
        let a = self.to_world(r, r.left_bottom());
        let b = self.to_world(r, r.right_top());
        BB { min: a, max: b }
    }
    pub fn fit(r: Rect, bb: &BB, margin: f64) -> View {
        let w = (bb.max[0] - bb.min[0]).max(1.0);
        let h = (bb.max[1] - bb.min[1]).max(1.0);
        let zoom = ((r.width() as f64 / (w * margin)).min(r.height() as f64 / (h * margin))).clamp(MIN_ZOOM, MAX_ZOOM);
        View { center: [(bb.min[0] + bb.max[0]) / 2.0, (bb.min[1] + bb.max[1]) / 2.0], zoom }
    }
}

pub const MIN_ZOOM: f64 = 0.01;
pub const MAX_ZOOM: f64 = 40.0;

pub struct Highlight<'a> {
    pub members: &'a HashSet<u32>,
}

pub struct Painting<'a> {
    pub painter: &'a Painter,
    pub rect: Rect,
    pub view: View,
    pub doc: &'a Document,
    pub textures: &'a mut HashMap<String, Option<TextureHandle>>,
    pub highlight: Option<Highlight<'a>>,
    pub text_hits: &'a mut Vec<(usize, [Pos2; 4])>,
    pub fonts_ready: bool,
    pub bg: Color32,
}

fn sp(c: Color32, k: f32, bg: Color32) -> Color32 {
    // blend toward background (dim)
    let m = |a: u8, b: u8| (a as f32 * (1.0 - k) + b as f32 * k) as u8;
    Color32::from_rgba_unmultiplied(m(c.r(), bg.r()), m(c.g(), bg.g()), m(c.b(), bg.b()), c.a())
}

pub fn quantize(px: f32) -> f32 {
    let steps = 16.0;
    (2f32).powf((px.max(0.5).log2() * steps).round() / steps)
}

/// Parse `\` overbar markers: text without markers + per-char overbar flags.
pub fn overbar(text: &str) -> (String, Vec<bool>) {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut bars = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '\\' {
            i += 1;
            continue;
        }
        let barred = i + 1 < chars.len() && chars[i + 1] == '\\';
        out.push(c);
        bars.push(barred);
        i += 1;
    }
    (out, bars)
}

impl Painting<'_> {
    fn color(&self, prim: &Prim, c: Color32) -> Color32 {
        match &self.highlight {
            Some(h) => {
                let hit = (prim.sub != NONE && h.members.contains(&prim.sub)) || h.members.contains(&prim.obj);
                if hit { c } else { sp(c, 0.8, self.bg) }
            }
            None => c,
        }
    }

    fn pcolor(&self, prim: Option<&Prim>, c: Color32) -> Color32 {
        match prim {
            Some(p) => self.color(p, c),
            None => c,
        }
    }

    fn s(&self, p: P) -> Pos2 {
        self.view.to_screen(self.rect, p)
    }

    fn stroke_w(&self, w: f32) -> f32 {
        if w <= 0.0 { 1.0 } else { (w as f64 * self.view.zoom).max(1.0) as f32 }
    }

    pub fn draw_scene(&mut self, scene: &Scene) {
        let vis = self.view.world_rect(self.rect).grow(2.0);
        for (i, prim) in scene.prims.iter().enumerate() {
            if !prim.bb.intersects(&vis) {
                continue;
            }
            self.draw_prim(i, prim);
        }
    }

    fn draw_prim(&mut self, idx: usize, prim: &Prim) {
        self.draw_shape(idx, &prim.shape, Some(prim));
    }

    /// Draws one shape; `prim` (when given) decides net-highlight dimming.
    fn draw_shape(&mut self, idx: usize, shape: &Shape, prim: Option<&Prim>) {
        match shape {
            Shape::Line { pts, w, color, dash, closed } => {
                let c = self.pcolor(prim, *color);
                let mut sp: Vec<Pos2> = pts.iter().map(|p| self.s(*p)).collect();
                if *closed && sp.len() > 2 {
                    sp.push(sp[0]);
                }
                let stroke = Stroke::new(self.stroke_w(*w), c);
                if *dash == 0 {
                    if sp.len() == 2 {
                        self.painter.line_segment([sp[0], sp[1]], stroke);
                    } else {
                        self.painter.add(EShape::line(sp, stroke));
                    }
                } else {
                    let z = self.view.zoom as f32;
                    let (d, g) = match dash {
                        1 => (4.0 * z, 2.5 * z),
                        2 => (0.8 * z, 1.6 * z),
                        _ => (5.0 * z, 2.0 * z),
                    };
                    let (d, g) = (d.max(2.0), g.max(2.0));
                    for s in EShape::dashed_line(&sp, stroke, d, g) {
                        self.painter.add(s);
                    }
                }
            }
            Shape::Fill { pts, color } => {
                let c = self.pcolor(prim, *color);
                let sp: Vec<Pos2> = pts.iter().map(|p| self.s(*p)).collect();
                fill_polygon(self.painter, sp, c);
            }
            Shape::Text { pos, text, font, orient, just, color, mirror, overbar: ob } => {
                let c = self.pcolor(prim, *color);
                self.draw_text(idx, *pos, text, *font, *orient, *just, c, *mirror, *ob);
            }
            Shape::TextBox { min, max, text, font, color, align, wrap, clip, margin } => {
                let c = self.pcolor(prim, *color);
                self.draw_textbox(*min, *max, text, *font, c, *align, *wrap, *clip, *margin);
            }
            Shape::Image { min, max, key } => {
                let r = Rect::from_two_pos(self.s(*min), self.s(*max));
                let tex = self.texture(key);
                match tex {
                    Some(t) => {
                        let tint = self.pcolor(prim, Color32::WHITE);
                        self.painter.image(t.id(), r, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), tint);
                    }
                    None => {
                        let st = Stroke::new(1.0, Color32::GRAY);
                        self.painter.rect_stroke(r, 0.0, st, egui::StrokeKind::Middle);
                        self.painter.line_segment([r.left_top(), r.right_bottom()], st);
                        self.painter.line_segment([r.right_top(), r.left_bottom()], st);
                    }
                }
            }
        }
    }

    fn texture(&mut self, key: &str) -> Option<TextureHandle> {
        if let Some(t) = self.textures.get(key) {
            return t.clone();
        }
        let tex = self.doc.images.get(key).and_then(|data| {
            let img = image::load_from_memory_with_format(data, image::ImageFormat::Bmp).ok()?;
            let rgba = img.to_rgba8();
            let size = [rgba.width() as usize, rgba.height() as usize];
            let ci = ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
            Some(self.painter.ctx().load_texture(format!("img:{key}"), ci, TextureOptions::LINEAR))
        });
        self.textures.insert(key.to_string(), tex.clone());
        tex
    }

    /// egui family, em in world units and underline of an Altium font.
    fn family(&self, font: i64) -> (egui::FontFamily, f32, bool) {
        let f = self.doc.font(font);
        let em = em_units(f.size) / crate::fonts::cell(&f.name, f.bold, f.italic);
        (FontIndex::family(&f.name, f.bold, f.italic), em as f32, f.underline)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw_text(&mut self, idx: usize, pos: P, text: &str, font: i64, orient: u8, just: u8, color: Color32, mirror: bool, ob: bool) {
        if !self.fonts_ready {
            return;
        }
        let (fam, size, underline) = self.family(font);
        let em_px = size * self.view.zoom as f32;
        let anchor = self.s(pos);
        let (disp, bars) = if ob { overbar(text) } else { (text.to_string(), vec![]) };
        if em_px < 2.5 {
            // too small to read: a faint bar like Altium's greeking
            let w = disp.chars().count() as f32 * em_px * 0.5;
            if w >= 1.0 {
                let ang = -(orient as f32) * FRAC_PI_2;
                let (ax, _) = just_frac(just, mirror);
                let dir = Vec2::new(ang.cos(), ang.sin());
                let a = anchor - dir * (ax as f32 * w);
                self.painter.line_segment([a, a + dir * w], Stroke::new(1.0, color.gamma_multiply(0.5)));
            }
            return;
        }
        let size_q = quantize(em_px * EGUI_SIZE_PER_EM);
        let mut job = LayoutJob::default();
        let mut tf = TextFormat { font_id: FontId::new(size_q, fam), color, ..Default::default() };
        if underline {
            tf.underline = Stroke::new((size_q / 14.0).max(1.0), color);
        }
        job.append(&disp, 0.0, tf);
        let galley = self.painter.layout_job(job);
        let sz = galley.size();
        let (ax, ay) = just_frac(just, mirror);
        let local = Vec2::new(ax as f32 * sz.x, ay as f32 * sz.y);
        let ang = -(orient as f32) * FRAC_PI_2;
        let rotv = |v: Vec2| Vec2::new(v.x * ang.cos() - v.y * ang.sin(), v.x * ang.sin() + v.y * ang.cos());
        let tl = anchor - rotv(local);
        // overbars
        if bars.iter().any(|&b| b) {
            let st = Stroke::new((size_q / 16.0).max(1.0), color);
            let y = galley.rows.first().map(|r| r.rect().top()).unwrap_or(0.0) + sz.y * 0.12;
            let mut i = 0;
            while i < bars.len() {
                if bars[i] {
                    let s = i;
                    while i < bars.len() && bars[i] {
                        i += 1;
                    }
                    let x0 = galley.pos_from_cursor(CCursor::new(s)).min.x;
                    let x1 = galley.pos_from_cursor(CCursor::new(i)).min.x;
                    let a = tl + rotv(Vec2::new(x0, y));
                    let b = tl + rotv(Vec2::new(x1, y));
                    self.painter.line_segment([a, b], st);
                } else {
                    i += 1;
                }
            }
        }
        let corners = [tl, tl + rotv(Vec2::new(sz.x, 0.0)), tl + rotv(sz), tl + rotv(Vec2::new(0.0, sz.y))];
        self.text_hits.push((idx, corners));
        self.painter.add(TextShape::new(tl, galley, color).with_angle(ang));
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_textbox(&mut self, min: P, max: P, text: &str, font: i64, color: Color32, align: u8, wrap: bool, clip: bool, margin: f64) {
        if !self.fonts_ready {
            return;
        }
        let (fam, size, underline) = self.family(font);
        let em_px = size * self.view.zoom as f32;
        if em_px < 2.5 {
            return;
        }
        let r = Rect::from_two_pos(self.s(min), self.s(max));
        let m = (margin * self.view.zoom) as f32;
        let inner = r.shrink(m.min(r.width() / 2.0).min(r.height() / 2.0));
        let size_q = quantize(em_px * EGUI_SIZE_PER_EM);
        let mut job = LayoutJob::default();
        let mut tf = TextFormat { font_id: FontId::new(size_q, fam), color, ..Default::default() };
        if underline {
            tf.underline = Stroke::new((size_q / 14.0).max(1.0), color);
        }
        job.append(text, 0.0, tf);
        job.wrap.max_width = if wrap { inner.width().max(1.0) } else { f32::INFINITY };
        let (halign, x) = match align {
            1 => (Align::LEFT, inner.left()),
            2 => (Align::RIGHT, inner.right()),
            _ => (Align::Center, inner.center().x),
        };
        job.halign = halign;
        let galley = self.painter.layout_job(job);
        let pos = Pos2::new(x, inner.top());
        if clip {
            let p = self.painter.with_clip_rect(inner.intersect(self.painter.clip_rect()));
            p.galley(pos, galley, color);
        } else {
            self.painter.galley(pos, galley, color);
        }
    }

    // ---------- sheet frame ----------

    pub fn draw_sheet(&mut self, show_grid: bool) {
        let p = &self.doc.sheet;
        let area = p.color_or("AreaColor", 16777215);
        if self.doc.kind == DocKind::Library {
            self.painter.rect_filled(self.rect, 0.0, area);
            if show_grid {
                let g = self.grid_size();
                self.grid(self.view.world_rect(self.rect), g, area);
            }
            // origin cross-hair
            let o = self.s([0.0, 0.0]);
            let c = Color32::from_rgb(60, 60, 60);
            if self.rect.x_range().contains(o.x) {
                self.painter.line_segment([Pos2::new(o.x, self.rect.top()), Pos2::new(o.x, self.rect.bottom())], Stroke::new(1.0, c));
            }
            if self.rect.y_range().contains(o.y) {
                self.painter.line_segment([Pos2::new(self.rect.left(), o.y), Pos2::new(self.rect.right(), o.y)], Stroke::new(1.0, c));
            }
            return;
        }
        let g = sheet_geom(self.doc);
        let sheet = BB { min: [0.0, 0.0], max: [g.w, g.h] };
        let r = Rect::from_two_pos(self.s(sheet.min), self.s(sheet.max));
        // shadow
        self.painter.rect_filled(r.translate(Vec2::new(4.0, 4.0)), 0.0, Color32::from_black_alpha(60));
        self.painter.rect_filled(r, 0.0, area);
        if show_grid {
            let gs = self.grid_size();
            let vis = self.view.world_rect(self.rect);
            let bb = BB { min: [vis.min[0].max(0.0), vis.min[1].max(0.0)], max: [vis.max[0].min(g.w), vis.max[1].min(g.h)] };
            if bb.is_valid() {
                self.grid(bb, gs, area);
            }
        }
        for shape in frame_shapes(self.doc) {
            self.draw_shape(usize::MAX, &shape, None);
        }
    }

    fn grid_size(&self) -> f64 {
        let mut g = self.doc.sheet.coord("VisibleGridSize");
        if g <= 0.0 {
            g = 10.0;
        }
        g
    }

    fn grid(&self, bb: BB, g: f64, area: Color32) {
        let mut step = g;
        while step * self.view.zoom < 6.0 {
            step *= 10.0;
            if step > 1e6 {
                return;
            }
        }
        let lum = (area.r() as u32 + area.g() as u32 + area.b() as u32) / 3;
        let col = if lum > 128 { Color32::from_rgba_unmultiplied(0, 0, 0, 22) } else { Color32::from_rgba_unmultiplied(255, 255, 255, 22) };
        let st = Stroke::new(1.0, col);
        let x0 = (bb.min[0] / step).ceil() as i64;
        let x1 = (bb.max[0] / step).floor() as i64;
        let y0 = (bb.min[1] / step).ceil() as i64;
        let y1 = (bb.max[1] / step).floor() as i64;
        if (x1 - x0) > 2000 || (y1 - y0) > 2000 {
            return;
        }
        let top = self.s([0.0, bb.max[1]]).y;
        let bot = self.s([0.0, bb.min[1]]).y;
        let left = self.s([bb.min[0], 0.0]).x;
        let right = self.s([bb.max[0], 0.0]).x;
        for i in x0..=x1 {
            let x = self.s([i as f64 * step, 0.0]).x;
            self.painter.line_segment([Pos2::new(x, top), Pos2::new(x, bot)], st);
        }
        for j in y0..=y1 {
            let y = self.s([0.0, j as f64 * step]).y;
            self.painter.line_segment([Pos2::new(left, y), Pos2::new(right, y)], st);
        }
    }

    pub fn overlay_obj(&self, bb: &BB, sel: bool) {
        let r = Rect::from_two_pos(self.s(bb.min), self.s(bb.max)).expand(3.0);
        if sel {
            self.painter.rect_filled(r, 0.0, Color32::from_rgba_unmultiplied(0, 150, 255, 28));
            let pts = vec![r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
            for s in EShape::dashed_line(&pts, Stroke::new(1.5, Color32::from_rgb(0, 140, 255)), 5.0, 3.0) {
                self.painter.add(s);
            }
            for c in [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom()] {
                self.painter.rect_filled(Rect::from_center_size(c, Vec2::splat(5.0)), 0.0, Color32::from_rgb(0, 140, 255));
            }
        } else {
            self.painter.rect_stroke(r, 0.0, Stroke::new(1.0, Color32::from_rgba_unmultiplied(0, 140, 255, 160)), egui::StrokeKind::Middle);
        }
    }
}

/// Sheet border, reference zones and the standard title block as plain shapes (world units),
/// shared by the screen, PDF export and printing. Empty for libraries.
pub fn frame_shapes(doc: &Document) -> Vec<Shape> {
    let mut out = Vec::new();
    if doc.kind == DocKind::Library {
        return out;
    }
    let g = sheet_geom(doc);
    let black = Color32::BLACK;
    let font = doc.system_font();
    let rect = |out: &mut Vec<Shape>, a: P, b: P| {
        out.push(Shape::Line { pts: vec![a, [b[0], a[1]], b, [a[0], b[1]]], w: 0.0, color: black, dash: 0, closed: true })
    };
    let seg = |out: &mut Vec<Shape>, a: P, b: P| out.push(Shape::Line { pts: vec![a, b], w: 0.0, color: black, dash: 0, closed: false });
    let text = |out: &mut Vec<Shape>, pos: P, t: String, just: u8| {
        if !t.is_empty() {
            out.push(Shape::Text { pos, text: t, font, orient: 0, just, color: black, mirror: false, overbar: false })
        }
    };
    // §6.31.6: `BorderOn` only draws the page and inner rectangles; zones and title block do not
    // depend on it. With zones hidden the margin is 0, so the title block sits in the page corner.
    let m = if g.zones { g.margin } else { 0.0 };
    if g.border {
        rect(&mut out, [0.0, 0.0], [g.w, g.h]);
        if g.zones {
            rect(&mut out, [m, m], [g.w - m, g.h - m]);
        }
    }
    if g.zones {
        for i in 0..g.xz {
            // §6.31.6: the zones divide the whole sheet width, not the inner rectangle
            let x0 = g.w * i as f64 / g.xz as f64;
            let x1 = g.w * (i + 1) as f64 / g.xz as f64;
            if i > 0 {
                seg(&mut out, [x0, 0.0], [x0, m]);
                seg(&mut out, [x0, g.h - m], [x0, g.h]);
            }
            let cx = (x0 + x1) / 2.0;
            text(&mut out, [cx, m / 2.0], format!("{}", i + 1), 4);
            text(&mut out, [cx, g.h - m / 2.0], format!("{}", i + 1), 4);
        }
        for j in 0..g.yz {
            // letters from the top
            let y1 = g.h - g.h * j as f64 / g.yz as f64;
            let y0 = g.h - g.h * (j + 1) as f64 / g.yz as f64;
            if j > 0 {
                seg(&mut out, [0.0, y1], [m, y1]);
                seg(&mut out, [g.w - m, y1], [g.w, y1]);
            }
            let lab = ((b'A' + (j % 26) as u8) as char).to_string();
            let cy = (y0 + y1) / 2.0;
            text(&mut out, [m / 2.0, cy], lab.clone(), 4);
            text(&mut out, [g.w - m / 2.0, cy], lab, 4);
        }
    }
    if g.title && g.ansi {
        // ANSI title block (`DocumentBorderStyle=1`), 625 x 175 units, lines and texts as §6.31.6
        let (x1, y0) = (g.w - m, m);
        let x = |d: f64| x1 - d;
        seg(&mut out, [x(625.0), y0 + 175.0], [x1, y0 + 175.0]);
        seg(&mut out, [x(625.0), y0], [x(625.0), y0 + 175.0]);
        seg(&mut out, [x(425.0), y0], [x(425.0), y0 + 175.0]);
        for dy in [25.0, 63.0, 125.0] {
            seg(&mut out, [x(425.0), y0 + dy], [x1, y0 + dy]);
        }
        for dx in [387.0, 276.0, 36.0] {
            seg(&mut out, [x(dx), y0 + 25.0], [x(dx), y0 + 63.0]);
        }
        for dx in [325.0, 175.0] {
            seg(&mut out, [x(dx), y0], [x(dx), y0 + 25.0]);
        }
        let mut lab = |xx: f64, y: f64, t: String| text(&mut out, [xx + 5.0, y + 0.1], t, 0);
        lab(x(425.0), y0 + 53.0, "Size".into());
        lab(x(425.0), y0 + 40.0, g.size_name.clone());
        lab(x(387.0), y0 + 53.0, "FCSM No.".into());
        lab(x(276.0), y0 + 53.0, "DWG No.".into());
        lab(x(36.0), y0 + 53.0, "Rev".into());
        lab(x(425.0), y0 + 15.0, "Scale".into());
        lab(x(175.0), y0 + 15.0, "Sheet".into());
    } else if g.title {
        let p = &doc.params;
        let get = |k: &str| p.get(k).filter(|v| v.as_str() != "*").cloned().unwrap_or_default();
        // "Standard" title block (§6.31.6): 350 x 80 units in the bottom-right corner.
        // Rows from the bottom: File / Drawn By (10), Date / Sheet (10), Size / Number / Revision (30), Title (30).
        let x1 = g.w - m;
        let y0 = m;
        let x0 = x1 - 350.0;
        let rows = [y0, y0 + 10.0, y0 + 20.0, y0 + 50.0, y0 + 80.0];
        // only the top and left edges are its own: the inner rectangle closes the block (§6.31.6)
        seg(&mut out, [x0, rows[4]], [x1, rows[4]]);
        seg(&mut out, [x0, rows[0]], [x0, rows[4]]);
        for y in &rows[1..4] {
            seg(&mut out, [x0, *y], [x1, *y]);
        }
        seg(&mut out, [x0 + 50.0, rows[2]], [x0 + 50.0, rows[3]]);
        seg(&mut out, [x0 + 250.0, rows[2]], [x0 + 250.0, rows[3]]);
        seg(&mut out, [x0 + 200.0, rows[0]], [x0 + 200.0, rows[2]]);
        // Texts as §6.31.6: labels 5 units right of their column's line, cell bottoms at y0 + 70
        // (Title), y0 + 40 (Size, Number, Revision), y0 + 10 (Date, Sheet) and y0 (File, Drawn By);
        // the size name at (x0 + 10, y0 + 25), date and file at x0 + 50. The places of the title,
        // number, revision and drawn-by values are unresolved (§11): the viewer puts them 5 units
        // right of and above their label's row line.
        let mut lab = |x: f64, y: f64, t: String| text(&mut out, [x + 5.0, y + 0.1], t, 0);
        lab(x0, rows[4] - 10.0, "Title".into());
        lab(x0 + 5.0, rows[3] + 5.0, get("title"));
        lab(x0, rows[3] - 10.0, "Size".into());
        lab(x0 + 5.0, rows[2] + 5.0, g.size_name.clone());
        lab(x0 + 50.0, rows[3] - 10.0, "Number".into());
        lab(x0 + 55.0, rows[2] + 5.0, get("documentnumber"));
        lab(x0 + 250.0, rows[3] - 10.0, "Revision".into());
        lab(x0 + 255.0, rows[2] + 5.0, get("revision"));
        let date = { let d = get("date"); if d.is_empty() { get("currentdate") } else { d } };
        let date = if date.is_empty() { crate::scene::today() } else { date };
        lab(x0, rows[1], "Date:".into());
        lab(x0 + 45.0, rows[1], date);
        // §6.31.6: the sheet numbers stay blank unless a project numbers the sheets
        lab(x0 + 200.0, rows[1], format!("Sheet {:>3} of {}", get("sheetnumber"), get("sheettotal")));
        lab(x0, rows[0], "File:".into());
        lab(x0 + 45.0, rows[0], compact_path(&doc.path, &doc.name));
        lab(x0 + 200.0, rows[0], "Drawn By:".into());
        lab(x0 + 245.0, rows[0], get("drawnby"));
    }
    out
}

/// The title block's File field (§6.31.6): the full path, or a long one shortened to
/// `C:\\first folder\\..\\name` (the length at which to shorten is the viewer's choice).
fn compact_path(path: &std::path::Path, name: &str) -> String {
    let full = path.display().to_string();
    if full.chars().count() <= 36 {
        return full;
    }
    let parts: Vec<&str> = full.split(['\\', '/']).collect();
    if parts.len() > 3 {
        let c = format!("{}\\{}\\..\\{}", parts[0], parts[1], name);
        if c.chars().count() <= 40 {
            return c;
        }
    }
    name.to_string()
}

pub struct SheetGeom {
    pub w: f64,
    pub h: f64,
    pub margin: f64,
    pub xz: i64,
    pub yz: i64,
    pub border: bool,
    pub title: bool,
    pub zones: bool,
    /// ANSI title block (`DocumentBorderStyle=1`) instead of the standard one.
    pub ansi: bool,
    pub size_name: String,
}

/// Name, size, zones (x, y) and margin, from the table of §6.31.3 (indexed by `SheetStyle`).
const SHEETS: [(&str, f64, f64, i64, i64, f64); 18] = [
    ("A4", 1150.0, 760.0, 4, 4, 20.0),
    ("A3", 1550.0, 1110.0, 8, 4, 20.0),
    ("A2", 2230.0, 1570.0, 8, 4, 30.0),
    ("A1", 3150.0, 2230.0, 8, 6, 30.0),
    ("A0", 4460.0, 3150.0, 16, 4, 40.0),
    ("A", 950.0, 750.0, 4, 4, 20.0),
    ("B", 1500.0, 950.0, 6, 4, 20.0),
    ("C", 2000.0, 1500.0, 6, 4, 30.0),
    ("D", 3200.0, 2000.0, 8, 4, 30.0),
    ("E", 4200.0, 3200.0, 16, 4, 40.0),
    ("Letter", 1100.0, 850.0, 4, 4, 20.0),
    ("Legal", 1400.0, 850.0, 5, 4, 20.0),
    ("Tabloid", 1700.0, 1100.0, 6, 4, 20.0),
    ("OrCAD A", 990.0, 790.0, 4, 4, 20.0),
    ("OrCAD B", 1540.0, 990.0, 6, 4, 30.0),
    ("OrCAD C", 2060.0, 1560.0, 6, 4, 30.0),
    ("OrCAD D", 3260.0, 2060.0, 8, 4, 30.0),
    ("OrCAD E", 4280.0, 3280.0, 10, 5, 30.0),
];

pub fn sheet_geom(doc: &Document) -> SheetGeom {
    let p = &doc.sheet;
    let style = p.int("SheetStyle").clamp(0, 17) as usize;
    let (name, mut w, mut h, mut xz, mut yz, mut m) = SHEETS[style];
    let size_name = name.to_string();
    if p.bool("UseCustomSheet") {
        w = p.coord("CustomX");
        h = p.coord("CustomY");
        // §6.31: absent keys are 0 (only a new sheet writes 6, 4 and 20)
        xz = p.int("CustomXZones").max(0);
        yz = p.int("CustomYZones").max(0);
        m = p.coord("CustomMarginWidth");
        // §6.31.6: the size field keeps the `SheetStyle` name on a custom sheet (absent: "A4")
    } else if p.int("WorkspaceOrientation") == 1 {
        std::mem::swap(&mut w, &mut h);
        std::mem::swap(&mut xz, &mut yz);
    }
    SheetGeom {
        w: w.max(10.0),
        h: h.max(10.0),
        margin: m,
        xz,
        yz,
        border: p.bool("BorderOn"),
        title: p.bool("TitleBlockOn"),
        zones: !p.bool("ReferenceZonesOn"),
        ansi: p.int("DocumentBorderStyle") == 1,
        size_name,
    }
}

/// Fill a simple polygon (convex fast path, ear clipping otherwise).
pub fn fill_polygon(painter: &Painter, pts: Vec<Pos2>, color: Color32) {
    let mut pts = pts;
    if pts.len() > 3 && pts.first() == pts.last() {
        pts.pop();
    }
    if pts.len() < 3 {
        return;
    }
    if is_convex(&pts) {
        painter.add(EShape::convex_polygon(pts, color, Stroke::NONE));
        return;
    }
    let tris = earclip(&pts);
    let mut mesh = Mesh::default();
    for p in &pts {
        mesh.colored_vertex(*p, color);
    }
    for t in tris {
        mesh.add_triangle(t[0] as u32, t[1] as u32, t[2] as u32);
    }
    painter.add(EShape::mesh(mesh));
}

fn cross(o: Pos2, a: Pos2, b: Pos2) -> f32 {
    (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x)
}

fn is_convex(p: &[Pos2]) -> bool {
    let n = p.len();
    let mut sign = 0.0f32;
    for i in 0..n {
        let c = cross(p[i], p[(i + 1) % n], p[(i + 2) % n]);
        if c.abs() < 1e-6 {
            continue;
        }
        if sign == 0.0 {
            sign = c.signum();
        } else if c.signum() != sign {
            return false;
        }
    }
    true
}

fn earclip(p: &[Pos2]) -> Vec<[usize; 3]> {
    let n = p.len();
    let mut idx: Vec<usize> = (0..n).collect();
    let area: f32 = (0..n).map(|i| { let a = p[i]; let b = p[(i + 1) % n]; a.x * b.y - b.x * a.y }).sum();
    if area < 0.0 {
        idx.reverse();
    }
    let mut out = Vec::new();
    let mut guard = 0;
    while idx.len() > 3 && guard < n * n {
        guard += 1;
        let m = idx.len();
        let mut clipped = false;
        for i in 0..m {
            let (a, b, c) = (idx[(i + m - 1) % m], idx[i], idx[(i + 1) % m]);
            if cross(p[a], p[b], p[c]) <= 0.0 {
                continue;
            }
            let inside = idx.iter().any(|&k| {
                k != a && k != b && k != c && cross(p[a], p[b], p[k]) > 0.0 && cross(p[b], p[c], p[k]) > 0.0 && cross(p[c], p[a], p[k]) > 0.0
            });
            if inside {
                continue;
            }
            out.push([a, b, c]);
            idx.remove(i);
            clipped = true;
            break;
        }
        if !clipped {
            break;
        }
    }
    if idx.len() == 3 {
        out.push([idx[0], idx[1], idx[2]]);
    }
    out
}

/// Distance from a point to a segment.
pub fn seg_dist(p: P, a: P, b: P) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let l2 = dx * dx + dy * dy;
    let t = if l2 > 0.0 { (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / l2).clamp(0.0, 1.0) } else { 0.0 };
    let (x, y) = (a[0] + t * dx - p[0], a[1] + t * dy - p[1]);
    (x * x + y * y).sqrt()
}

pub fn point_in_poly(p: P, poly: &[P]) -> bool {
    let mut inside = false;
    let n = poly.len();
    let mut j = n.wrapping_sub(1);
    for i in 0..n {
        let (a, b) = (poly[i], poly[j]);
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] {
            inside = !inside;
        }
        j = i;
    }
    inside
}

pub fn point_in_quad(p: Pos2, q: &[Pos2; 4]) -> bool {
    let s: Vec<f32> = (0..4).map(|i| cross(q[i], q[(i + 1) % 4], p)).collect();
    s.iter().all(|&v| v >= 0.0) || s.iter().all(|&v| v <= 0.0)
}
