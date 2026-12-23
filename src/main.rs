//! Stand-alone viewer for Altium Designer schematics (.SchDoc) and schematic libraries (.SchLib).
//!
//! Source of information: the reader is built from one document only, SCHDOC-FORMAT.md Version 2.0
//! (2026-12-23), in the repository root. Every `§` reference in this crate is a section of that
//! version; behaviour it leaves unresolved (its §11) is marked as the viewer's own choice.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod corpus;
mod doc;
mod draw;
mod export;
mod fonts;
mod net;
mod props;
mod scene;

use std::path::PathBuf;

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(|s| s == "--dump").unwrap_or(false) {
        // diagnostic: parse files and print a summary, no window
        for f in &args[1..] {
            dump(&PathBuf::from(f));
        }
        return Ok(());
    }
    if args.first().map(|s| s == "--corpus").unwrap_or(false) {
        // corpus test: --corpus LIST OUT.tsv [--pdf-dir DIR] [--threads N]
        let list = PathBuf::from(args.get(1).cloned().unwrap_or_default());
        let out = PathBuf::from(args.get(2).cloned().unwrap_or_else(|| "corpus.tsv".into()));
        let mut pdf = None;
        let mut threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
        let mut it = args.iter().skip(3);
        while let Some(a) = it.next() {
            match a.as_str() {
                "--pdf-dir" => pdf = it.next().map(PathBuf::from),
                "--threads" => threads = it.next().and_then(|s| s.parse().ok()).unwrap_or(threads),
                _ => {}
            }
        }
        if let Err(e) = corpus::run(&list, &out, pdf, threads) {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return Ok(());
    }
    if let Some(i) = args.iter().position(|a| a == "--pdf" || a == "--print-to-pdf") {
        // headless: export the given files to one PDF (libraries: --comp N, --part N);
        // --print-to-pdf prints through the Windows printer path to "Microsoft Print to PDF"
        let via_printer = args[i] == "--print-to-pdf";
        let out = PathBuf::from(args.get(i + 1).cloned().unwrap_or_else(|| "out.pdf".into()));
        let mut comp = 0usize;
        let mut part = 1u32;
        let mut files = Vec::new();
        let mut it = args.iter().enumerate();
        while let Some((k, a)) = it.next() {
            match a.as_str() {
                "--pdf" | "--print-to-pdf" => {
                    it.next();
                }
                "--comp" => comp = it.next().and_then(|(_, s)| s.parse().ok()).unwrap_or(0),
                "--part" => part = it.next().and_then(|(_, s)| s.parse().ok()).unwrap_or(1),
                _ if k != i + 1 => files.push(PathBuf::from(a)),
                _ => {}
            }
        }
        let st = scene::Settings { show_pin_dir: true };
        let mut loaded = Vec::new();
        for f in &files {
            match doc::Document::load(f) {
                Ok(d) => {
                    let s = match d.kind {
                        doc::DocKind::Sheet => scene::build_sheet(&d, &st),
                        doc::DocKind::Library => scene::build_lib(&d, comp, part, 0, &st),
                    };
                    loaded.push((d, s));
                }
                Err(e) => eprintln!("{}: {e}", f.display()),
            }
        }
        let pages: Vec<export::PageSrc> = loaded.iter().map(|(d, s)| export::PageSrc { doc: d, scene: s, title: d.name.clone() }).collect();
        let fonts = fonts::FontIndex::new();
        #[cfg(windows)]
        if via_printer {
            let full = std::path::absolute(&out).unwrap_or(out.clone());
            match export::print::print_to_printer("Microsoft Print to PDF", Some(&full.to_string_lossy()), &pages, &fonts, "test") {
                Ok(n) => println!("{}: {n} pages printed", full.display()),
                Err(e) => eprintln!("{e}"),
            }
            return Ok(());
        }
        let _ = via_printer;
        match export::write_pdf(&out, &pages, &fonts) {
            Ok(n) => println!("{}: {n} pages", out.display()),
            Err(e) => eprintln!("{e}"),
        }
        return Ok(());
    }
    let mut files: Vec<PathBuf> = Vec::new();
    let mut shot: Option<app::Shot> = None;
    let mut it = args.into_iter();
    while let Some(a) = it.next() {
        fn shot_mut(s: &mut Option<app::Shot>) -> &mut app::Shot {
            s.get_or_insert_with(|| app::Shot {
                path: PathBuf::from("screenshot.png"),
                frames: 20,
                view: None,
                comp: None,
                part: 1,
                select: None,
                highlight: None,
                size: None,
                result: Default::default(),
            })
        }
        match a.as_str() {
            "--screenshot" => shot_mut(&mut shot).path = PathBuf::from(it.next().unwrap_or_default()),
            "--view" => {
                let v: Vec<f64> = it.next().unwrap_or_default().split(',').filter_map(|s| s.parse().ok()).collect();
                if v.len() == 3 {
                    shot_mut(&mut shot).view = Some((v[0], v[1], v[2]));
                }
            }
            "--comp" => shot_mut(&mut shot).comp = it.next().and_then(|s| s.parse().ok()),
            "--part" => shot_mut(&mut shot).part = it.next().and_then(|s| s.parse().ok()).unwrap_or(1),
            "--select" => shot_mut(&mut shot).select = it.next(),
            "--highlight" => shot_mut(&mut shot).highlight = it.next(),
            "--size" => {
                let v: Vec<f32> = it.next().unwrap_or_default().split('x').filter_map(|s| s.parse().ok()).collect();
                if v.len() == 2 {
                    shot_mut(&mut shot).size = Some((v[0], v[1]));
                }
            }
            _ => files.push(PathBuf::from(a)),
        }
    }
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1500.0, 950.0])
            .with_min_inner_size([600.0, 400.0])
            .with_drag_and_drop(true)
            .with_title("Altium Schematic Viewer"),
        ..Default::default()
    };
    eframe::run_native("Altium Schematic Viewer", options, Box::new(move |cc| Ok(Box::new(app::App::new(cc, files, shot)))))
}

fn dump(path: &std::path::Path) {
    match doc::Document::load(path) {
        Ok(d) => {
            let st = scene::Settings { show_pin_dir: true };
            match d.kind {
                doc::DocKind::Sheet => {
                    let mut s = scene::build_sheet(&d, &st);
                    let nets = net::compute(&mut s);
                    println!(
                        "{}: sheet {} recs={} objs={} prims={} nets={} images={} fonts={} warnings={}",
                        d.name,
                        d.era,
                        d.recs.len(),
                        s.objs.iter().filter(|o| o.parent == scene::NONE).count(),
                        s.prims.len(),
                        nets.len(),
                        d.images.len(),
                        d.fonts.len(),
                        d.warnings.len()
                    );
                }
                doc::DocKind::Library => {
                    println!("{}: library {} components={}", d.name, d.era, d.lib.len());
                    for (i, c) in d.lib.iter().enumerate() {
                        let s = scene::build_lib(&d, i, 1, 0, &st);
                        let pins = c.recs.iter().filter(|r| r.id() == 2).count();
                        println!("  {} parts={} recs={} pins={} prims={}", c.name, c.parts, c.recs.len(), pins, s.prims.len());
                    }
                }
            }
        }
        Err(e) => println!("{}: ERROR {e}", path.display()),
    }
}
