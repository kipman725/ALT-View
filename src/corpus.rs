//! Corpus test (`--corpus LIST OUT.tsv [--pdf-dir DIR] [--threads N]`): load, lay out, connect and
//! (optionally) export every file in LIST, catching panics, and write one TSV row per file.
//! A test harness only: the reader's rules come from SCHDOC-FORMAT.md v2.0 alone.

use std::collections::BTreeMap;
use std::io::Write;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

use crate::doc::{DocKind, Document};
use crate::draw::sheet_geom;
use crate::export::{write_pdf, PageSrc};
use crate::fonts::FontIndex;
use crate::scene::{build_lib, build_sheet, Scene, Settings, Shape, NONE, NO_REC};

thread_local! {
    static PANIC_MSG: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

pub const HEADER: &str = "path\tstatus\tkind\tera\tms_load\tms_scene\tms_net\tms_pdf\trecs\tskipped\tobjs\tprims\tnets\twarnings\tnonfinite\toutside\tunrendered\tj_locked\tj_stored_auto\tj_computed\tj_matched\tpdf_bytes\tdropped\tmessage\tjunction_debug";

pub fn run(list: &Path, out: &Path, pdf_dir: Option<PathBuf>, threads: usize) -> std::io::Result<()> {
    let files: Vec<PathBuf> = std::fs::read_to_string(list)?
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .map(PathBuf::from)
        .collect();
    std::panic::set_hook(Box::new(|info| {
        let loc = info.location().map(|l| format!(" at {}:{}", l.file(), l.line())).unwrap_or_default();
        let msg = if let Some(s) = info.payload().downcast_ref::<&str>() {
            s.to_string()
        } else if let Some(s) = info.payload().downcast_ref::<String>() {
            s.clone()
        } else {
            "panic".into()
        };
        PANIC_MSG.with(|m| *m.borrow_mut() = format!("{msg}{loc}"));
    }));
    if let Some(d) = &pdf_dir {
        std::fs::create_dir_all(d)?;
    }
    let fonts = FontIndex::new();
    let next = AtomicUsize::new(0);
    let rows: Mutex<Vec<(usize, String)>> = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..threads.max(1) {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= files.len() {
                    break;
                }
                let pdf = pdf_dir.as_ref().map(|d| d.join(format!("{i:05}.pdf")));
                let row = match catch_unwind(AssertUnwindSafe(|| test_file(&files[i], pdf.as_deref(), &fonts))) {
                    Ok(r) => r,
                    Err(_) => {
                        let m = PANIC_MSG.with(|m| m.borrow().clone());
                        format!("{}\tpanic{}\t{}", files[i].display(), "\t".repeat(21), clean(&m))
                    }
                };
                rows.lock().unwrap().push((i, row));
            });
        }
    });
    let mut rows = rows.into_inner().unwrap();
    rows.sort_by_key(|r| r.0);
    let mut f = std::fs::File::create(out)?;
    writeln!(f, "{HEADER}")?;
    for (_, r) in rows {
        writeln!(f, "{r}")?;
    }
    Ok(())
}

fn clean(s: &str) -> String {
    s.replace(['\t', '\r', '\n'], " ")
}

fn ms(t: Instant) -> String {
    format!("{:.1}", t.elapsed().as_secs_f64() * 1000.0)
}

fn shape_finite(s: &Shape) -> bool {
    let ok = |p: &[f64; 2]| p[0].is_finite() && p[1].is_finite();
    match s {
        Shape::Line { pts, .. } | Shape::Fill { pts, .. } => pts.iter().all(ok),
        Shape::Text { pos, .. } => ok(pos),
        Shape::TextBox { min, max, .. } | Shape::Image { min, max, .. } => ok(min) && ok(max),
    }
}

/// Primitives with a non-finite coordinate, and primitives lying wholly outside the sheet
/// (beyond a margin of one sheet size; objects placed off the sheet occur in real files).
fn geometry_checks(doc: &Document, scene: &Scene) -> (usize, usize) {
    let nonfinite = scene.prims.iter().filter(|p| !shape_finite(&p.shape)).count();
    let g = sheet_geom(doc);
    let (w, h) = (g.w.max(1.0), g.h.max(1.0));
    let outside = scene
        .prims
        .iter()
        .filter(|p| p.bb.is_valid() && (p.bb.max[0] < -w || p.bb.min[0] > 2.0 * w || p.bb.max[1] < -h || p.bb.min[1] > 2.0 * h))
        .count();
    (nonfinite, outside)
}

/// Top-level records that produced no object, by RECORD id (`id:count,…`). Hidden sheet
/// parameters and unlocked junctions (regenerated) are expected to have none.
fn unrendered(doc: &Document, scene: &Scene) -> String {
    let mut has = vec![false; doc.recs.len()];
    for o in &scene.objs {
        if o.rec != NO_REC && o.rec < has.len() && o.parent == NONE {
            has[o.rec] = true;
        }
    }
    let mut hist: BTreeMap<i32, usize> = BTreeMap::new();
    for (i, r) in doc.recs.iter().enumerate().skip(1) {
        if r.owner != Some(0) || r.skip || has[i] {
            continue;
        }
        let id = r.id();
        if (id == 41 && r.p.bool("IsHidden")) || (id == 29 && !r.p.bool("Locked")) {
            continue;
        }
        // hidden free-standing labels, and records with nothing to draw: entries without an owner
        // box (16, 216), a second sheet record (31), implementation records (44-48), and the
        // object kinds of §6.x whose content the spec leaves open (40, 104-152, 200, 240, 241)
        if (matches!(id, 32 | 33 | 34 | 217 | 222 | 223) && r.p.bool("IsHidden"))
            || matches!(id, 16 | 216 | 31 | 40 | 44..=48 | 104..=152 | 200 | 240 | 241)
            || !(1..=255).contains(&id)
            || id > 226 // unknown ids: kept, never drawn (§10 step 12)
        {
            continue;
        }
        *hist.entry(id).or_default() += 1;
    }
    hist.iter().map(|(k, v)| format!("{k}:{v}")).collect::<Vec<_>>().join(",")
}

fn test_file(path: &Path, pdf: Option<&Path>, fonts: &FontIndex) -> String {
    let st = Settings { show_pin_dir: true };
    let t = Instant::now();
    let doc = match Document::load(path) {
        Ok(d) => d,
        Err(e) => return format!("{}\terror\t\t\t{}{}\t{}", path.display(), ms(t), "\t".repeat(18), clean(&e)),
    };
    let t_load = ms(t);
    let skipped = doc.recs.iter().filter(|r| r.skip).count();
    match doc.kind {
        DocKind::Sheet => {
            let t = Instant::now();
            let mut scene = build_sheet(&doc, &st);
            let t_scene = ms(t);
            let t = Instant::now();
            let nets = crate::net::compute(&mut scene);
            let t_net = ms(t);
            let (t_pdf, bytes) = match pdf {
                Some(out) => {
                    let t = Instant::now();
                    let pages = [PageSrc { doc: &doc, scene: &scene, title: doc.name.clone() }];
                    match write_pdf(out, &pages, fonts) {
                        Ok(_) => (ms(t), std::fs::metadata(out).map(|m| m.len()).unwrap_or(0).to_string()),
                        Err(e) => (ms(t), format!("ERR {}", clean(&e))),
                    }
                }
                None => (String::new(), String::new()),
            };
            let (nonfinite, outside) = geometry_checks(&doc, &scene);
            let j = scene.junctions;
            format!(
                "{}\tok\tsheet\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
                path.display(),
                doc.era,
                t_load,
                t_scene,
                t_net,
                t_pdf,
                doc.recs.len(),
                skipped,
                scene.objs.iter().filter(|o| o.parent == NONE).count(),
                scene.prims.len(),
                nets.len(),
                doc.warnings.len(),
                nonfinite,
                outside,
                unrendered(&doc, &scene),
                j.locked,
                j.stored_auto,
                j.computed,
                j.matched,
                bytes,
                clean(&doc.dropped.join("; ")),
                clean(&doc.warnings.join("; ")),
                scene.junction_debug.join(","),
            )
        }
        DocKind::Library => {
            let t = Instant::now();
            let mut prims = 0;
            let mut nonfinite = 0;
            for (i, c) in doc.lib.iter().enumerate() {
                for part in 1..=c.parts {
                    let s = build_lib(&doc, i, part, 0, &st);
                    prims += s.prims.len();
                    nonfinite += s.prims.iter().filter(|p| !shape_finite(&p.shape)).count();
                }
            }
            format!(
                "{}\tok\tlibrary\t{}\t{}\t{}\t\t\t{}\t{}\t{}\t{}\t\t{}\t{}{}\t{}",
                path.display(),
                doc.era,
                t_load,
                ms(t),
                doc.lib.len(),
                skipped,
                doc.lib.len(),
                prims,
                doc.warnings.len(),
                nonfinite,
                "\t".repeat(8),
                clean(&doc.warnings.join("; ")),
            )
        }
    }
}
