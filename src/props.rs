//! `|KEY=VALUE|…` property lists of Altium schematic records (SCHDOC-FORMAT v2.1 §3–§4).

use std::collections::HashMap;

use eframe::egui::Color32;

/// One record's properties. Keys are stored lower-case (keys are case-insensitive, §4.10);
/// `%UTF8%` twins are stored under `%utf8%<key>`.
#[derive(Clone, Debug, Default)]
pub struct Props {
    map: HashMap<String, Vec<u8>>,
    /// Keys in file order (original spelling), for the raw-field view.
    order: Vec<String>,
}

impl Props {
    /// Parse a text payload (latin-1 bytes, NUL already stripped). Accepts payloads
    /// without a leading `|`, skips empty fields, splits at the first `=`.
    pub fn parse(payload: &[u8]) -> Props {
        let mut p = Props::default();
        for field in payload.split(|&b| b == b'|') {
            if field.is_empty() {
                continue;
            }
            let Some(eq) = field.iter().position(|&b| b == b'=') else { continue };
            let key = latin1(&field[..eq]);
            p.set_raw(&key, field[eq + 1..].to_vec());
        }
        p
    }

    pub fn set_raw(&mut self, key: &str, value: Vec<u8>) {
        let mut lk = key.to_ascii_lowercase();
        while lk.starts_with("%utf8%%utf8%") {
            lk.drain(..6);
        }
        if !self.map.contains_key(&lk) {
            self.order.push(key.to_string());
        }
        self.map.insert(lk, value); // last wins (§3.2)
    }

    pub fn set(&mut self, key: &str, value: &str) {
        self.set_raw(key, value.as_bytes().to_vec());
    }

    pub fn raw(&self, key: &str) -> Option<&[u8]> {
        self.map.get(&key.to_ascii_lowercase()).map(|v| v.as_slice())
    }

    pub fn has(&self, key: &str) -> bool {
        self.map.contains_key(&key.to_ascii_lowercase())
    }

    /// Decoded string (§4.5–4.7): prefer the `%UTF8%` twin (`¦` → `|`), else ANSI cp1252
    /// with the 0x8E pipe stand-in.
    pub fn str(&self, key: &str) -> String {
        let lk = key.to_ascii_lowercase();
        if let Some(u) = self.map.get(&format!("%utf8%{lk}")) {
            return String::from_utf8_lossy(u).replace('¦', "|");
        }
        match self.map.get(&lk) {
            Some(v) => decode_ansi(v),
            None => String::new(),
        }
    }

    pub fn opt_str(&self, key: &str) -> Option<String> {
        if self.has(key) || self.has(&format!("%utf8%{key}")) { Some(self.str(key)) } else { None }
    }

    pub fn int(&self, key: &str) -> i64 {
        self.raw(key).and_then(|v| latin1(v).trim().parse::<f64>().ok()).map(|f| f as i64).unwrap_or(0)
    }

    pub fn int_or(&self, key: &str, d: i64) -> i64 {
        if self.has(key) { self.int(key) } else { d }
    }

    pub fn float(&self, key: &str) -> f64 {
        self.raw(key)
            .and_then(|v| latin1(v).trim().replace(',', ".").parse::<f64>().ok())
            .unwrap_or(0.0)
    }

    pub fn bool(&self, key: &str) -> bool {
        match self.raw(key) {
            Some(v) => {
                let s = latin1(v).trim().to_ascii_uppercase();
                s == "T" || s == "TRUE" || s == "1"
            }
            None => false,
        }
    }

    pub fn bool_or(&self, key: &str, d: bool) -> bool {
        if self.has(key) { self.bool(key) } else { d }
    }

    /// Coordinate in DXP units: `K + K_Frac / 100000` (§4.2).
    pub fn coord(&self, key: &str) -> f64 {
        self.int(key) as f64 + self.int(&format!("{key}_Frac")) as f64 / 100000.0
    }

    /// Delphi TColor (low byte red), masked to 24 bits.
    pub fn color(&self, key: &str) -> Color32 {
        tcolor(self.int(key))
    }

    pub fn color_or(&self, key: &str, d: i64) -> Color32 {
        tcolor(if self.has(key) { self.int(key) } else { d })
    }

    pub fn id(&self) -> i32 {
        self.int_or("RECORD", -1) as i32
    }

    /// Point list (§4.3): `LocationCount` + `Xn/Yn`, then `ExtraLocationCount` + `EXn/EYn` from 51.
    pub fn points(&self) -> Vec<[f64; 2]> {
        let n = self.int("LocationCount").max(0) as usize;
        let mut v = Vec::with_capacity(n);
        for i in 1..=n {
            v.push([self.coord(&format!("X{i}")), self.coord(&format!("Y{i}"))]);
        }
        let extra = self.int("ExtraLocationCount").max(0) as usize;
        for i in 51..51 + extra {
            v.push([self.coord(&format!("EX{i}")), self.coord(&format!("EY{i}"))]);
        }
        v
    }

    /// All fields as display strings, in file order (twins folded into the plain key).
    pub fn fields(&self) -> Vec<(String, String)> {
        let mut out = Vec::new();
        for k in &self.order {
            let lk = k.to_ascii_lowercase();
            if lk.starts_with("%utf8%") {
                continue;
            }
            out.push((k.clone(), self.str(k)));
        }
        out
    }
}

pub fn tcolor(v: i64) -> Color32 {
    let v = (v & 0xFF_FFFF) as u32;
    Color32::from_rgb((v & 0xFF) as u8, ((v >> 8) & 0xFF) as u8, ((v >> 16) & 0xFF) as u8)
}

pub fn latin1(b: &[u8]) -> String {
    b.iter().map(|&c| c as char).collect()
}

/// ANSI value: `8E 8E` → `Ž`, single `8E` → `|`, rest cp1252 (lenient).
pub fn decode_ansi(v: &[u8]) -> String {
    let mut out = String::with_capacity(v.len());
    let mut run: Vec<u8> = Vec::new();
    let flush = |run: &mut Vec<u8>, out: &mut String| {
        if !run.is_empty() {
            let (s, _, _) = encoding_rs::WINDOWS_1252.decode(run);
            out.push_str(&s);
            run.clear();
        }
    };
    let mut i = 0;
    while i < v.len() {
        if v[i] == 0x8E {
            flush(&mut run, &mut out);
            if i + 1 < v.len() && v[i + 1] == 0x8E {
                out.push('Ž');
                i += 2;
            } else {
                out.push('|');
                i += 1;
            }
        } else {
            run.push(v[i]);
            i += 1;
        }
    }
    flush(&mut run, &mut out);
    out
}

/// Text frame / note text (§4.8): `~1` newline, `~2` `|`, `~~` `~`.
pub fn decode_tilde(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        if c == '~' {
            match it.peek() {
                Some('1') => {
                    it.next();
                    out.push('\n');
                }
                Some('2') => {
                    it.next();
                    out.push('|');
                }
                Some('~') => {
                    it.next();
                    out.push('~');
                }
                _ => out.push('~'),
            }
        } else if c == '\r' {
            // keep \n only
        } else {
            out.push(c);
        }
    }
    out
}
