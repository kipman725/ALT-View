//! Loading `.SchDoc` and `.SchLib` files (OLE container, record framing, SchLib binary pins).

use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};

use crate::props::{latin1, Props};

#[derive(Clone, Debug)]
pub struct Rec {
    pub p: Props,
    /// Index of the owning record in the same `recs` vector (None for the root).
    pub owner: Option<usize>,
    /// `IgnoreOnLoad=T` continuation chunk: keep its index, never draw it.
    pub skip: bool,
}

impl Rec {
    pub fn id(&self) -> i32 {
        self.p.id()
    }
}

#[derive(Clone, Debug)]
pub struct FontSpec {
    pub name: String,
    pub size: f32,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocKind {
    Sheet,
    Library,
}

#[derive(Clone, Debug)]
pub struct LibComp {
    pub name: String,
    pub description: String,
    /// Number of parts (PartCount − 1, at least 1).
    pub parts: u32,
    pub display_modes: u32,
    /// recs[0] is the component record.
    pub recs: Vec<Rec>,
}

#[derive(Clone, Debug)]
pub struct Document {
    pub path: PathBuf,
    pub name: String,
    pub kind: DocKind,
    /// Header record of FileHeader (keys of the header line).
    pub header: Props,
    /// Sheet options (the RECORD=31 for a SchDoc, the FileHeader for a SchLib).
    pub sheet: Props,
    pub fonts: Vec<FontSpec>,
    /// SchDoc: FileHeader objects (0 = sheet) followed by the Additional records.
    pub recs: Vec<Rec>,
    pub additional_base: usize,
    /// Embedded images: lower-case name → inflated bytes (BMP, maybe + trailer).
    pub images: HashMap<String, Vec<u8>>,
    pub lib: Vec<LibComp>,
    /// Sheet (document) parameters, lower-case name → value.
    pub params: HashMap<String, String>,
    pub era: String,
    pub warnings: Vec<String>,
    /// Load-time normalisations Altium applies (SCHDOC-FORMAT v2.1 §10 step 9a) that hid stored records.
    pub dropped: Vec<String>,
}

pub struct RawRecord {
    pub flags: u8,
    pub data: Vec<u8>,
}

/// `[u24 LE length][u8 flags][payload]*` (§3.1). Text payloads lose their trailing NUL.
/// Compare a stream header's `Weight` with the records that follow it. All records are read
/// whatever it says; Altium Designer reads no more than `Weight` (§3.3, §10 step 2).
fn check_weight(stream: &str, recs: &[RawRecord], warnings: &mut Vec<String>) {
    let Some(h) = recs.first() else { return };
    let hp = Props::parse(&h.data);
    if !hp.has("Weight") {
        return;
    }
    let (wt, n) = (hp.int("Weight"), recs.len() as i64 - 1);
    if wt != n {
        let note = if n > wt { format!(": Altium Designer loads only the first {wt}") } else { String::new() };
        warnings.push(format!("{stream}: header Weight={wt} but {n} records follow{note}"));
    }
}

pub fn split_records(bytes: &[u8], warnings: &mut Vec<String>) -> Vec<RawRecord> {
    let mut out = Vec::new();
    let mut i = 0usize;
    while i + 4 <= bytes.len() {
        let n = bytes[i] as usize | (bytes[i + 1] as usize) << 8 | (bytes[i + 2] as usize) << 16;
        let flags = bytes[i + 3];
        if i + 4 + n > bytes.len() {
            warnings.push(format!("truncated record at byte {i}"));
            break;
        }
        let mut data = bytes[i + 4..i + 4 + n].to_vec();
        if flags == 0 && data.last() == Some(&0) {
            data.pop(); // one trailing NUL (§10 step 2)
        }
        out.push(RawRecord { flags, data });
        i += 4 + n;
    }
    out
}

type Cfb = cfb::CompoundFile<std::fs::File>;

fn read_stream(cf: &mut Cfb, path: &str) -> Option<Vec<u8>> {
    let mut s = cf.open_stream(path).ok()?;
    let mut v = Vec::new();
    s.read_to_end(&mut v).ok()?;
    Some(v)
}

/// Binary `[0xD0][u8 len][name][u32 zlen][zlib]` entry (Storage images, SchLib pin side streams).
fn parse_binary_entry(d: &[u8]) -> Option<(String, Vec<u8>)> {
    if d.len() < 6 {
        return None;
    }
    let nl = d[1] as usize;
    let name = latin1(d.get(2..2 + nl)?);
    let z = d.get(2 + nl + 4..)?;
    let mut dec = flate2::read::ZlibDecoder::new(z);
    let mut out = Vec::new();
    dec.read_to_end(&mut out).ok()?;
    Some((name, out))
}

fn parse_images(bytes: &[u8], images: &mut HashMap<String, Vec<u8>>, w: &mut Vec<String>) {
    for r in split_records(bytes, w) {
        if r.flags == 1 {
            if let Some((name, data)) = parse_binary_entry(&r.data) {
                images.insert(name.to_lowercase(), data);
            }
        }
    }
}

pub fn parse_fonts(p: &Props) -> Vec<FontSpec> {
    let n = p.int("FontIdCount").max(0) as usize;
    let mut v = Vec::with_capacity(n);
    for i in 1..=n {
        let mut name = p.str(&format!("FontName{i}"));
        if name.is_empty() {
            name = "Times New Roman".into();
        }
        let size = p.int(&format!("Size{i}")) as f32;
        v.push(FontSpec {
            name,
            size: if size <= 0.0 { 10.0 } else { size },
            bold: p.bool(&format!("Bold{i}")),
            italic: p.bool(&format!("Italic{i}")),
            underline: p.bool(&format!("Underline{i}")),
        });
    }
    if v.is_empty() {
        v.push(FontSpec { name: "Times New Roman".into(), size: 10.0, bold: false, italic: false, underline: false });
    }
    v
}

impl Document {
    pub fn font(&self, id: i64) -> &FontSpec {
        let i = if id >= 1 && (id as usize) <= self.fonts.len() { id as usize - 1 } else { 0 };
        &self.fonts[i]
    }

    pub fn system_font(&self) -> i64 {
        self.sheet.int_or("SystemFont", 1)
    }

    pub fn load(path: &Path) -> Result<Document, String> {
        let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let name = path.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        if bytes.len() >= 8 && bytes[..8] == [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1] {
            let f = std::fs::File::open(path).map_err(|e| e.to_string())?;
            let mut cf = cfb::CompoundFile::open(f).map_err(|e| format!("not a valid OLE file: {e}"))?;
            let fh = read_stream(&mut cf, "/FileHeader").ok_or("no FileHeader stream")?;
            let mut w = Vec::new();
            let recs = split_records(&fh, &mut w);
            let header = recs.first().map(|r| Props::parse(&r.data)).unwrap_or_default();
            let htext = header.str("HEADER");
            if htext.contains("Library") {
                Self::load_lib(path, name, cf, header, w)
            } else {
                // a SchLib header's Weight counts components, not FileHeader records
                check_weight("FileHeader", &recs, &mut w);
                Self::load_sheet_bin(path, name, cf, recs, header, w)
            }
        } else if bytes.starts_with(b"|HEADER=") || bytes.starts_with(b"HEADER=") {
            Self::load_ascii(path, name, &bytes)
        } else {
            Err("Not an Altium schematic document or library (no OLE signature)".into())
        }
    }

    fn finish(mut self) -> Self {
        self.fonts = parse_fonts(&self.sheet);
        // sheet parameters: top-level RECORD=41
        if self.kind == DocKind::Sheet {
            for r in &self.recs {
                if r.id() == 41 && r.owner == Some(0) {
                    let n = r.p.str("Name");
                    let t = r.p.str("Text");
                    if !n.is_empty() {
                        self.params.insert(n.to_lowercase(), t);
                    }
                }
            }
        }
        if self.kind == DocKind::Sheet {
            self.normalise();
        }
        let mv = self.header.opt_str("MinorVersion");
        self.era = match mv {
            None => "E0".into(),
            Some(v) if v.trim() == "2" => {
                if self.header.fields().iter().any(|(k, _)| k == "WEIGHT") { "E1".into() } else { "E2".into() }
            }
            Some(v) => format!("E3 (MinorVersion {})", v.trim()),
        };
        self
    }

    /// What Altium Designer discards when it opens a sheet (§9.4, §10 step 9a), so the view matches its.
    /// The records stay in `recs` (shown in the record fields) but are marked `skip`.
    fn normalise(&mut self) {
        let n = self.recs.len();
        // records 220-223 (FPGA code symbols) and everything they own
        let mut code = 0;
        for i in 0..n {
            let r = &self.recs[i];
            let own_code = r.owner.map_or(false, |o| o < n && o != i && matches!(self.recs[o].id(), 220..=223) && self.recs[o].skip);
            if (matches!(r.id(), 220..=223) || own_code) && !r.skip {
                self.recs[i].skip = true;
                code += 1;
            }
        }
        if code > 0 {
            self.dropped.push(format!("{code} code-symbol records (220-223): Altium Designer discards them on load (§6.220-6.223)"));
        }
        // `Description` parameters of components and sheet symbols
        let mut desc = 0;
        for i in 0..n {
            let r = &self.recs[i];
            if r.id() == 41 && !r.skip && r.p.str("Name").eq_ignore_ascii_case("Description") {
                if let Some(o) = r.owner.filter(|&o| o < n && o != i) {
                    if matches!(self.recs[o].id(), 1 | 15) {
                        self.recs[i].skip = true;
                        desc += 1;
                    }
                }
            }
        }
        if desc > 0 {
            self.dropped.push(format!("{desc} `Description` parameters of components/sheet symbols: Altium Designer drops them on load (§6.41.1)"));
        }
        // one -1 harness-type label (217) per connector: a later one replaces an earlier one
        let mut last: HashMap<usize, usize> = HashMap::new();
        let mut dup = 0;
        for i in 0..n {
            let r = &self.recs[i];
            if r.id() == 217 && !r.skip && r.p.int("IndexInSheet") == -1 {
                if let Some(o) = r.owner {
                    if let Some(prev) = last.insert(o, i) {
                        self.recs[prev].skip = true;
                        dup += 1;
                    }
                }
            }
        }
        if dup > 0 {
            self.dropped.push(format!("{dup} extra harness-type labels (217 with IndexInSheet=-1): Altium Designer keeps the last per connector (§6.217)"));
        }
    }

    fn load_sheet_bin(
        path: &Path,
        name: String,
        mut cf: Cfb,
        recs: Vec<RawRecord>,
        header: Props,
        mut w: Vec<String>,
    ) -> Result<Document, String> {
        let mut out: Vec<Rec> = Vec::new();
        for r in recs.iter().skip(1) {
            if r.flags != 0 {
                continue;
            }
            let p = Props::parse(&r.data);
            out.push(Self::mk_rec(p, out.is_empty()));
        }
        if out.is_empty() {
            return Err("FileHeader holds no records".into());
        }
        let additional_base = out.len();
        if let Some(add) = read_stream(&mut cf, "/Additional") {
            let arecs = split_records(&add, &mut w);
            check_weight("Additional", &arecs, &mut w);
            for r in arecs.iter().skip(1) {
                if r.flags != 0 {
                    continue;
                }
                let p = Props::parse(&r.data);
                let owner = if p.bool("OwnerIndexAdditionalList") {
                    Some(additional_base + p.int("OwnerIndex").max(0) as usize)
                } else {
                    Some(0)
                };
                let skip = p.bool("IgnoreOnLoad");
                out.push(Rec { p, owner, skip });
            }
        }
        let mut images = HashMap::new();
        if let Some(st) = read_stream(&mut cf, "/Storage") {
            parse_images(&st, &mut images, &mut w);
        }
        let sheet = out[0].p.clone();
        Ok(Document {
            path: path.to_path_buf(),
            name,
            kind: DocKind::Sheet,
            header,
            sheet,
            fonts: vec![],
            recs: out,
            additional_base,
            images,
            lib: vec![],
            params: HashMap::new(),
            era: String::new(),
            warnings: w,
            dropped: vec![],
        }
        .finish())
    }

    fn mk_rec(p: Props, first: bool) -> Rec {
        let owner = if first {
            None
        } else {
            let oi = p.int("OwnerIndex");
            Some(if oi > 0 { oi as usize } else { 0 })
        };
        let skip = p.bool("IgnoreOnLoad");
        Rec { p, owner, skip }
    }

    fn load_ascii(path: &Path, name: String, bytes: &[u8]) -> Result<Document, String> {
        // One record per line; a line ending in `|>` continues (§2.6).
        let mut lines: Vec<Vec<u8>> = Vec::new();
        let mut cur: Vec<u8> = Vec::new();
        for line in bytes.split(|&b| b == b'\n') {
            let mut l = line.to_vec();
            while l.last() == Some(&b'\r') {
                l.pop();
            }
            if l.ends_with(b"|>") {
                cur.extend_from_slice(&l[..l.len() - 2]);
                continue;
            }
            cur.extend_from_slice(&l);
            if !cur.is_empty() {
                lines.push(std::mem::take(&mut cur));
            }
        }
        let header = lines.first().map(|l| Props::parse(l)).unwrap_or_default();
        let mut out: Vec<Rec> = Vec::new();
        let mut section = 0; // 0 FileHeader, 1 icon storage, 2 additional
        let mut additional_base = 0;
        let mut images = HashMap::new();
        for l in lines.iter().skip(1) {
            let p = Props::parse(l);
            if p.has("HEADER") {
                let h = p.str("HEADER");
                if h.contains("Icon storage") {
                    section = 1;
                } else {
                    section = 2;
                    additional_base = out.len();
                }
                continue;
            }
            match section {
                0 => {
                    let first = out.is_empty();
                    out.push(Self::mk_rec(p, first));
                }
                1 => {
                    if p.has("DATA") {
                        let hex = p.str("DATA");
                        let raw: Vec<u8> = (0..hex.len() / 2)
                            .filter_map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).ok())
                            .collect();
                        let mut dec = flate2::read::ZlibDecoder::new(&raw[..]);
                        let mut d = Vec::new();
                        if dec.read_to_end(&mut d).is_ok() {
                            images.insert(p.str("NAME").to_lowercase(), d);
                        }
                    }
                }
                _ => {
                    let owner = if p.bool("OwnerIndexAdditionalList") {
                        Some(additional_base + p.int("OwnerIndex").max(0) as usize)
                    } else {
                        Some(0)
                    };
                    let skip = p.bool("IgnoreOnLoad");
                    out.push(Rec { p, owner, skip });
                }
            }
        }
        if additional_base == 0 {
            additional_base = out.len();
        }
        if out.is_empty() {
            return Err("ASCII file holds no records".into());
        }
        let sheet = out[0].p.clone();
        Ok(Document {
            path: path.to_path_buf(),
            name,
            kind: DocKind::Sheet,
            header,
            sheet,
            fonts: vec![],
            recs: out,
            additional_base,
            images,
            lib: vec![],
            params: HashMap::new(),
            era: String::new(),
            warnings: vec![],
            dropped: vec![],
        }
        .finish())
    }

    fn load_lib(path: &Path, name: String, mut cf: Cfb, header: Props, mut w: Vec<String>) -> Result<Document, String> {
        // Storage names: SectionKeys maps LibRef → storage name, else the LibRef itself (≤ 31 chars).
        let mut section: HashMap<String, String> = HashMap::new();
        if let Some(sk) = read_stream(&mut cf, "/SectionKeys") {
            if let Some(r) = split_records(&sk, &mut w).first() {
                let p = Props::parse(&r.data);
                for i in 0..p.int("KeyCount").max(0) {
                    section.insert(p.str(&format!("LibRef{i}")), p.str(&format!("SectionKey{i}")));
                }
            }
        }
        let storages: Vec<String> = cf
            .read_root_storage()
            .filter(|e| e.is_storage())
            .map(|e| e.name().to_string())
            .collect();
        let n = header.int("CompCount").max(0) as usize;
        let mut comps = Vec::new();
        let mut used = std::collections::HashSet::new();
        let mut entries: Vec<(String, String, String)> = Vec::new(); // libref, descr, storage
        for i in 0..n {
            let lr = header.str(&format!("LibRef{i}"));
            let d = header.str(&format!("CompDescr{i}"));
            let st = section.get(&lr).cloned().unwrap_or_else(|| {
                let s: String = lr.replace('/', "_").chars().take(31).collect();
                s
            });
            entries.push((lr, d, st));
        }
        // storages not listed in the header
        for s in &storages {
            if !entries.iter().any(|e| &e.2 == s) {
                entries.push((s.clone(), String::new(), s.clone()));
            }
        }
        for (lr, descr, st) in entries {
            if !storages.contains(&st) || !used.insert(st.clone()) {
                if !storages.contains(&st) {
                    w.push(format!("component '{lr}': storage '{st}' not found"));
                }
                continue;
            }
            match Self::load_lib_comp(&mut cf, &st, &mut w) {
                Some(recs) => {
                    let cp = &recs[0].p;
                    let name = { let s = cp.str("LibReference"); if s.is_empty() { lr.clone() } else { s } };
                    let description = { let s = cp.str("ComponentDescription"); if s.is_empty() { descr } else { s } };
                    let parts = (cp.int_or("PartCount", 2) - 1).max(1) as u32;
                    let display_modes = cp.int_or("DisplayModeCount", 1).max(1) as u32;
                    comps.push(LibComp { name, description, parts, display_modes, recs });
                }
                None => w.push(format!("component '{lr}': no readable Data stream")),
            }
        }
        let mut images = HashMap::new();
        if let Some(st) = read_stream(&mut cf, "/Storage") {
            parse_images(&st, &mut images, &mut w);
        }
        Ok(Document {
            path: path.to_path_buf(),
            name,
            kind: DocKind::Library,
            sheet: header.clone(),
            header,
            fonts: vec![],
            recs: vec![],
            additional_base: 0,
            images,
            lib: comps,
            params: HashMap::new(),
            era: String::new(),
            warnings: w,
            dropped: vec![],
        }
        .finish())
    }

    fn load_lib_comp(cf: &mut Cfb, st: &str, w: &mut Vec<String>) -> Option<Vec<Rec>> {
        let data = read_stream(cf, &format!("/{st}/Data"))?;
        // side streams keyed by pin index
        let mut side: HashMap<&'static str, HashMap<usize, Vec<u8>>> = HashMap::new();
        for s in ["PinFrac", "PinWideText", "PinFunctionData", "PinPackageLength", "PinSymbolLineWidth"] {
            if let Some(b) = read_stream(cf, &format!("/{st}/{s}")) {
                let mut m = HashMap::new();
                for r in split_records(&b, w) {
                    if r.flags == 1 {
                        if let Some((name, d)) = parse_binary_entry(&r.data) {
                            if let Ok(i) = name.trim().parse::<usize>() {
                                m.insert(i, d);
                            }
                        }
                    }
                }
                side.insert(s, m);
            }
        }
        let mut recs: Vec<Rec> = Vec::new();
        let mut pin_i = 0usize;
        for r in split_records(&data, w) {
            let p = if r.flags == 0 {
                Props::parse(&r.data)
            } else {
                match binary_pin(&r.data) {
                    Some(mut p) => {
                        apply_pin_side(&mut p, pin_i, &side);
                        pin_i += 1;
                        p
                    }
                    None => continue,
                }
            };
            let first = recs.is_empty();
            recs.push(Self::mk_rec(p, first));
        }
        if recs.is_empty() { None } else { Some(recs) }
    }
}

/// SchLib binary pin record (§6.2): converted to the text keys a SchDoc pin uses.
fn binary_pin(d: &[u8]) -> Option<Props> {
    let mut c = Cur { d, i: 0 };
    let id = c.i32()?;
    if id != 2 {
        return None;
    }
    c.u8()?;
    let owner_part = c.i16()?;
    let mode = c.u8()?;
    let s_ie = c.u8()?;
    let s_oe = c.u8()?;
    let s_i = c.u8()?;
    let s_o = c.u8()?;
    let desc = c.pstr()?;
    let formal = c.u8()?;
    let elec = c.u8()?;
    let cong = c.u8()?;
    let len = c.i16()?;
    let x = c.i16()?;
    let y = c.i16()?;
    let color = c.i32()?;
    let name = c.pstr()?;
    let des = c.pstr()?;
    let swap_pin = c.pstr().unwrap_or_default();
    let swap_part = c.pstr().unwrap_or_default();
    let defv = c.pstr().unwrap_or_default();
    let mut p = Props::default();
    p.set("RECORD", "2");
    p.set("OwnerPartId", &owner_part.to_string());
    p.set("OwnerPartDisplayMode", &mode.to_string());
    p.set("SymBol_InnerEdge", &s_ie.to_string());
    p.set("SymBol_OuterEdge", &s_oe.to_string());
    p.set("SymBol_Inner", &s_i.to_string());
    p.set("SymBol_Outer", &s_o.to_string());
    p.set_raw("Description", desc);
    p.set("FormalType", &formal.to_string());
    p.set("Electrical", &elec.to_string());
    p.set("PinConglomerate", &cong.to_string());
    p.set("PinLength", &len.to_string());
    p.set("Location.X", &x.to_string());
    p.set("Location.Y", &y.to_string());
    p.set("Color", &color.to_string());
    p.set_raw("Name", name);
    p.set_raw("Designator", des);
    p.set_raw("SwapIdPin", swap_pin);
    // real '|' inside; keep as is (decode_ansi leaves '|' alone)
    p.set_raw("SwapIDPart", swap_part);
    p.set_raw("DefaultValue", defv);
    Some(p)
}

fn apply_pin_side(p: &mut Props, i: usize, side: &HashMap<&'static str, HashMap<usize, Vec<u8>>>) {
    if let Some(d) = side.get("PinFrac").and_then(|m| m.get(&i)) {
        if d.len() >= 12 {
            let g = |o: usize| i32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]]);
            p.set("Location.X_Frac", &g(0).to_string());
            p.set("Location.Y_Frac", &g(4).to_string());
            p.set("PinLength_Frac", &g(8).to_string());
        }
    }
    for key in ["PinWideText", "PinFunctionData"] {
        if let Some(d) = side.get(key).and_then(|m| m.get(&i)) {
            // u32 byte length + UTF-16LE "|KEY=VALUE|…"
            if d.len() >= 4 {
                let n = (u32::from_le_bytes([d[0], d[1], d[2], d[3]]) as usize).min(d.len() - 4);
                let u: Vec<u16> = d[4..4 + n].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
                let s = String::from_utf16_lossy(&u);
                for f in s.split('|') {
                    if let Some((k, v)) = f.split_once('=') {
                        let k = k.trim_end_matches('\0').to_ascii_uppercase();
                        let v = v.trim_end_matches('\0');
                        let target = match k.as_str() {
                            "DESC" => "Description".to_string(),
                            "NAME" => "Name".to_string(),
                            "DESIG" | "DESIGNATOR" => "Designator".to_string(),
                            other => other.to_string(),
                        };
                        p.set(&format!("%UTF8%{target}"), v);
                    }
                }
            }
        }
    }
}

struct Cur<'a> {
    d: &'a [u8],
    i: usize,
}

impl Cur<'_> {
    fn u8(&mut self) -> Option<u8> {
        let v = *self.d.get(self.i)?;
        self.i += 1;
        Some(v)
    }
    fn i16(&mut self) -> Option<i16> {
        let b = self.d.get(self.i..self.i + 2)?;
        self.i += 2;
        Some(i16::from_le_bytes([b[0], b[1]]))
    }
    fn i32(&mut self) -> Option<i32> {
        let b = self.d.get(self.i..self.i + 4)?;
        self.i += 4;
        Some(i32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }
    fn pstr(&mut self) -> Option<Vec<u8>> {
        let n = self.u8()? as usize;
        let b = self.d.get(self.i..self.i + n)?.to_vec();
        self.i += n;
        Some(b)
    }
}
