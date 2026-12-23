//! Viewer UI: document tabs, panels, canvas with Altium-like navigation.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use eframe::egui::{
    self, Align, Color32, CursorIcon, Key, Layout, Modifiers, MouseWheelUnit, PointerButton, Pos2, Rect, RichText, Sense, Stroke,
    TextureHandle, Vec2,
};

use crate::doc::{DocKind, Document};
use crate::export;
use crate::draw::{self, point_in_poly, point_in_quad, seg_dist, sheet_geom, Highlight, Painting, View, MAX_ZOOM, MIN_ZOOM};
use crate::fonts::FontIndex;
use crate::net::{self, natord, Net};
use crate::scene::{self, plain_overbar, Scene, Settings, Shape, BB, NONE, P};

const WORKSPACE: Color32 = Color32::from_rgb(92, 96, 104);
const ELEC: [&str; 8] = ["Input", "I/O", "Output", "Open Collector", "Passive", "HiZ", "Open Emitter", "Power"];

pub struct DocTab {
    pub doc: Document,
    pub scene: Scene,
    pub nets: Vec<Net>,
    pub view: Option<View>,
    pub sel: Vec<u32>,
    pub sel_sub: u32,
    pub hover: Option<(u32, u32)>,
    pub highlight: Option<(HashSet<u32>, String)>,
    pub lib_sel: usize,
    pub lib_part: u32,
    pub lib_mode: u32,
    pub textures: HashMap<String, Option<TextureHandle>>,
    pub text_hits: Vec<(usize, [Pos2; 4])>,
    pub rect: Rect,
    pub filter: String,
    pub drag_start: Option<Pos2>,
    pub find_pos: usize,
}

impl DocTab {
    fn new(doc: Document, st: &Settings) -> Self {
        let mut t = DocTab {
            doc,
            scene: Scene::default(),
            nets: vec![],
            view: None,
            sel: vec![],
            sel_sub: NONE,
            hover: None,
            highlight: None,
            lib_sel: 0,
            lib_part: 1,
            lib_mode: 0,
            textures: HashMap::new(),
            text_hits: vec![],
            rect: Rect::NOTHING,
            filter: String::new(),
            drag_start: None,
            find_pos: 0,
        };
        t.rebuild(st);
        t
    }

    fn rebuild(&mut self, st: &Settings) {
        self.sel.clear();
        self.sel_sub = NONE;
        self.hover = None;
        self.highlight = None;
        match self.doc.kind {
            DocKind::Sheet => {
                self.scene = scene::build_sheet(&self.doc, st);
                self.nets = net::compute(&mut self.scene);
            }
            DocKind::Library => {
                self.scene = scene::build_lib(&self.doc, self.lib_sel, self.lib_part, self.lib_mode, st);
                self.nets.clear();
            }
        }
    }

    fn doc_bb(&self) -> BB {
        match self.doc.kind {
            DocKind::Sheet => {
                let g = sheet_geom(&self.doc);
                BB { min: [0.0, 0.0], max: [g.w, g.h] }
            }
            DocKind::Library => self.scene.bb.unwrap_or(BB { min: [-50.0, -50.0], max: [50.0, 50.0] }).grow(20.0),
        }
    }

    fn fit_doc(&mut self) {
        if self.rect.is_positive() {
            self.view = Some(View::fit(self.rect, &self.doc_bb(), 1.06));
        } else {
            self.view = None;
        }
    }

    fn fit_all(&mut self) {
        if let Some(bb) = self.scene.bb {
            self.view = Some(View::fit(self.rect, &bb.grow(5.0), 1.1));
        }
    }

    fn zoom_to(&mut self, bb: BB) {
        let Some(v) = self.view else { return };
        let fit = View::fit(self.rect, &bb.grow(30.0), 1.2);
        let zoom = fit.zoom.min(v.zoom.max(fit.zoom.min(3.0)));
        self.view = Some(View { center: fit.center, zoom });
    }

    /// Hit test at a screen position: (obj, sub).
    fn hit(&self, s: Pos2) -> Option<(u32, u32)> {
        let v = self.view?;
        let wp = v.to_world(self.rect, s);
        let tol = 4.0 / v.zoom;
        for (i, prim) in self.scene.prims.iter().enumerate().rev() {
            if !prim.bb.grow(tol).contains(wp) {
                continue;
            }
            let hit = match &prim.shape {
                Shape::Line { pts, w, closed, .. } => {
                    let lim = tol + *w as f64 / 2.0;
                    let mut h = pts.windows(2).any(|s| seg_dist(wp, s[0], s[1]) <= lim);
                    if *closed && pts.len() > 2 {
                        h |= seg_dist(wp, pts[pts.len() - 1], pts[0]) <= lim;
                    }
                    h
                }
                Shape::Fill { pts, .. } => point_in_poly(wp, pts),
                Shape::Text { .. } => match self.text_hits.iter().find(|(k, _)| *k == i) {
                    Some((_, q)) => point_in_quad(s, q),
                    None => true,
                },
                _ => true,
            };
            if hit {
                return Some((prim.obj, prim.sub));
            }
        }
        None
    }

    fn select_hit(&mut self, h: Option<(u32, u32)>, toggle: bool) {
        match h {
            Some((o, s)) => {
                if toggle {
                    if let Some(k) = self.sel.iter().position(|&x| x == o) {
                        self.sel.remove(k);
                    } else {
                        self.sel.push(o);
                    }
                } else {
                    self.sel = vec![o];
                }
                self.sel_sub = s;
            }
            None => {
                if !toggle {
                    self.sel.clear();
                    self.sel_sub = NONE;
                }
            }
        }
    }

    fn highlight_net(&mut self, ni: u32) {
        if let Some(n) = self.nets.get(ni as usize) {
            let set: HashSet<u32> = n.objs.iter().copied().collect();
            self.highlight = Some((set, n.name.clone()));
        }
    }

    fn net_of_hit(&self, h: (u32, u32)) -> u32 {
        let (o, s) = h;
        if s != NONE {
            let n = self.scene.objs[s as usize].net;
            if n != NONE {
                return n;
            }
        }
        self.scene.objs.get(o as usize).map(|x| x.net).unwrap_or(NONE)
    }

    /// Net of the wire or bus passing through `p` (a directive's hot spot), if any.
    fn net_at(&self, p: P) -> u32 {
        let recs = self.recs();
        for o in &self.scene.objs {
            if o.net == NONE || !matches!(o.kind, "Wire" | "Bus") {
                continue;
            }
            let pts = recs[o.rec].p.points();
            if pts.windows(2).any(|s| seg_dist(p, s[0], s[1]) < 0.05) {
                return o.net;
            }
        }
        NONE
    }

    fn recs(&self) -> &[crate::doc::Rec] {
        match self.doc.kind {
            DocKind::Sheet => &self.doc.recs,
            DocKind::Library => self.doc.lib.get(self.lib_sel).map(|c| c.recs.as_slice()).unwrap_or(&[]),
        }
    }

    fn describe(&self, h: (u32, u32)) -> String {
        let (o, s) = h;
        let ob = &self.scene.objs[o as usize];
        let mut t = format!("{} {}", ob.kind, ob.label);
        if s != NONE {
            let so = &self.scene.objs[s as usize];
            t = format!("{}  ›  {} {}", t, so.kind, so.label);
            if so.kind == "Pin" {
                let p = &self.recs()[so.rec].p;
                let e = p.int("Electrical").clamp(0, 7) as usize;
                t.push_str(&format!("  [{}]", ELEC[e]));
            }
        }
        let n = self.net_of_hit(h);
        if n != NONE {
            t.push_str(&format!("   Net: {}", self.nets[n as usize].name));
        }
        t
    }
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum LeftTab {
    Projects,
    Navigator,
    Library,
}

pub struct App {
    tabs: Vec<DocTab>,
    active: usize,
    fonts: FontIndex,
    fonts_wait: u32,
    show_grid: bool,
    show_pin_dir: bool,
    show_left: bool,
    show_props: bool,
    left_tab: LeftTab,
    find: String,
    focus_find: bool,
    key_prefix: Option<(char, f64)>,
    errors: Vec<String>,
    /// Last export/print result, shown in the status bar.
    notice: Option<String>,
    show_help: bool,
    cursor_world: Option<P>,
    shot: Option<Shot>,
}

/// Automated screenshot (`--screenshot`), used for testing.
pub struct Shot {
    pub path: PathBuf,
    pub frames: u32,
    pub view: Option<(f64, f64, f64)>,
    pub comp: Option<usize>,
    pub part: u32,
    pub select: Option<String>,
    pub highlight: Option<String>,
    pub size: Option<(f32, f32)>,
    pub result: std::sync::Arc<std::sync::Mutex<Option<std::sync::Arc<egui::ColorImage>>>>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, files: Vec<PathBuf>, shot: Option<Shot>) -> Self {
        cc.egui_ctx.set_theme(egui::Theme::Dark);
        cc.egui_ctx.global_style_mut(|s| s.spacing.item_spacing = Vec2::new(6.0, 4.0));
        let mut app = App {
            tabs: vec![],
            active: 0,
            fonts: FontIndex::new(),
            fonts_wait: 0,
            show_grid: true,
            show_pin_dir: true,
            show_left: true,
            show_props: true,
            left_tab: LeftTab::Projects,
            find: String::new(),
            focus_find: false,
            key_prefix: None,
            errors: vec![],
            notice: None,
            show_help: false,
            cursor_world: None,
            shot,
        };
        for f in files {
            app.open(&cc.egui_ctx, &f);
        }
        app
    }

    fn settings(&self) -> Settings {
        Settings { show_pin_dir: self.show_pin_dir }
    }

    pub fn open(&mut self, ctx: &egui::Context, path: &Path) {
        if let Some(i) = self.tabs.iter().position(|t| t.doc.path == path) {
            self.active = i;
            return;
        }
        match Document::load(path) {
            Ok(doc) => {
                let fonts: Vec<(String, bool, bool)> = doc.fonts.iter().map(|f| (f.name.clone(), f.bold, f.italic)).collect();
                let cjk = doc_has_cjk(&doc);
                if self.fonts.ensure(ctx, &fonts, cjk) {
                    self.fonts_wait = 2;
                }
                let kind = doc.kind;
                self.tabs.push(DocTab::new(doc, &self.settings()));
                self.active = self.tabs.len() - 1;
                self.left_tab = if kind == DocKind::Library { LeftTab::Library } else { LeftTab::Navigator };
            }
            Err(e) => self.errors.push(format!("{}: {e}", path.display())),
        }
    }

    fn open_dialog(&mut self, ctx: &egui::Context) {
        let files = rfd::FileDialog::new()
            .add_filter("Altium schematic", &["SchDoc", "schdoc", "SchLib", "schlib"])
            .add_filter("All files", &["*"])
            .pick_files();
        if let Some(fs) = files {
            for f in fs {
                self.open(ctx, &f);
            }
        }
    }

    fn close(&mut self, i: usize) {
        if i < self.tabs.len() {
            self.tabs.remove(i);
            if self.active >= self.tabs.len() {
                self.active = self.tabs.len().saturating_sub(1);
            }
        }
    }

    fn rebuild_all(&mut self) {
        let st = self.settings();
        for t in &mut self.tabs {
            t.rebuild(&st);
        }
    }

    // ---------------- keyboard ----------------

    /// Pages for export or printing: the active document, or every open one.
    fn page_srcs(&self, all: bool) -> Vec<export::PageSrc<'_>> {
        let tabs: Vec<&DocTab> = if all { self.tabs.iter().collect() } else { self.tabs.get(self.active).into_iter().collect() };
        tabs.into_iter()
            .map(|t| {
                let title = match t.doc.kind {
                    DocKind::Sheet => t.doc.name.clone(),
                    DocKind::Library => {
                        let c = t.doc.lib.get(t.lib_sel);
                        let parts = c.map(|c| c.parts).unwrap_or(1);
                        let name = c.map(|c| c.name.clone()).unwrap_or_default();
                        if parts > 1 { format!("{name} (part {})", part_letter(t.lib_part)) } else { name }
                    }
                };
                export::PageSrc { doc: &t.doc, scene: &t.scene, title }
            })
            .collect()
    }

    fn export_pdf(&mut self, all: bool) {
        let Some(tab) = self.tabs.get(self.active) else { return };
        let stem = if all { "Schematics".to_string() } else { tab.doc.path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "export".into()) };
        let mut dlg = rfd::FileDialog::new().add_filter("PDF", &["pdf"]).set_file_name(format!("{stem}.pdf"));
        if let Some(dir) = tab.doc.path.parent() {
            dlg = dlg.set_directory(dir);
        }
        let Some(path) = dlg.save_file() else { return };
        let pages = self.page_srcs(all);
        match export::write_pdf(&path, &pages, &self.fonts) {
            Ok(n) => {
                self.notice = Some(format!("Saved {n} page{} to {}", if n == 1 { "" } else { "s" }, path.display()));
                // like Altium's "open PDF after export"
                let _ = std::process::Command::new("explorer").arg(&path).spawn();
            }
            Err(e) => self.errors.push(format!("PDF export failed: {e}")),
        }
    }

    fn print(&mut self, all: bool) {
        if self.tabs.is_empty() {
            return;
        }
        #[cfg(windows)]
        {
            let pages = self.page_srcs(all);
            let name = pages.first().map(|p| p.title.clone()).unwrap_or_default();
            match export::print::print_pages(&pages, &self.fonts, &name) {
                Ok(Some(n)) => self.notice = Some(format!("Sent {n} page{} to the printer", if n == 1 { "" } else { "s" })),
                Ok(None) => {}
                Err(e) => self.errors.push(format!("Printing failed: {e}")),
            }
        }
        #[cfg(not(windows))]
        {
            let _ = all;
            self.errors.push("Printing is only available on Windows; export to PDF instead.".into());
        }
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        let typing = ctx.egui_wants_keyboard_input();
        let (events, mods, time) = ctx.input(|i| (i.events.clone(), i.modifiers, i.time));
        let cmd = |m: &Modifiers| m.ctrl || m.command;
        for e in events {
            let egui::Event::Key { key, pressed: true, modifiers, .. } = e else { continue };
            if cmd(&modifiers) && key == Key::O {
                self.open_dialog(ctx);
                continue;
            }
            if cmd(&modifiers) && key == Key::W {
                let a = self.active;
                self.close(a);
                continue;
            }
            if cmd(&modifiers) && key == Key::Tab && !self.tabs.is_empty() {
                let n = self.tabs.len();
                self.active = if modifiers.shift { (self.active + n - 1) % n } else { (self.active + 1) % n };
                continue;
            }
            if cmd(&modifiers) && key == Key::P {
                self.print(modifiers.shift);
                continue;
            }
            if cmd(&modifiers) && key == Key::F {
                self.focus_find = true;
                continue;
            }
            if typing {
                continue;
            }
            if key == Key::F11 {
                self.show_props = !self.show_props;
                continue;
            }
            if cmd(&modifiers) && modifiers.shift && key == Key::G {
                self.show_grid = !self.show_grid;
                continue;
            }
            let Some(tab) = self.tabs.get_mut(self.active) else { continue };
            let Some(v) = tab.view else { continue };
            let r = tab.rect;
            let ptr = ctx.input(|i| i.pointer.hover_pos()).filter(|p| r.contains(*p)).unwrap_or(r.center());
            let zoom_at = |tab: &mut DocTab, f: f64| {
                let w = v.to_world(r, ptr);
                let z = (v.zoom * f).clamp(MIN_ZOOM, MAX_ZOOM);
                let c = r.center();
                tab.view = Some(View { center: [w[0] - (ptr.x - c.x) as f64 / z, w[1] + (ptr.y - c.y) as f64 / z], zoom: z });
            };
            // two-key Altium shortcuts: V,D  V,F  Z,A
            if let Some((p, t0)) = self.key_prefix.take() {
                if time - t0 < 2.0 {
                    match (p, key) {
                        ('V', Key::D) | ('Z', Key::D) => {
                            tab.fit_doc();
                            continue;
                        }
                        ('V', Key::F) | ('Z', Key::A) => {
                            tab.fit_all();
                            continue;
                        }
                        ('V', Key::G) => {
                            self.show_grid = !self.show_grid;
                            continue;
                        }
                        _ => {}
                    }
                }
            }
            match key {
                Key::V if !cmd(&modifiers) => self.key_prefix = Some(('V', time)),
                Key::Z if !cmd(&modifiers) => self.key_prefix = Some(('Z', time)),
                Key::PageUp => zoom_at(tab, 1.5),
                Key::PageDown if cmd(&modifiers) => tab.fit_all(),
                Key::PageDown => zoom_at(tab, 1.0 / 1.5),
                Key::Home => {
                    let w = v.to_world(r, ptr);
                    tab.view = Some(View { center: w, zoom: v.zoom });
                }
                Key::Escape => {
                    tab.sel.clear();
                    tab.sel_sub = NONE;
                    tab.highlight = None;
                }
                Key::A if cmd(&modifiers) => {
                    tab.sel = (0..tab.scene.objs.len() as u32).filter(|&o| tab.scene.objs[o as usize].parent == NONE).collect();
                }
                Key::ArrowLeft | Key::ArrowRight | Key::ArrowUp | Key::ArrowDown => {
                    let step = (if mods.shift { 0.5 } else { 0.1 }) * r.width().min(r.height()) as f64 / v.zoom;
                    let (dx, dy) = match key {
                        Key::ArrowLeft => (-step, 0.0),
                        Key::ArrowRight => (step, 0.0),
                        Key::ArrowUp => (0.0, step),
                        _ => (0.0, -step),
                    };
                    tab.view = Some(View { center: [v.center[0] + dx, v.center[1] + dy], zoom: v.zoom });
                }
                _ => {}
            }
        }
    }

    // ---------------- canvas ----------------

    fn canvas(&mut self, ui: &mut egui::Ui) {
        let fonts_ready = self.fonts_wait == 0;
        let show_grid = self.show_grid;
        let ctx = ui.ctx().clone();
        let Some(tab) = self.tabs.get_mut(self.active) else {
            ui.centered_and_justified(|ui| {
                ui.label(RichText::new("Open a .SchDoc or .SchLib (Ctrl+O), or drop files here").size(18.0).color(Color32::GRAY));
            });
            return;
        };
        let (rect, resp) = ui.allocate_exact_size(ui.available_size(), Sense::click_and_drag());
        let resized = tab.rect != rect;
        tab.rect = rect;
        if tab.view.is_none() {
            tab.fit_doc();
        } else if resized && !rect.is_positive() {
            return;
        }
        let Some(mut v) = tab.view else { return };
        let pointer = ctx.input(|i| i.pointer.hover_pos());
        let inside = pointer.map(|p| rect.contains(p)).unwrap_or(false);

        // wheel: scroll, Shift = horizontal, Ctrl = zoom (Altium defaults)
        if inside {
            let events = ctx.input(|i| i.events.clone());
            for e in events {
                if let egui::Event::MouseWheel { unit, delta, modifiers, .. } = e {
                    let k = match unit {
                        MouseWheelUnit::Point => 1.0,
                        MouseWheelUnit::Line => 50.0,
                        MouseWheelUnit::Page => rect.height(),
                    };
                    let d = delta * k;
                    if modifiers.ctrl || modifiers.command {
                        let notches = (d.y + d.x) as f64 / 50.0;
                        let f = 1.25f64.powf(notches);
                        let p = pointer.unwrap();
                        let w = v.to_world(rect, p);
                        let z = (v.zoom * f).clamp(MIN_ZOOM, MAX_ZOOM);
                        let c = rect.center();
                        v = View { center: [w[0] - (p.x - c.x) as f64 / z, w[1] + (p.y - c.y) as f64 / z], zoom: z };
                    } else if modifiers.shift {
                        let dx = if d.x != 0.0 { d.x } else { d.y };
                        v.center[0] -= dx as f64 / v.zoom;
                    } else {
                        v.center[0] -= d.x as f64 / v.zoom;
                        v.center[1] += d.y as f64 / v.zoom;
                    }
                }
            }
        }
        // pan: right or middle drag
        if resp.dragged_by(PointerButton::Secondary) || resp.dragged_by(PointerButton::Middle) {
            let d = resp.drag_delta();
            v.center[0] -= d.x as f64 / v.zoom;
            v.center[1] += d.y as f64 / v.zoom;
            ctx.set_cursor_icon(CursorIcon::Grabbing);
        }
        tab.view = Some(v);
        self.cursor_world = pointer.filter(|p| rect.contains(*p)).map(|p| v.to_world(rect, p));

        // hover
        tab.hover = if inside && !resp.dragged() { pointer.and_then(|p| tab.hit(p)) } else { None };

        // left drag = area select
        if resp.drag_started_by(PointerButton::Primary) {
            tab.drag_start = resp.interact_pointer_pos();
        }
        let mut area: Option<Rect> = None;
        if let (Some(a), Some(b)) = (tab.drag_start, pointer) {
            if resp.dragged_by(PointerButton::Primary) {
                area = Some(Rect::from_two_pos(a, b));
            }
        }
        if resp.drag_stopped_by(PointerButton::Primary) {
            if let (Some(a), Some(b)) = (tab.drag_start.take(), pointer) {
                let wa = v.to_world(rect, a);
                let wb = v.to_world(rect, b);
                let bb = BB::of(&[wa, wb]);
                let add = ctx.input(|i| i.modifiers.shift);
                if !add {
                    tab.sel.clear();
                }
                for (i, o) in tab.scene.objs.iter().enumerate() {
                    if o.parent == NONE && o.bb.is_valid() && bb.contains(o.bb.min) && bb.contains(o.bb.max) && !tab.sel.contains(&(i as u32)) {
                        tab.sel.push(i as u32);
                    }
                }
                tab.sel_sub = NONE;
            }
        }

        let mods = ctx.input(|i| i.modifiers);
        let mut open_child: Option<String> = None;
        if resp.clicked_by(PointerButton::Primary) {
            let h = pointer.and_then(|p| tab.hit(p));
            if mods.alt {
                match h.map(|h| tab.net_of_hit(h)) {
                    Some(n) if n != NONE => tab.highlight_net(n),
                    _ => tab.highlight = None,
                }
            } else {
                tab.select_hit(h, mods.shift || mods.ctrl);
            }
        }
        if resp.double_clicked() {
            if let Some((o, _)) = pointer.and_then(|p| tab.hit(p)) {
                let ob = &tab.scene.objs[o as usize];
                if ob.kind == "Sheet Symbol" {
                    let recs = &tab.doc.recs;
                    for (i, r) in recs.iter().enumerate() {
                        if r.owner == Some(ob.rec) && r.id() == 33 {
                            open_child = Some(r.p.str("Text"));
                            let _ = i;
                        }
                    }
                }
                self.show_props = true;
            }
        }
        let mut fit_doc = false;
        let mut fit_all = false;
        let mut clear_hl = false;
        let mut hl_net: Option<u32> = None;
        let ctx_hit = tab.hover;
        resp.context_menu(|ui| {
            if ui.button("Fit Document            V, D").clicked() {
                fit_doc = true;
                ui.close();
            }
            if ui.button("Fit All Objects   Ctrl+PgDn").clicked() {
                fit_all = true;
                ui.close();
            }
            if let Some(h) = ctx_hit {
                let n = tab.net_of_hit(h);
                if n != NONE && ui.button(format!("Highlight Net '{}'", tab.nets[n as usize].name)).clicked() {
                    hl_net = Some(n);
                    ui.close();
                }
            }
            if tab.highlight.is_some() && ui.button("Clear Highlight          Esc").clicked() {
                clear_hl = true;
                ui.close();
            }
        });
        if fit_doc {
            tab.fit_doc();
        }
        if fit_all {
            tab.fit_all();
        }
        if clear_hl {
            tab.highlight = None;
        }
        if let Some(n) = hl_net {
            tab.highlight_net(n);
        }
        let v = tab.view.unwrap_or(v);

        // ---- paint ----
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 0.0, WORKSPACE);
        let bg = tab.doc.sheet.color_or("AreaColor", 16777215);
        tab.text_hits.clear();
        {
            let mut pa = Painting {
                painter: &painter,
                rect,
                view: v,
                doc: &tab.doc,
                textures: &mut tab.textures,
                highlight: tab.highlight.as_ref().map(|(s, _)| Highlight { members: s }),
                text_hits: &mut tab.text_hits,
                fonts_ready,
                bg,
            };
            pa.draw_sheet(show_grid);
            pa.text_hits.clear();
            pa.draw_scene(&tab.scene);
            if let Some((o, s)) = tab.hover {
                let bb = if s != NONE { tab.scene.objs[s as usize].bb } else { tab.scene.objs[o as usize].bb };
                if bb.is_valid() && !tab.sel.contains(&o) {
                    pa.overlay_obj(&bb, false);
                }
            }
            for &o in &tab.sel {
                let bb = tab.scene.objs[o as usize].bb;
                if bb.is_valid() {
                    pa.overlay_obj(&bb, true);
                }
            }
        }
        if let Some(a) = area {
            painter.rect_filled(a, 0.0, Color32::from_rgba_unmultiplied(0, 150, 255, 30));
            painter.rect_stroke(a, 0.0, Stroke::new(1.0, Color32::from_rgb(0, 150, 255)), egui::StrokeKind::Middle);
        }
        if let Some((_, name)) = &tab.highlight {
            let t = format!("Net highlight: {name}   (Esc to clear)");
            painter.text(rect.left_top() + Vec2::new(10.0, 10.0), egui::Align2::LEFT_TOP, t, egui::FontId::proportional(14.0), Color32::from_rgb(255, 230, 120));
        }
        if let Some(name) = open_child {
            self.open_child(&ctx, &name);
        }
    }

    fn open_child(&mut self, ctx: &egui::Context, name: &str) {
        let Some(tab) = self.tabs.get(self.active) else { return };
        let dir = tab.doc.path.parent().map(|p| p.to_path_buf()).unwrap_or_default();
        let mut p = dir.join(name);
        if !p.exists() {
            if let Ok(rd) = std::fs::read_dir(&dir) {
                for e in rd.flatten() {
                    if e.file_name().to_string_lossy().eq_ignore_ascii_case(name) {
                        p = e.path();
                    }
                }
            }
        }
        if p.exists() {
            self.open(ctx, &p);
        } else {
            self.errors.push(format!("Child sheet '{name}' not found next to {}", tab.doc.name));
        }
    }

    // ---------------- panels ----------------

    fn left_panel(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.selectable_value(&mut self.left_tab, LeftTab::Projects, "Projects");
            ui.selectable_value(&mut self.left_tab, LeftTab::Navigator, "Navigator");
            ui.selectable_value(&mut self.left_tab, LeftTab::Library, "SCH Library");
        });
        ui.separator();
        match self.left_tab {
            LeftTab::Projects => {
                let mut close = None;
                let mut act = None;
                for (i, t) in self.tabs.iter().enumerate() {
                    ui.horizontal(|ui| {
                        let icon = if t.doc.kind == DocKind::Library { "📚" } else { "📄" };
                        if ui.selectable_label(i == self.active, format!("{icon} {}", t.doc.name)).on_hover_text(t.doc.path.display().to_string()).clicked() {
                            act = Some(i);
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.small_button("✖").clicked() {
                                close = Some(i);
                            }
                        });
                    });
                }
                if let Some(i) = act {
                    self.active = i;
                }
                if let Some(i) = close {
                    self.close(i);
                }
                if ui.button("Open…").clicked() {
                    let ctx = ui.ctx().clone();
                    self.open_dialog(&ctx);
                }
            }
            LeftTab::Navigator => self.navigator(ui),
            LeftTab::Library => self.library_panel(ui),
        }
    }

    fn navigator(&mut self, ui: &mut egui::Ui) {
        let Some(tab) = self.tabs.get_mut(self.active) else { return };
        if tab.doc.kind != DocKind::Sheet {
            ui.label("Navigator lists the objects of a schematic sheet.");
            return;
        }
        ui.horizontal(|ui| {
            ui.label("Filter");
            ui.text_edit_singleline(&mut tab.filter);
        });
        let f = tab.filter.to_lowercase();
        let mut comps: Vec<u32> = (0..tab.scene.objs.len() as u32).filter(|&o| tab.scene.objs[o as usize].kind == "Component").collect();
        comps.sort_by(|a, b| natord(&tab.scene.objs[*a as usize].label, &tab.scene.objs[*b as usize].label));
        let mut jump: Option<u32> = None;
        let mut hl: Option<u32> = None;
        let avail = ui.available_height();
        egui::CollapsingHeader::new(format!("Components ({})", comps.len())).default_open(true).show(ui, |ui| {
            egui::ScrollArea::vertical().id_salt("nav_comps").max_height(avail * 0.45).show(ui, |ui| {
                for o in comps {
                    let ob = &tab.scene.objs[o as usize];
                    if !f.is_empty() && !ob.label.to_lowercase().contains(&f) {
                        continue;
                    }
                    let lr = tab.doc.recs[ob.rec].p.str("LibReference");
                    if ui.selectable_label(tab.sel.contains(&o), &ob.label).on_hover_text(lr).clicked() {
                        jump = Some(o);
                    }
                }
            });
        });
        egui::CollapsingHeader::new(format!("Nets ({})", tab.nets.len())).default_open(true).show(ui, |ui| {
            egui::ScrollArea::vertical().id_salt("nav_nets").max_height(avail * 0.35).show(ui, |ui| {
                for (i, n) in tab.nets.iter().enumerate() {
                    if !f.is_empty() && !n.name.to_lowercase().contains(&f) {
                        continue;
                    }
                    let on = tab.highlight.as_ref().map(|(_, s)| s == &n.name).unwrap_or(false);
                    if ui.selectable_label(on, format!("{}  ({} pins)", plain_overbar(&n.name), n.pins.len())).clicked() {
                        hl = Some(i as u32);
                    }
                }
            });
        });
        let others: Vec<u32> = (0..tab.scene.objs.len() as u32)
            .filter(|&o| matches!(tab.scene.objs[o as usize].kind, "Port" | "Sheet Symbol" | "Off Sheet Connector"))
            .collect();
        egui::CollapsingHeader::new(format!("Ports & Sheet Symbols ({})", others.len())).show(ui, |ui| {
            for o in others {
                let ob = &tab.scene.objs[o as usize];
                if !f.is_empty() && !ob.label.to_lowercase().contains(&f) {
                    continue;
                }
                if ui.selectable_label(tab.sel.contains(&o), format!("{}  {}", ob.kind, ob.label)).clicked() {
                    jump = Some(o);
                }
            }
        });
        if let Some(o) = jump {
            tab.sel = vec![o];
            tab.sel_sub = NONE;
            let bb = tab.scene.objs[o as usize].bb;
            if bb.is_valid() {
                tab.zoom_to(bb);
            }
        }
        if let Some(n) = hl {
            tab.highlight_net(n);
            // zoom to the net
            let mut bb = BB::EMPTY;
            for &o in &tab.nets[n as usize].objs {
                bb.union(&tab.scene.objs[o as usize].bb);
            }
            if bb.is_valid() {
                tab.zoom_to(bb);
            }
        }
    }

    fn library_panel(&mut self, ui: &mut egui::Ui) {
        let st = self.settings();
        let Some(tab) = self.tabs.get_mut(self.active) else { return };
        if tab.doc.kind != DocKind::Library {
            ui.label("Open a .SchLib to browse its components.");
            return;
        }
        ui.horizontal(|ui| {
            ui.label("Filter");
            ui.text_edit_singleline(&mut tab.filter);
        });
        let f = tab.filter.to_lowercase();
        let mut pick = None;
        let h = ui.available_height();
        egui::ScrollArea::vertical().id_salt("libcomps").max_height(h * 0.45).show(ui, |ui| {
            egui::Grid::new("libgrid").striped(true).num_columns(2).show(ui, |ui| {
                ui.label(RichText::new("Design Item ID").strong());
                ui.label(RichText::new("Description").strong());
                ui.end_row();
                for (i, c) in tab.doc.lib.iter().enumerate() {
                    if !f.is_empty() && !c.name.to_lowercase().contains(&f) && !c.description.to_lowercase().contains(&f) {
                        continue;
                    }
                    if ui.selectable_label(i == tab.lib_sel, &c.name).clicked() {
                        pick = Some(i);
                    }
                    // Keep the panel narrow: the full description is in the tooltip and Properties.
                    let mut d: String = c.description.chars().take(28).collect();
                    if c.description.chars().count() > 28 {
                        d.push('…');
                    }
                    ui.label(RichText::new(d).weak()).on_hover_text(&c.description);
                    ui.end_row();
                }
            });
        });
        if let Some(i) = pick {
            if i != tab.lib_sel {
                tab.lib_sel = i;
                tab.lib_part = 1;
                tab.lib_mode = 0;
                tab.rebuild(&st);
                tab.view = None;
            }
        }
        ui.separator();
        let Some(c) = tab.doc.lib.get(tab.lib_sel) else { return };
        let (parts, modes) = (c.parts, c.display_modes);
        let mut changed = false;
        ui.horizontal(|ui| {
            ui.label(format!("Part {} of {}", tab.lib_part, parts));
            if ui.add_enabled(tab.lib_part > 1, egui::Button::new("◀")).clicked() {
                tab.lib_part -= 1;
                changed = true;
            }
            if ui.add_enabled(tab.lib_part < parts, egui::Button::new("▶")).clicked() {
                tab.lib_part += 1;
                changed = true;
            }
        });
        if parts > 1 {
            ui.horizontal_wrapped(|ui| {
                for p in 1..=parts {
                    let lab = format!("Part {}", part_letter(p));
                    if ui.selectable_label(tab.lib_part == p, lab).clicked() && tab.lib_part != p {
                        tab.lib_part = p;
                        changed = true;
                    }
                }
            });
        }
        if modes > 1 {
            ui.horizontal(|ui| {
                ui.label("Mode");
                for m in 0..modes {
                    let lab = if m == 0 { "Normal".to_string() } else { format!("Alternate {m}") };
                    if ui.selectable_label(tab.lib_mode == m, lab).clicked() && tab.lib_mode != m {
                        tab.lib_mode = m;
                        changed = true;
                    }
                }
            });
        }
        if changed {
            tab.rebuild(&st);
            tab.view = None;
        }
        ui.separator();
        // pins of the shown part
        let recs = &tab.doc.lib[tab.lib_sel].recs;
        let pins: Vec<usize> = (0..recs.len())
            .filter(|&i| {
                let p = &recs[i].p;
                p.id() == 2 && {
                    let o = p.int("OwnerPartId");
                    (o <= 0 || o == tab.lib_part as i64) && p.int("OwnerPartDisplayMode") == tab.lib_mode as i64
                }
            })
            .collect();
        ui.label(RichText::new(format!("Pins ({})", pins.len())).strong());
        let mut sel_pin = None;
        egui::ScrollArea::vertical().id_salt("libpins").show(ui, |ui| {
            egui::Grid::new("pingrid").striped(true).num_columns(3).show(ui, |ui| {
                for i in pins {
                    let p = &recs[i].p;
                    let des = p.str("Designator");
                    if ui.selectable_label(false, &des).clicked() {
                        sel_pin = Some(i);
                    }
                    ui.label(plain_overbar(&p.str("Name")));
                    ui.label(ELEC[p.int("Electrical").clamp(0, 7) as usize]);
                    ui.end_row();
                }
            });
        });
        if let Some(ri) = sel_pin {
            if let Some(o) = tab.scene.objs.iter().position(|o| o.rec == ri && o.kind == "Pin") {
                tab.sel = vec![o as u32];
                let bb = tab.scene.objs[o].bb;
                if bb.is_valid() {
                    tab.zoom_to(bb);
                }
            }
        }
    }

    fn props_panel(&mut self, ui: &mut egui::Ui) {
        let Some(tab) = self.tabs.get_mut(self.active) else {
            ui.label("No document");
            return;
        };
        let mut hl: Option<u32> = None;
        egui::ScrollArea::vertical().show(ui, |ui| {
            if tab.sel.len() > 1 {
                ui.heading(format!("{} objects selected", tab.sel.len()));
                let mut counts: HashMap<&str, usize> = HashMap::new();
                for &o in &tab.sel {
                    *counts.entry(tab.scene.objs[o as usize].kind).or_default() += 1;
                }
                let mut v: Vec<_> = counts.into_iter().collect();
                v.sort();
                for (k, n) in v {
                    ui.label(format!("{n} × {k}"));
                }
                return;
            }
            if let Some(&o) = tab.sel.first() {
                let ob = tab.scene.objs[o as usize].clone();
                let recs = tab.recs();
                ui.heading(ob.kind);
                if !ob.label.is_empty() {
                    ui.label(RichText::new(&ob.label).strong());
                }
                let n = if tab.sel_sub != NONE { tab.net_of_hit((o, tab.sel_sub)) } else { ob.net };
                if n != NONE {
                    ui.horizontal(|ui| {
                        ui.label(format!("Net: {}", tab.nets[n as usize].name));
                        if ui.small_button("Highlight").clicked() {
                            hl = Some(n);
                        }
                    });
                }
                if tab.sel_sub != NONE {
                    let so = &tab.scene.objs[tab.sel_sub as usize];
                    egui::CollapsingHeader::new(format!("{} {}", so.kind, so.label)).default_open(true).show(ui, |ui| {
                        fields_grid(ui, "subf", &recs[so.rec].p);
                    });
                }
                if ob.kind == "Component" {
                    component_details(ui, recs, ob.rec, &tab.scene, &tab.nets, None);
                }
                if ob.kind == "Parameter Set" {
                    let rp = &recs[ob.rec].p;
                    let n = tab.net_at([rp.coord("Location.X"), rp.coord("Location.Y")]);
                    if parameter_set_details(ui, recs, ob.rec, Some(n).filter(|&n| n != NONE).map(|n| tab.nets[n as usize].name.as_str())) {
                        hl = Some(n);
                    }
                }
                if ob.rec == crate::scene::NO_REC {
                    ui.label("Generated by the viewer: Altium regenerates automatic junctions on load wherever three or more items meet (SCHDOC-FORMAT v2.0 §8.3). No stored record.");
                    return;
                }
                if ob.kind == "Junction" && !recs[ob.rec].p.bool("Locked") {
                    ui.label("Automatic junction (no Locked=T): regenerated on load, matches this stored record.");
                }
                egui::CollapsingHeader::new("Record fields").default_open(!matches!(ob.kind, "Component" | "Parameter Set")).show(ui, |ui| {
                    fields_grid(ui, "recf", &recs[ob.rec].p);
                });
                return;
            }
            // nothing selected: document / component options
            match tab.doc.kind {
                DocKind::Sheet => document_details(ui, &tab.doc, &tab.scene, tab.nets.len()),
                DocKind::Library => {
                    if let Some(c) = tab.doc.lib.get(tab.lib_sel) {
                        ui.heading("Component");
                        ui.label(RichText::new(&c.name).strong());
                        ui.label(&c.description);
                        ui.label(format!("Parts: {}   Display modes: {}", c.parts, c.display_modes));
                        component_details(ui, &c.recs, 0, &tab.scene, &[], Some(tab.lib_part));
                        egui::CollapsingHeader::new("Record fields").show(ui, |ui| fields_grid(ui, "lcf", &c.recs[0].p));
                    }
                    ui.separator();
                    egui::CollapsingHeader::new("Library").show(ui, |ui| {
                        ui.label(format!("{} components", tab.doc.lib.len()));
                        ui.label(format!("Format: {}", tab.doc.era));
                        fields_grid(ui, "libhdr", &tab.doc.header);
                    });
                }
            }
        });
        if let Some(n) = hl {
            tab.highlight_net(n);
        }
    }

    fn status_bar(&self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if let Some(tab) = self.tabs.get(self.active) {
                let metric = tab.doc.sheet.int("Display_Unit") % 2 == 1;
                if let Some(w) = self.cursor_world {
                    if metric {
                        ui.monospace(format!("X:{:8.3}mm  Y:{:8.3}mm", w[0] * 0.254, w[1] * 0.254));
                    } else {
                        ui.monospace(format!("X:{:7.0}mil  Y:{:7.0}mil", w[0] * 10.0, w[1] * 10.0));
                    }
                }
                ui.separator();
                let g = { let g = tab.doc.sheet.coord("VisibleGridSize"); if g > 0.0 { g } else { 10.0 } };
                ui.label(if metric { format!("Grid:{:.3}mm", g * 0.254) } else { format!("Grid:{:.0}mil", g * 10.0) });
                ui.separator();
                if let Some(v) = tab.view {
                    ui.label(format!("Zoom {:.0}%", v.zoom * 100.0 / 1.0));
                }
                ui.separator();
                if let Some(h) = tab.hover {
                    ui.label(tab.describe(h));
                } else if let Some((_, n)) = &tab.highlight {
                    ui.label(format!("Highlighted net: {n}"));
                }
            } else {
                ui.label("Ready");
            }
            if let Some(n) = &self.notice {
                ui.separator();
                ui.label(RichText::new(n).color(Color32::from_rgb(120, 200, 120)));
            }
        });
    }
}

fn part_letter(p: u32) -> String {
    let mut n = p as i64;
    let mut s = Vec::new();
    while n > 0 {
        n -= 1;
        s.push((b'A' + (n % 26) as u8) as char);
        n /= 26;
    }
    s.iter().rev().collect()
}

fn fields_grid(ui: &mut egui::Ui, id: &str, p: &crate::props::Props) {
    egui::Grid::new(id).striped(true).num_columns(2).show(ui, |ui| {
        for (k, v) in p.fields() {
            ui.label(RichText::new(&k).color(Color32::from_rgb(150, 180, 220)));
            let kl = v.to_string();
            if (kl.len() > 2) && (p.has(&format!("{k}")) && (k.to_lowercase().contains("color"))) {
                let c = p.color(&k);
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::new(14.0, 14.0), Sense::hover());
                    ui.painter().rect_filled(r, 2.0, c);
                    ui.label(format!("{kl}  #{:02X}{:02X}{:02X}", c.r(), c.g(), c.b()));
                });
            } else {
                ui.add(egui::Label::new(v).wrap());
            }
            ui.end_row();
        }
    });
}

/// `shown_part`: the part the library view shows (a library component record always says part 1).
/// Display name Altium's Properties panel uses for a parameter-set parameter.
fn directive_param_label(name: &str) -> &str {
    match name.to_ascii_lowercase().as_str() {
        "classname" => "Net Class Name",
        "differentialpair" => "Differential Pair",
        "differentialpairclassname" => "Differential Pair Class Name",
        "impedance" => "Impedance",
        _ => name,
    }
}

/// Properties of a parameter set (directive). Returns true when "Highlight" was clicked.
fn parameter_set_details(ui: &mut egui::Ui, recs: &[crate::doc::Rec], pi: usize, net: Option<&str>) -> bool {
    let p = &recs[pi].p;
    let mut clicked = false;
    egui::CollapsingHeader::new("Location").default_open(true).show(ui, |ui| {
        egui::Grid::new("psloc").num_columns(2).striped(true).show(ui, |ui| {
            ui.label("(X/Y)");
            ui.label(format!("{:.0}mil, {:.0}mil", p.coord("Location.X") * 10.0, p.coord("Location.Y") * 10.0));
            ui.end_row();
            ui.label("Rotation");
            ui.label(format!("{} Degrees", p.int("Orientation").rem_euclid(4) * 90));
            ui.end_row();
        });
    });
    egui::CollapsingHeader::new("Properties").default_open(true).show(ui, |ui| {
        egui::Grid::new("psprop").num_columns(2).striped(true).show(ui, |ui| {
            ui.label("Label");
            ui.label(p.str("Name"));
            ui.end_row();
            ui.label("Style");
            ui.label(if p.int("Style") == 1 { "Tiny" } else { "Large" });
            ui.end_row();
            ui.label("Attached to");
            ui.horizontal(|ui| match net {
                Some(n) => {
                    ui.label(n);
                    clicked = ui.small_button("Highlight").clicked();
                }
                None => {
                    ui.label(RichText::new("no wire or bus at the hot spot").weak());
                }
            });
            ui.end_row();
        });
    });
    let kids: Vec<&crate::props::Props> = recs.iter().filter(|r| r.owner == Some(pi) && r.p.id() == 41).map(|r| &r.p).collect();
    let (rules, params): (Vec<_>, Vec<_>) = kids.into_iter().partition(|c| c.str("Name").eq_ignore_ascii_case("Rule"));
    egui::CollapsingHeader::new("Parameters").default_open(true).show(ui, |ui| {
        if params.is_empty() {
            ui.label(RichText::new("No Parameters").weak());
        }
        egui::Grid::new("psparams").num_columns(2).striped(true).show(ui, |ui| {
            for c in &params {
                let name = c.str("Name");
                let lab = directive_param_label(&name);
                let t = if c.bool("IsHidden") { RichText::new(lab).italics() } else { RichText::new(lab) };
                ui.label(t).on_hover_text(format!("stored as {name}{}", if c.bool("IsHidden") { ", hidden on the sheet" } else { "" }));
                ui.add(egui::Label::new(c.str("Text")).wrap());
                ui.end_row();
            }
        });
    });
    egui::CollapsingHeader::new(format!("Rules ({})", rules.len())).default_open(!rules.is_empty()).show(ui, |ui| {
        if rules.is_empty() {
            ui.label(RichText::new("No Rules").weak());
        }
        for (k, c) in rules.iter().enumerate() {
            // A rule is a list of KEY{}VALUE or KEY=VALUE items joined by '|', '¦' or 0x8E.
            let t = c.str("Text");
            egui::Grid::new(format!("psrule{k}")).num_columns(2).striped(true).show(ui, |ui| {
                for item in t.split(['|', '¦', 'Ž']).filter(|s| !s.is_empty()) {
                    let (key, val) = item.split_once("{}").or_else(|| item.split_once('=')).unwrap_or((item, ""));
                    ui.label(key);
                    ui.add(egui::Label::new(val).wrap());
                    ui.end_row();
                }
            });
            ui.separator();
        }
    });
    clicked
}

fn component_details(ui: &mut egui::Ui, recs: &[crate::doc::Rec], ci: usize, scene: &Scene, nets: &[Net], shown_part: Option<u32>) {
    let cp = &recs[ci].p;
    egui::Grid::new("compinfo").num_columns(2).striped(true).show(ui, |ui| {
        for (k, lab) in [
            ("LibReference", "Library Ref"),
            ("DesignItemId", "Design Item ID"),
            ("ComponentDescription", "Description"),
            ("SourceLibraryName", "Source Library"),
            ("LibraryPath", "Library Path"),
        ] {
            let v = cp.str(k);
            if !v.is_empty() {
                ui.label(lab);
                ui.add(egui::Label::new(v).wrap());
                ui.end_row();
            }
        }
        if cp.has("CurrentPartId") {
            ui.label("Part");
            let cur = shown_part.map(|p| p as i64).unwrap_or_else(|| cp.int("CurrentPartId"));
            ui.label(format!("{} of {}", cur, (cp.int_or("PartCount", 2) - 1).max(1)));
            ui.end_row();
        }
        if cp.has("Location.X") {
            ui.label("Location");
            ui.label(format!("{:.0}mil, {:.0}mil", cp.coord("Location.X") * 10.0, cp.coord("Location.Y") * 10.0));
            ui.end_row();
            ui.label("Rotation");
            ui.label(format!("{}°{}", cp.int("Orientation") * 90, if cp.bool("IsMirrored") { " mirrored" } else { "" }));
            ui.end_row();
        }
    });
    let children: Vec<usize> = (0..recs.len()).filter(|&i| recs[i].owner == Some(ci) && i != ci).collect();
    let params: Vec<usize> = children.iter().copied().filter(|&i| matches!(recs[i].id(), 41 | 34)).collect();
    egui::CollapsingHeader::new(format!("Parameters ({})", params.len())).default_open(true).show(ui, |ui| {
        // Two columns so long values (URLs, descriptions) get the panel's width;
        // hidden parameters show their name dimmed, with the state in the tooltip.
        egui::Grid::new("params").striped(true).num_columns(2).show(ui, |ui| {
            for i in params {
                let p = &recs[i].p;
                let name = if p.id() == 34 { "Designator".to_string() } else { p.str("Name") };
                let hidden = p.bool("IsHidden");
                let t = if hidden { RichText::new(&name).weak().italics() } else { RichText::new(&name) };
                ui.label(t).on_hover_text(if hidden { "hidden on the sheet" } else { "visible on the sheet" });
                ui.add(egui::Label::new(p.str("Text")).wrap());
                ui.end_row();
            }
        });
    });
    // models
    let mut models = Vec::new();
    for (i, r) in recs.iter().enumerate() {
        if r.id() == 45 {
            // owner chain to the component
            let mut o = r.owner;
            let mut ok = false;
            while let Some(k) = o {
                if k == ci {
                    ok = true;
                    break;
                }
                if k == 0 && ci != 0 {
                    break;
                }
                o = recs[k].owner;
                if o == Some(k) {
                    break;
                }
            }
            if ok {
                models.push(i);
            }
        }
    }
    if !models.is_empty() {
        egui::CollapsingHeader::new(format!("Models ({})", models.len())).default_open(true).show(ui, |ui| {
            egui::Grid::new("models").striped(true).num_columns(3).show(ui, |ui| {
                for i in models {
                    let p = &recs[i].p;
                    ui.label(p.str("ModelType"));
                    ui.label(p.str("ModelName"));
                    ui.label(if p.bool("IsCurrent") { "current" } else { "" });
                    ui.end_row();
                }
            });
        });
    }
    let pins: Vec<usize> = children.iter().copied().filter(|&i| recs[i].id() == 2).collect();
    egui::CollapsingHeader::new(format!("Pins ({})", pins.len())).default_open(false).show(ui, |ui| {
        egui::Grid::new("pins").striped(true).num_columns(5).show(ui, |ui| {
            ui.label(RichText::new("#").strong());
            ui.label(RichText::new("Name").strong());
            ui.label(RichText::new("Type").strong());
            ui.label(RichText::new("Part").strong());
            ui.label(RichText::new("Net").strong());
            ui.end_row();
            for i in pins {
                let p = &recs[i].p;
                ui.label(p.str("Designator"));
                ui.label(plain_overbar(&p.str("Name")));
                ui.label(ELEC[p.int("Electrical").clamp(0, 7) as usize]);
                ui.label(format!("{}", p.int("OwnerPartId")));
                let net = scene.objs.iter().find(|o| o.rec == i && o.kind == "Pin").map(|o| o.net).unwrap_or(NONE);
                ui.label(if net != NONE { nets[net as usize].name.clone() } else { String::new() });
                ui.end_row();
            }
        });
    });
}

fn document_details(ui: &mut egui::Ui, doc: &Document, scene: &Scene, nets: usize) {
    ui.heading("Document Options");
    ui.label(RichText::new(&doc.name).strong());
    let g = sheet_geom(doc);
    egui::Grid::new("docinfo").num_columns(2).striped(true).show(ui, |ui| {
        let p = &doc.sheet;
        let rows: Vec<(&str, String)> = vec![
            ("Format", doc.era.clone()),
            ("Sheet size", format!("{} ({:.0} × {:.0} mil)", g.size_name, g.w * 10.0, g.h * 10.0)),
            ("Orientation", if p.int("WorkspaceOrientation") == 1 { "Portrait".into() } else { "Landscape".into() }),
            ("Units", if p.int("Display_Unit") % 2 == 1 { "Metric".into() } else { "Imperial".into() }),
            ("Visible grid", format!("{:.0}mil {}", p.coord("VisibleGridSize") * 10.0, if p.bool("VisibleGridOn") { "on" } else { "off" })),
            ("Snap grid", format!("{:.0}mil", p.coord("SnapGridSize") * 10.0)),
            ("Border", if g.border { "on".into() } else { "off".into() }),
            ("Title block", if g.title { "on".into() } else { "off".into() }),
            ("Template", p.str("TemplateFileName")),
            ("Records", format!("{} ({} in Additional)", doc.recs.len(), doc.recs.len().saturating_sub(doc.additional_base))),
            ("Objects", format!("{}", scene.objs.iter().filter(|o| o.parent == NONE).count())),
            ("Nets", format!("{nets}")),
            (
                "Junctions",
                format!(
                    "{} locked, {} automatic (regenerated; {} stored without Locked)",
                    scene.junctions.locked, scene.junctions.computed, scene.junctions.stored_auto
                ),
            ),
        ];
        for (k, v) in rows {
            if !v.is_empty() {
                ui.label(k);
                ui.add(egui::Label::new(v).wrap()); // long template paths must not widen the panel
                ui.end_row();
            }
        }
    });
    egui::CollapsingHeader::new(format!("Fonts ({})", doc.fonts.len())).show(ui, |ui| {
        for (i, f) in doc.fonts.iter().enumerate() {
            ui.label(format!("{}: {} {}pt{}{}", i + 1, f.name, f.size, if f.bold { " bold" } else { "" }, if f.italic { " italic" } else { "" }));
        }
    });
    let mut params: Vec<(&String, &String)> = doc.params.iter().filter(|(_, v)| v.as_str() != "*" && !v.is_empty()).collect();
    params.sort();
    egui::CollapsingHeader::new(format!("Parameters ({})", params.len())).default_open(true).show(ui, |ui| {
        egui::Grid::new("dparams").striped(true).num_columns(2).show(ui, |ui| {
            for (k, v) in params {
                ui.label(k);
                ui.add(egui::Label::new(v).wrap());
                ui.end_row();
            }
        });
    });
    if !doc.dropped.is_empty() {
        egui::CollapsingHeader::new(format!("Dropped on load, as Altium does ({})", doc.dropped.len())).show(ui, |ui| {
            for d in &doc.dropped {
                ui.add(egui::Label::new(d).wrap());
            }
        });
    }
    if !doc.warnings.is_empty() {
        egui::CollapsingHeader::new(format!("Warnings ({})", doc.warnings.len())).show(ui, |ui| {
            for w in &doc.warnings {
                ui.label(w);
            }
        });
    }
    egui::CollapsingHeader::new("Sheet record").show(ui, |ui| fields_grid(ui, "sheetrec", &doc.sheet));
}

fn doc_has_cjk(doc: &Document) -> bool {
    let check = |recs: &[crate::doc::Rec]| {
        recs.iter().any(|r| r.p.fields().iter().any(|(_, v)| v.chars().any(|c| c >= '\u{2E80}')))
    };
    match doc.kind {
        DocKind::Sheet => check(&doc.recs),
        DocKind::Library => doc.lib.iter().any(|c| check(&c.recs)),
    }
}

impl eframe::App for App {
    fn ui(&mut self, root: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx_owned = root.ctx().clone();
        let ctx = &ctx_owned;
        if self.fonts_wait > 0 {
            self.fonts_wait -= 1;
            ctx.request_repaint();
        }
        self.screenshot_step(ctx);
        // dropped files
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect());
        for p in dropped {
            self.open(ctx, &p);
        }
        self.shortcuts(ctx);
        let title = match self.tabs.get(self.active) {
            Some(t) => format!("{} — Altium Schematic Viewer", t.doc.name),
            None => "Altium Schematic Viewer".into(),
        };
        ctx.send_viewport_cmd(egui::ViewportCommand::Title(title));

        egui::Panel::top("menu").show(root, |ui| {
            egui::MenuBar::new().ui(ui, |ui| {
                ui.menu_button("File", |ui| {
                    if ui.button("Open…            Ctrl+O").clicked() {
                        ui.close();
                        let c = ctx.clone();
                        self.open_dialog(&c);
                    }
                    if ui.add_enabled(!self.tabs.is_empty(), egui::Button::new("Close            Ctrl+W")).clicked() {
                        ui.close();
                        let a = self.active;
                        self.close(a);
                    }
                    ui.separator();
                    let has = !self.tabs.is_empty();
                    if ui.add_enabled(has, egui::Button::new("Export to PDF…")).on_hover_text("The active sheet, or the symbol shown in a library").clicked() {
                        ui.close();
                        self.export_pdf(false);
                    }
                    if ui.add_enabled(self.tabs.len() > 1, egui::Button::new("Export All Open Documents to PDF…")).on_hover_text("One page per open document, with a bookmark each").clicked() {
                        ui.close();
                        self.export_pdf(true);
                    }
                    ui.separator();
                    if ui.add_enabled(has, egui::Button::new("Print…            Ctrl+P")).clicked() {
                        ui.close();
                        self.print(false);
                    }
                    if ui.add_enabled(self.tabs.len() > 1, egui::Button::new("Print All Open Documents…   Ctrl+Shift+P")).clicked() {
                        ui.close();
                        self.print(true);
                    }
                    ui.separator();
                    if ui.button("Exit").clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
                ui.menu_button("View", |ui| {
                    let has = !self.tabs.is_empty();
                    if ui.add_enabled(has, egui::Button::new("Fit Document            V, D")).clicked() {
                        self.tabs[self.active].fit_doc();
                        ui.close();
                    }
                    if ui.add_enabled(has, egui::Button::new("Fit All Objects   Ctrl+PgDn")).clicked() {
                        self.tabs[self.active].fit_all();
                        ui.close();
                    }
                    ui.separator();
                    ui.checkbox(&mut self.show_grid, "Grid                  Ctrl+Shift+G");
                    if ui.checkbox(&mut self.show_pin_dir, "Pin Direction").changed() {
                        self.rebuild_all();
                    }
                    ui.separator();
                    ui.checkbox(&mut self.show_left, "Projects / Navigator panel");
                    ui.checkbox(&mut self.show_props, "Properties panel      F11");
                });
                ui.menu_button("Help", |ui| {
                    if ui.button("Shortcuts").clicked() {
                        self.show_help = true;
                        ui.close();
                    }
                });
                ui.separator();
                let r = ui.add(egui::TextEdit::singleline(&mut self.find).hint_text("Find (Ctrl+F)").desired_width(220.0));
                if self.focus_find {
                    r.request_focus();
                    self.focus_find = false;
                }
                if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                    self.find_next();
                    r.request_focus();
                }
            });
        });

        // document tabs
        egui::Panel::top("tabs").show(root, |ui| {
            ui.horizontal(|ui| {
                let mut close = None;
                for (i, t) in self.tabs.iter().enumerate() {
                    let sel = i == self.active;
                    let txt = RichText::new(&t.doc.name);
                    let txt = if sel { txt.strong().color(Color32::WHITE) } else { txt };
                    if ui.selectable_label(sel, txt).on_hover_text(t.doc.path.display().to_string()).clicked() {
                        self.active = i;
                    }
                    if ui.small_button("×").clicked() {
                        close = Some(i);
                    }
                    ui.separator();
                }
                if let Some(i) = close {
                    self.close(i);
                }
            });
        });

        egui::Panel::bottom("status").show(root, |ui| self.status_bar(ui));
        if self.show_left {
            egui::Panel::left("left").default_size(280.0).resizable(true).show(root, |ui| self.left_panel(ui));
        }
        if self.show_props {
            egui::Panel::right("props").default_size(320.0).resizable(true).show(root, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Properties").strong());
                });
                ui.separator();
                self.props_panel(ui);
            });
        }
        egui::CentralPanel::default().frame(egui::Frame::NONE).show(root, |ui| self.canvas(ui));

        if self.show_help {
            egui::Window::new("Shortcuts").open(&mut self.show_help).resizable(false).show(ctx, |ui| {
                egui::Grid::new("help").striped(true).show(ui, |ui| {
                    for (k, v) in [
                        ("Mouse wheel", "Scroll up / down"),
                        ("Shift + wheel", "Scroll left / right"),
                        ("Ctrl + wheel", "Zoom at cursor"),
                        ("Right / middle drag", "Pan"),
                        ("PgUp / PgDn", "Zoom in / out at cursor"),
                        ("Home", "Centre on cursor"),
                        ("V, D", "Fit document"),
                        ("V, F  or  Ctrl+PgDn", "Fit all objects"),
                        ("Arrow keys (Shift)", "Pan (faster)"),
                        ("Click / Shift+click", "Select / add to selection"),
                        ("Left drag", "Area select"),
                        ("Alt + click", "Highlight net"),
                        ("Double-click sheet symbol", "Open child sheet"),
                        ("Esc", "Clear selection and highlight"),
                        ("Ctrl+F", "Find (Enter = next)"),
                        ("Ctrl+Shift+G", "Toggle grid"),
                        ("F11", "Toggle Properties panel"),
                        ("Ctrl+O / Ctrl+W / Ctrl+Tab", "Open / close / next document"),
                    ] {
                        ui.label(RichText::new(k).strong());
                        ui.label(v);
                        ui.end_row();
                    }
                });
            });
        }
        if !self.errors.is_empty() {
            let mut open = true;
            egui::Window::new("Error").open(&mut open).show(ctx, |ui| {
                for e in &self.errors {
                    ui.label(e);
                }
            });
            if !open {
                self.errors.clear();
            }
        }
    }
}

impl App {
    fn screenshot_step(&mut self, ctx: &egui::Context) {
        let Some(shot) = self.shot.as_mut() else { return };
        ctx.request_repaint();
        // receive
        let img = shot.result.lock().ok().and_then(|mut g| g.take());
        if let Some(img) = img {
            let [w, h] = img.resolution();
            let mut buf = Vec::with_capacity(w * h * 4);
            for p in img.pixels().iter() {
                buf.extend_from_slice(&p.to_array());
            }
            if let Some(ib) = image::RgbaImage::from_raw(w as u32, h as u32, buf) {
                let _ = ib.save(&shot.path);
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            self.shot = None;
            return;
        }
        if shot.frames == 12 {
            if let Some((w, h)) = shot.size {
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(Vec2::new(w, h)));
            }
        }
        if shot.frames == 8 {
            let st = Settings { show_pin_dir: self.show_pin_dir };
            if let Some(tab) = self.tabs.get_mut(self.active) {
                if let Some(c) = shot.comp {
                    tab.lib_sel = c;
                    tab.lib_part = shot.part.max(1);
                    tab.rebuild(&st);
                    tab.view = None;
                }
            }
        }
        if shot.frames == 5 {
            if let Some(tab) = self.tabs.get_mut(self.active) {
                if let Some((x, y, z)) = shot.view {
                    tab.view = Some(View { center: [x, y], zoom: z });
                }
                if let Some(s) = &shot.select {
                    if let Some(i) = tab.scene.objs.iter().position(|o| o.label.starts_with(s.as_str())) {
                        tab.sel = vec![i as u32];
                    }
                }
                if let Some(n) = &shot.highlight {
                    if let Some(i) = tab.nets.iter().position(|x| &x.name == n) {
                        tab.highlight_net(i as u32);
                    }
                }
            }
        }
        if shot.frames == 0 {
            let slot = shot.result.clone();
            let c2 = ctx.clone();
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::ScreenshotCallback::new(move |img| {
                if let Ok(mut g) = slot.lock() {
                    *g = Some(img);
                }
                c2.request_repaint();
            })));
            shot.frames = u32::MAX; // wait for the event
        } else if shot.frames != u32::MAX {
            shot.frames -= 1;
        }
    }

    fn find_next(&mut self) {
        let q = self.find.trim().to_lowercase();
        if q.is_empty() {
            return;
        }
        let Some(tab) = self.tabs.get_mut(self.active) else { return };
        let n = tab.scene.objs.len();
        if n == 0 {
            return;
        }
        for k in 1..=n {
            let i = (tab.find_pos + k) % n;
            let o = &tab.scene.objs[i];
            if o.bb.is_valid() && plain_overbar(&o.label).to_lowercase().contains(&q) {
                tab.find_pos = i;
                let (sel, sub) = if o.parent != NONE { (o.parent, i as u32) } else { (i as u32, NONE) };
                tab.sel = vec![sel];
                tab.sel_sub = sub;
                let bb = o.bb;
                tab.zoom_to(bb);
                return;
            }
        }
        self.errors.push(format!("'{}' not found", self.find));
    }
}

#[allow(dead_code)]
fn unused() {
    let _ = draw::quantize;
}
