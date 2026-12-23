//! Maps Altium font names to the installed TrueType fonts and registers them with egui.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

/// Windows cell height (usWinAscent + usWinDescent) in em, per egui family name.
static CELL: Mutex<Option<HashMap<String, f64>>> = Mutex::new(None);

/// Cell height in em of a font file (usWinAscent + usWinDescent over unitsPerEm). §6.31.2: a
/// font's `Size` is its cell height, not its em: Times New Roman 10 has an em of 9.03 units.
pub fn cell_of(data: &[u8], index: u32) -> f64 {
    let Ok(f) = ttf_parser::Face::parse(data, index) else { return 1.0 };
    let upem = f.units_per_em() as f64;
    let c = match f.tables().os2 {
        Some(os2) => os2.windows_ascender() as f64 - os2.windows_descender() as f64,
        None => f.ascender() as f64 - f.descender() as f64,
    };
    if upem > 0.0 && c > 0.0 { c / upem } else { 1.0 }
}

/// Cell height in em of a registered Altium font (1.0 until its file is loaded).
pub fn cell(name: &str, bold: bool, italic: bool) -> f64 {
    let FontFamily::Name(k) = FontIndex::family(name, bold, italic) else { return 1.0 };
    CELL.lock().ok().and_then(|m| m.as_ref().and_then(|m| m.get(&*k).copied())).unwrap_or(1.0)
}

use eframe::egui::{self, FontData, FontDefinitions, FontFamily};

pub struct FontIndex {
    /// lower-case "family [bold] [italic]" → (file, ttc index)
    files: HashMap<String, (PathBuf, u32)>,
    loaded: HashSet<String>,
    defs: FontDefinitions,
    fallback_cjk: Option<String>,
}

impl FontIndex {
    pub fn new() -> Self {
        let mut files = HashMap::new();
        #[cfg(windows)]
        {
            use winreg::enums::*;
            use winreg::RegKey;
            let windir = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
            let fonts_dir = PathBuf::from(windir).join("Fonts");
            let sources = [
                (RegKey::predef(HKEY_LOCAL_MACHINE), "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Fonts"),
                (RegKey::predef(HKEY_CURRENT_USER), "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Fonts"),
            ];
            for (root, path) in sources {
                let Ok(key) = root.open_subkey(path) else { continue };
                for (name, value) in key.enum_values().flatten() {
                    let file: String = value.to_string();
                    let file = file.trim_matches('"').to_string();
                    let full = if file.contains('\\') || file.contains('/') { PathBuf::from(&file) } else { fonts_dir.join(&file) };
                    let base = name.split(" (").next().unwrap_or(&name).to_string();
                    for (idx, face) in base.split(" & ").enumerate() {
                        files.entry(face.trim().to_lowercase()).or_insert((full.clone(), idx as u32));
                    }
                }
            }
        }
        let mut defs = FontDefinitions::default();
        // keep egui's own fonts for the UI
        let _ = &mut defs;
        FontIndex { files, loaded: HashSet::new(), defs, fallback_cjk: None }
    }

    /// The egui family used for an Altium font.
    pub fn family(name: &str, bold: bool, italic: bool) -> FontFamily {
        FontFamily::Name(Arc::from(format!("alt:{}:{}{}", name.to_lowercase(), u8::from(bold), u8::from(italic))))
    }

    /// Font file (and collection index) for an Altium font name and style.
    pub fn file_for(&self, name: &str, bold: bool, italic: bool) -> Option<(PathBuf, u32)> {
        self.find(name, bold, italic)
    }

    fn find(&self, name: &str, bold: bool, italic: bool) -> Option<(PathBuf, u32)> {
        let n = name.to_lowercase();
        let mut cands = Vec::new();
        match (bold, italic) {
            (true, true) => cands.push(format!("{n} bold italic")),
            (true, false) => cands.push(format!("{n} bold")),
            (false, true) => cands.push(format!("{n} italic")),
            _ => {}
        }
        cands.push(n.clone());
        cands.push(format!("{n} regular"));
        for c in cands {
            if let Some(f) = self.files.get(&c) {
                return Some(f.clone());
            }
        }
        None
    }

    fn load_data(&mut self, key: &str, file: &(PathBuf, u32)) -> bool {
        if self.defs.font_data.contains_key(key) {
            return true;
        }
        match std::fs::read(&file.0) {
            Ok(bytes) => {
                let mut fd = FontData::from_owned(bytes);
                fd.index = file.1;
                self.defs.font_data.insert(key.to_string(), Arc::new(fd));
                true
            }
            Err(_) => false,
        }
    }

    /// Register the given fonts; returns true when egui's fonts must be updated.
    pub fn ensure(&mut self, ctx: &egui::Context, fonts: &[(String, bool, bool)], need_cjk: bool) -> bool {
        let mut changed = false;
        if need_cjk && self.fallback_cjk.is_none() {
            for cand in ["microsoft yahei", "simsun", "ms gothic", "malgun gothic", "arial unicode ms"] {
                if let Some(f) = self.files.get(cand).cloned() {
                    let key = format!("file:{cand}");
                    if self.load_data(&key, &f) {
                        self.fallback_cjk = Some(key);
                        changed = true;
                        // add to already registered families
                        let fb = self.fallback_cjk.clone().unwrap();
                        for (fam, list) in self.defs.families.iter_mut() {
                            if matches!(fam, FontFamily::Name(n) if n.starts_with("alt:")) && !list.contains(&fb) {
                                list.insert(1, fb.clone());
                            }
                        }
                        break;
                    }
                }
            }
        }
        for (name, bold, italic) in fonts {
            let fam = Self::family(name, *bold, *italic);
            let fk = match &fam {
                FontFamily::Name(n) => n.to_string(),
                _ => continue,
            };
            if self.loaded.contains(&fk) {
                continue;
            }
            self.loaded.insert(fk.clone());
            let mut list = Vec::new();
            let file = self
                .find(name, *bold, *italic)
                .or_else(|| self.find(name, false, false))
                .or_else(|| self.find("arial", *bold, *italic))
                .or_else(|| self.find("arial", false, false));
            if let Some(f) = file {
                let key = format!("file:{}#{}", f.0.display(), f.1);
                if self.load_data(&key, &f) {
                    let c = self.defs.font_data.get(&key).map(|d| cell_of((*d.font).as_ref(), d.index)).unwrap_or(1.0);
                    if let Ok(mut m) = CELL.lock() {
                        m.get_or_insert_with(HashMap::new).insert(fk.clone(), c);
                    }
                    list.push(key);
                }
            }
            if let Some(fb) = &self.fallback_cjk {
                list.push(fb.clone());
            }
            if let Some(prop) = self.defs.families.get(&FontFamily::Proportional) {
                for k in prop.clone() {
                    if !list.contains(&k) {
                        list.push(k);
                    }
                }
            }
            self.defs.families.insert(fam, list);
            changed = true;
        }
        if changed {
            ctx.set_fonts(self.defs.clone());
        }
        changed
    }
}
