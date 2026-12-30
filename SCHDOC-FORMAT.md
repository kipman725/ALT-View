# Altium Designer `.SchDoc` File Format Specification (unofficial)

Version 2.6

**Origin of the information.** This specification is based on publicly available information and on analysis of
schematic files saved by Altium Designer. No Altium program code was decompiled or examined.

**Status.** Unofficial. Not produced, endorsed or reviewed by Altium. Altium, Altium Designer, CircuitMaker and Protel
are trademarks of Altium LLC and its affiliates, used here only to identify the file format. Provided as is, without warranty: it
may be incomplete or wrong, and later versions of Altium Designer may change the format.

**Licence.** MIT License, Copyright (c) 2026 the SCHDOC-FORMAT contributors; full text in the Licence section at the end.

## Contents

1. Introduction
2. Container
3. Record framing
4. Value encoding
5. Document model
6. Record reference (6.0 common fields; 6.1 … 6.226 by `RECORD` id)
7. Component placement
8. Connectivity semantics
9. Writer checklist
10. Reader checklist
11. Unresolved aspects

Appendix A. Enumerations · Appendix B. Glossary · Licence

---

## 1. Introduction

### 1.0 Scope

This document specifies the `.SchDoc` schematic sheet file format of Altium Designer: the container, the record
framing, the encoding of values, the document model, every record type and its fields, and the geometric and
connectivity semantics that Altium Designer applies to the stored data. Its purpose is interoperability: to allow
independently developed software to read schematic sheets saved by Altium Designer and to write sheets that Altium
Designer opens. It describes the data in the files only, not the Altium Designer program.

§2–§5 apply to every reader and writer; §6 is the per-record reference; §7 and §8 define geometry and net semantics;
§9 and §10 collect the requirements for writers and readers; §11 lists aspects of the format that are not yet
determined.

### 1.1 Overview

A `.SchDoc` file holds one schematic sheet of Altium Designer (including its earlier releases Altium Designer
6–10 and its predecessor Protel DXP). Two serialisations exist:

| Form | Container | Header string | Use |
|---|---|---|---|
| Binary (normal) | OLE2 / Compound File Binary, streams `FileHeader`, `Storage`, `Additional` | `Protel for Windows - Schematic Capture Binary File Version 5.0` | the form Altium Designer saves; the only form a writer is required to produce |
| ASCII | plain text, one record per line | `Protel for Windows - Schematic Capture Ascii File Version 5.0` | export format; support by readers is optional (§2.6) |

Both forms carry the same data model: a flat list of **records**, each a `|KEY=VALUE|…` property list whose
`RECORD=n` field selects the object type. Ownership (component → pins → parameters …) is expressed by index references
(`OwnerIndex`), not by nesting.

### 1.2 Conventions

**Requirement keywords.** The key words MUST, MUST NOT, REQUIRED, SHALL, SHALL NOT, SHOULD, SHOULD NOT,
RECOMMENDED, MAY and OPTIONAL are to be interpreted as described in RFC 2119.

**Informative notes.** Paragraphs and table cells beginning "NOTE:" are informative, as is any statement qualified by
"probably"; they describe a probable interpretation that is not part of the specification.

**Files written by other software.** "Altium-written" means saved by Altium Designer; it excludes files produced by
third-party tools. Such files can often be recognised by their header (a header `UniqueID` that is not 8 letters A–Z)
or, for ASCII files, by a missing `MINORVERSION`, doubled `%UTF8%%UTF8%` key prefixes, footprint names in
`DISPLAYMODE`, or keys such as `NOTUSEDDBTABLENAME`. GUID-shaped `UniqueID`s on graphics and parameters owned by a
component are **not** a tool fingerprint: they occur in Altium-written files and survive a save by Altium Designer
(NOTE: they probably come from library symbols that carry such ids, placed by other releases). Components without `AllPinCount` and pins without `SwapIDPart` also occur in Altium-written files.

**Numbers and units.** Coordinates are in DXP units (1 unit = 10 mil = 0.254 mm) unless stated otherwise (§4.2).
Byte values are hexadecimal with a `0x` prefix or in `XX XX` form. "cp1252" is the Windows ANSI code page 1252.

**Indices.** The **stream index** counts the records of a stream from its header record (index 0). The **object
index** counts the `FileHeader` records after the header, so the sheet record (`RECORD=31`) has object index 0
(§3.3).

**Normative references.** RFC 2119; the compound file format ([MS-CFB]); zlib (RFC 1950) and deflate (RFC 1951);
gzip (RFC 1952); base64 (RFC 4648); UTF-8 (Unicode); Windows ANSI code pages.

**Citations.** Other specifications of this set are cited by file name, e.g. `SCHLIB-FORMAT.md` §13.

### 1.3 Conformance

* A **conforming reader** MUST parse every binary file of every era in §1.4 without loss and MUST follow §10.
* A **conforming writer** MUST produce files that Altium Designer 26 opens without complaint and that look and connect
  as intended; the minimum is defined in §9.1. A writer SHOULD also reproduce Altium Designer's own byte layout (key
  spelling, key order, omission of defaults, §9.3) so that its files compare cleanly with files re-saved by Altium
  Designer. Altium Designer itself does not require this: it accepts other key orders and key spellings.
* Writers SHOULD target the **E3 / `MinorVersion` 13** dialect: mixed-case keys, `%UTF8%` twins, `UniqueID`s on all
  objects that carry one (§5.6), `PinUniqueId` parameters and `PinPropagationDelay` on pins.

### 1.4 Versions and eras

Two independent markers identify the writer generation: the header `MinorVersion` and the **key-case style**. Key
case does not mix inside one binary file, with one systematic exception: every `ExtraLocationCount` (written
when an object has more than 50 vertices) is written **upper-case `EXTRALOCATIONCOUNT`** in all eras, while its
`EX51…`/`EY51…` keys follow the era.

**Era detection (reader step, §10):** no `MinorVersion` in the header → E0; `MinorVersion=2` with header key `WEIGHT`
→ E1, with `Weight` → E2; `MinorVersion ≥ 3` → E3. Library files use the same era labels and boundaries
(`SCHLIB-FORMAT.md` §1.4); their headers can also carry `MinorVersion=1`, which belongs to E0.

| Era | Header keys | `MinorVersion` | Body key style | `FileVersionInfo` | Root CLSID | `Additional` stream | Altium Designer (approximate) |
|---|---|---|---|---|---|---|---|
| E0 | `HEADER`,`WEIGHT` | absent | UPPER (in some files the `Text` of records 28/209 is written mixed-case and without a leading `|`) | no | zero | often absent | DXP 2004 … Altium Designer 10/13 |
| E1 | `HEADER`,`WEIGHT`,`MINORVERSION`,`UNIQUEID` | 2 | UPPER | no | zero | present | Altium Designer 13 … 18 |
| E2 | `HEADER`,`Weight`,`MinorVersion`,`UniqueID` | 2 | Mixed (`Location.X`, `OwnerPartId`) | no | random GUID | present | Altium Designer 19 … 21 |
| E3 | same as E2 | 3, 4, 6, 7, 8, 9, 10, 12, 13 | Mixed | usually (1–3 entries) | random GUID | present | Altium Designer 21 … 26 |

* `MinorVersion ≥ 3` ⇒ written by Altium Designer 21 or later; `≥ 4` ⇒ Altium Designer 22 or later (consistent with
  `FileVersionInfo.ReleaseVersion`). Altium Designer 26 writes **13**. Known values: 3, 4, 6, 7, 8, 9, 10, 12 and 13
  (no 5, 11). The exact release ↔ `MinorVersion` mapping is unresolved (§11).
  * `FileVersionInfo` (§6.31.4) is absent in some E3 files (at every value, 13 included). Where present, its entries
    follow `MinorVersion`: 3 → entry 3 only; 4–9 → entry 3 alone, entries 3 and 4, or all three; 10, 12, 13 → all
    three.
  * Two details of `FileVersionInfo` mark three successive writer generations: gzip header bytes 8–9 `04 00` and
    no `DocumentType` (`MinorVersion` 3–9); `04 00` with `DocumentType` (only 9); `00 0A` with `DocumentType` (9, 10,
    12, 13). `MinorVersion` 9 therefore spans more than one release.
  * Keys that first appear at a given value: the pin-function keys (`PinDefinedFunction…`, `PinSelectedFunction…`,
    `HidePinNameAsFunction`) and rectangle `LineStyleExt` at 9.
* Era differences that matter to readers:

| Feature | E0 | E1 | E2 | E3 |
|---|---|---|---|---|
| `%UTF8%` twins for non-ASCII | no (bare ANSI; rare exceptions) | yes | yes | yes |
| Duplicate keys in a record (`ISHIDDEN`, `HOTSPOTGRIDON` written twice) | yes | yes | no | no |
| `UniqueID` alphabet | A–Y | A–Y (occasionally Z) | A–Z | A–Z |
| Duplicate `UniqueID`s within a file | most files (mainly parameters 41) | occasional | occasional | rare |
| `UniqueID` on component graphics, pins | no | no | per file, all or none | yes |
| `IndexInSheet` | often absent, or present on only some records | present | present | present |
| `PinUniqueId` parameter under pins | yes | yes | yes | yes |
| `PinPropagationDelay` on pins | no | no | some files | yes |
| `SheetNumberSpaceSize` | 4 | 4 (sometimes 12) | 12 | 12 |
| `ArrowKind`/`TextStyle` (16); `Symbol`/`IsActive`/`SuppressAll` (22) | usually absent | always | always | always |
| Payloads without leading `|` | some (records 28, 209) | — | — | — |

Writers SHOULD emit E3 only. Readers MUST accept all eras.

---

## 2. Container

### 2.1 Compound File (OLE2/CFB) header — all binary files

| Field | Value written by Altium Designer |
|---|---|
| Signature | `D0 CF 11 E0 A1 B1 1A E1` |
| Header CLSID (offset 8) | 16 zero bytes |
| Minor / major version | 0x003E / 3 |
| Byte order | 0xFFFE |
| Sector shift / mini sector shift | 9 (512 B) / 6 (64 B) |
| Mini-stream cutoff | 4096 |
| Directory sectors (v3) | 0 |
| DIFAT | the header's 109 DIFAT slots suffice up to about 6.8 MiB; larger files use DIFAT sectors (1 DIFAT sector up to about 14.7 MiB). Readers MUST follow the DIFAT chain; writers of larger files MUST write it |
| Transaction signature, timestamps, state bits | 0 |

### 2.2 Directory

* Exactly these entries, no sub-storages, no other streams: `Root Entry`, `FileHeader`, `Storage`, and
  `Additional` (absent in many E0 files). Altium Designer writes the names with exactly this spelling; as in every
  compound file, entry names are compared case-insensitively when a stream is looked up ([MS-CFB]).
* Altium Designer's directory order: `[0] Root Entry, [1] FileHeader, [2] Storage, [3] Additional`. Red-black tree:
  Root.child = `Additional` (black), left `Storage` (red), right `FileHeader` (red), i.e. standard CFB ordering
  (shorter name first, then case-insensitive compare: `Storage` (7) < `Additional` (10) < `FileHeader` (10, `A` <
  `F`)). Readers MUST accept any valid CFB tree; writers MUST produce a valid CFB tree. Altium Designer opens files
  with other valid layouts (alphabetical entry order, all-black tree, `FileHeader` in the mini stream) without a
  repair prompt.
* **Root CLSID**: E2/E3 files carry a random per-file GUID; E0/E1 files have zero. Altium Designer 26 writes a **new
  random CLSID on every save**. It carries no meaning for readers. Altium Designer opens files with a zero
  CLSID.
* Sector layout written by Altium Designer 26: `FileHeader` from sector 0 contiguously, then the **FAT**
  sectors, then `Storage` if ≥ 4096 B, the mini stream, the mini-FAT, `Additional` if ≥ 4096 B, and the **directory
  last**. A mini stream may be split around the mini-FAT (e.g. `FileHeader[0–140] FAT[141–142] mini[143–149]
  miniFAT[150] mini[151] dir[152]`). Streams < 4096 B live in the mini stream. The layout is irrelevant to readers;
  any valid layout loads. Only writers aiming at byte-identical output need Altium Designer's layout.

### 2.3 Streams

| Stream | Content | Present |
|---|---|---|
| `FileHeader` | header record (§3.3) + every object record of the sheet (sheet record first) | always |
| `Storage` | header `|HEADER=Icon storage` (+`|Weight=N` when N > 0) + N embedded-image records (§2.5) | always |
| `Additional` | header `|HEADER=Protel for Windows - Schematic Capture Binary File Version 5.0` (+`|Weight=N` when N > 0; never `MinorVersion`/`UniqueID`) + harness, blanket and code-symbol records (§2.4) | E1–E3 always; often absent in E0 |

* No stream written by Altium Designer is 0 bytes: an empty `Storage` is `|HEADER=Icon storage` + NUL (25 bytes
  including framing), an empty `Additional` is 75 bytes. Some third-party files contain a short
  `Additional` stream with a different header text (e.g. `|HEADER=xyz`); readers MUST NOT insist on the header text.
* `Weight` in all three headers = number of records after the header in *that* stream; omitted when 0 in
  `Storage`/`Additional` (`FileHeader` always has ≥ 1).
* A reader SHOULD treat a missing `Additional` or `Storage` stream, or a 0-byte stream, as "no records". Altium
  Designer loads a file without an `Additional` stream and re-creates the stream on save.

### 2.4 Additional stream records

Record ids that occur only in `Additional` (never in `FileHeader` of binary files; ASCII files put them after the
FileHeader section, §2.6): 215, 216, 217, 218, 220, 221, 222, 223, 225. Ownership inside the stream uses
`OwnerIndexAdditionalList=T` (§5.2). Field details: §6.

### 2.5 `Storage` stream: embedded images

```
record framing: [u24 LE length][u8 flags = 1]        ← the only binary (flags ≠ 0) records in a SchDoc
payload:        u8  0xD0                              (tag; the ASCII form calls it BINARY=208)
                u8  name_len
                name_len bytes   name (ANSI, no NUL)
                u32 LE zlen      (== remaining payload length)
                zlen bytes       zlib stream (RFC 1950; header 78 9C or 78 DA)
```

* **Name** = the `FileName` of the image record(s) that use it (`RECORD=30` with `EmbedImage=T`); several image
  records with the same `FileName` share one entry (an image embedded twice yields one entry). Linked (not
  embedded) images have no entry. Names are absolute paths (`<drive>:\<folder>\<name>.png`) or clipboard pseudo-names
  (`ClipboardPicture` followed by a date and time, e.g. `ClipboardPicture01/01/2000 00:00:00`). For a rotated image an additional entry named
  `FileName=<FileName>|Orientation=<90|180|270> Degrees` is stored alongside the plain entry (the rotation
  behaviour itself is unresolved, §11). Readers MUST treat names as opaque byte strings and MUST NOT split them on
  `|`. Matching image ↔ entry is case-insensitive.
* **Data** (after inflating): always starts with a Windows BMP (`BM…`). Either the BMP alone, or the BMP followed (at
  offset = the BMP's own file-size field) by `u8 class_len` + Delphi class name + the original file bytes. Class names:
  `TdxPNGImage`, `TJPEGImage`, `TMetafile` (EMF), `TSVGImage`; also `TBitmap`, `TdxPNGRotatableImage`,
  `TGifImage`. Readers wanting the original file take the trailer; renderers can use the BMP.
* The zlib level differs by version (`78 9C` default, `78 DA` best); both decode. Writers MAY use either.
* `Storage` `Weight` = number of entries.

### 2.6 ASCII serialisation (reader-optional)

* Plain text, CRLF or LF, one record per line, no length prefix, no NUL. The three streams are concatenated:
  FileHeader section (`|HEADER=…Ascii File Version 5.0|WEIGHT=n|MINORVERSION=…|UNIQUEID=…` + n lines), then
  `|HEADER=Icon storage|WEIGHT=k` + k image lines, then the Additional section (`|HEADER=…Ascii File Version 5.0` +
  its records).
* A line ending in `|>` continues on the next line (long values, image hex).
* Image line: `|BINARY=208|NAME=<name>|DATA_LEN=<compressed bytes>|DATA=<hex of the zlib stream>` (same zlib/BMP as
  §2.5).
* Keys are UPPER in every ASCII file (also `MinorVersion` 9/10). The ASCII writer writes many defaults explicitly
  (`ISMIRRORED=F`, `SHOWNAME=F`, `ALIGMENT=0` [sic, port], `PINCONGLOMERATE_FRAC=00000`), unlike the binary writer;
  booleans may therefore be `F` for many keys.
* Altium Designer exports ASCII but does not import it (Altium Designer 16); writers MUST produce binary. Saving to ASCII
  or older formats is unresolved (§11).

---

## 3. Record framing

### 3.1 Layout

```
record := [u24 little-endian payload_length][u8 flags][payload_length bytes payload]
stream := record*            (no padding, no trailer; stream length = Σ(4 + payload_length))
```

* **Text record**: flags = 0; payload = `|KEY=VALUE|KEY=VALUE…` followed by exactly **one NUL byte, counted in the
  length**. No other NUL inside. Every `FileHeader` and `Additional` record of a binary SchDoc is a text record.
* **Binary record**: flags = 1; only in `Storage` (§2.5). (SchLib files use flags = 1 for pins, `SCHLIB-FORMAT.md` §7; a SchDoc never does:
  pins on a sheet are text, `RECORD=2`.)
* The length is a genuine 24-bit value; payloads well above 64 KiB occur (several hundred kilobytes in long parameter
  `Text`). Readers MUST NOT read the prefix as a 16-bit length followed by a zero byte and a type byte: that
  interpretation misreads every payload of 64 KiB or more. Maximum payload 16,777,215 bytes.
* Readers: if bytes remain that do not form a complete record, stop and report.

### 3.2 Payload syntax

* Fields are separated by `|`. Each field is `KEY=VALUE`, split at the **first** `=` (values may contain `=`:
  `Text==Value`). Keys never contain `|` or `=`.
* The payload normally starts with `|`. E0 exception: some `RECORD=28` and `RECORD=209` payloads start with
  `RECORD=…` directly. Readers MUST accept both.
* **Empty fields occur** and MUST be skipped: (a) `|%UTF8%Key=…|||Key=…` (two empty fields before the ANSI twin,
  §4.6); (b) in E1–E3, after an ANSI value whose **last character is a pipe stand-in** (a single 0x8E, §4.7), one
  extra `|` is written (`SwapIDPart=Ž&Ž||Next=…`; as the last field the record ends in `|` + NUL). It is not written
  when the value ends in an escaped literal `Ž` (`0x8E 0x8E`, e.g. `SwapIDPart=ŽŽ&ŽŽ`), and never in E0.
* **There is no escape for `|` inside a value.** Byte **0x8E** (cp1252 `Ž`) stands for `|` in the ANSI value and
  **U+00A6 `¦`** in the `%UTF8%` value (§4.7).
* Duplicate keys: only E0/E1 (`ISHIDDEN=T` twice in sheet parameters, `HOTSPOTGRIDON=T` twice), always with the same
  value. Readers: last-wins (equivalently first-wins). E2/E3 files never repeat a key (a `%UTF8%K`/`K` pair is
  not a repeat).
* Fields without `=` do not occur in binary files; readers SHOULD ignore them.

### 3.3 Header record (record 0 of `FileHeader`)

The header has no `RECORD` key. Keys, in this order:

| Key | Type | Meaning |
|---|---|---|
| `HEADER` | string | `Protel for Windows - Schematic Capture Binary File Version 5.0` |
| `Weight` | int | number of records after the header in `FileHeader` (= object count including the sheet record). Not a sum over streams. **Required**: Altium Designer reads no more records than `Weight` states; without `Weight` it loads only the first 28 records (sheet + 27 parameters) and a subsequent save writes the truncated sheet (data loss), with new ids on every surviving record. A `Weight` that is one too large or one too small is tolerated (all records are read) and corrected on save; records appended to a stream without raising `Weight` are not loaded. Writers MUST NOT rely on this tolerance |
| `MinorVersion` | int | format minor version (§1.4); absent in E0 |
| `UniqueID` | 8 letters | document id (A–Z). Kept when the same document is saved again; **regenerated** when Altium Designer opens a file whose header id is already known in the session (e.g. a copy of an open sheet) and generally when a file is opened as a new document. Not unique per file (copies keep it) |

Additional, unknown header keys are ignored by Altium Designer.

Example: `|HEADER=Protel for Windows - Schematic Capture Binary File Version 5.0|Weight=242|MinorVersion=13|UniqueID=ABCDEFGH`.

Stream index and object index are defined in §1.2. `OwnerIndex` uses object indices (§5.2).

---

## 4. Value encoding

### 4.1 Types

| Type | Encoding | Absent means |
|---|---|---|
| Integer | decimal ASCII, optional `-` | 0 |
| Boolean | `T` for true. Binary files write `F` only for `PartIDLocked` (1), `ShowNetName` (17), `SuppressAll` (22) and `IsActive` (22); Altium Designer 26 writes `IsActive=F` for an inactive No-ERC. No other key is written `F` by Altium Designer in a binary file; `BorderOn=F` occurs in some older files and is equivalent to absent (§6.31) | false, except where a key's default is true (§4.4, §10 step 11) |
| Colour | COLORREF (`0x00BBGGRR`, low byte red; Delphi `TColor`), decimal, `R + 256·G + 65536·B`. Never negative. A non-zero high byte occurs (e.g. `Color=33554687` = 0x020000FF on power ports) and **Altium Designer keeps it on load/save**: writers MUST keep the raw value; readers mask with `0xFFFFFF` for the RGB | 0 (black) |
| Real | decimal point `.` always. Angles `%.3f` (`45.000`, `360.000`); `PinPropagationDelay` in .NET `E` format `0.000000E+000` | 0 |
| Coordinate | integer part in **DXP units (10 mil = 0.254 mm)** + optional `<Key>_Frac` in 1/100 000 unit (§4.2) | 0 |
| Point list | `LocationCount=n` + `X1 Y1 … Xn Yn` (+`_Frac`), long lists continue in `EX51…` (§4.3) | — |
| Enum | integer (names per field, §6, Appendix A); a few enums are stored as **text names**: `ArrowKind`, `TextStyle`, `SymbolType`, No-ERC `Symbol` | 0 / first name |
| String | bytes in the saving machine's ANSI code page + `%UTF8%` twin when non-ASCII (§4.5–4.6) | "" |
| Font reference | `FontID=n` → entry n of the sheet font table (1-based, §6.31.2) | see §6 |
| Unique id | 8 upper-case letters (§5.6) | none |

### 4.2 Coordinates and `_Frac`

* Value in DXP units = `K + K_Frac / 100000`. Internal resolution = 1e-5 DXP unit = 1e-4 mil (raw coordinate = DXP ×
  100 000). 1 mm = 3.937007874 DXP units; metric values are therefore stored rounded:
  `CustomX=1169|CustomX_Frac=29134` = 297.0 mm.
* `K` and `K_Frac` carry the **same sign** (truncation toward zero): −10.18912 → `K=-10|K_Frac=-18912`. Mixed signs
  do not occur.
* Each part is omitted when 0: `Location.X_Frac=50000` alone = 0.5. Altium Designer never writes `_Frac=0`; some
  third-party files write `_Frac=00000`, so readers MUST parse leading zeros. By the same-sign rule a value −0.5 is
  `K_Frac=-50000` alone.
* Writer algorithm: `raw = round(v·100000)`; `K = trunc(raw/100000)` (toward zero), `F = raw − K·100000`; write `K` if
  ≠ 0, `F` if ≠ 0.
* Keys that may carry `_Frac`: `Location.X/Y`, `Corner.X/Y`, `Xn/Yn`, `EXn/EYn`, `PinLength`, `PinPackageLength`,
  `Radius`, `SecondaryRadius`, `CornerXRadius`, `CornerYRadius`, `ScaleFactor`, `TextMargin`, `Width`, `Height`,
  `XSize`, `YSize`, `PrimaryConnectionPosition`, `CustomX/CustomY`, `CustomMarginWidth`, `SnapGridSize`,
  `VisibleGridSize`, `HotSpotGridSize`, `Name_CustomPosition_Margin`, `Designator_CustomPosition_Margin`.
* **Exception — `DistanceFromTop`** (16, 216, 221): integer part in **100-mil steps (10 DXP units)**, fraction in
  `DistanceFromTop_Frac1` in raw units (1e-5 DXP unit; 1 000 000 per step): distance (DXP) =
  `DistanceFromTop·10 + DistanceFromTop_Frac1/100000`. Examples: 105 mil = `DistanceFromTop=1|DistanceFromTop_Frac1=50000`;
  150 mil = `DistanceFromTop=1|DistanceFromTop_Frac1=500000`. A legacy key `DistanceFromTop_Frac`
  (×10 ⇒ `Frac1`) is described in other documentation but does not occur in Altium-written files; readers MAY accept it.
* Axes: x to the right, **y up**, origin at the sheet's bottom-left corner (`IsBOC=T`; NOTE: the name probably stands
  for "bottom origin of coordinates").

### 4.3 Point lists and long vertex lists

* `LocationCount=n`; vertices `X1,Y1 … Xn,Yn` 1-based, each part with optional `_Frac`; a 0 coordinate is omitted like
  any 0. Key order per vertex: `Xi, Xi_Frac, Yi, Yi_Frac`.
* At most **50** vertices go in `Xn/Yn`. Beyond that: `LocationCount=50`, `ExtraLocationCount=m`, and vertices 51…50+m
  as `EX51,EY51 … EX(50+m),EY(50+m)` (numbering **continues at 51**, not 1). This applies to polylines, polygons,
  wires and beziers (e.g. 60 vertices → `LocationCount=50|EXTRALOCATIONCOUNT=10|EX51…EX60`); the count key is
  written **upper-case `EXTRALOCATIONCOUNT`** even by Altium Designer 26.
* **Continuation records**: after such a main record Altium Designer writes one or more further records of the
  same type with the **same `UniqueID`**, `IgnoreOnLoad=T`, the same owner/style keys and up to 50 vertices each,
  covering vertices 50–99, 99–148, … (each chunk starts with the previous chunk's last vertex; 176 vertices → chunks
  of 50, 50, 29; 60 → one chunk of 11). Both main and continuation records carry `IndexInSheet=-1`; the **main record
  still takes an ordinal slot** in its owner's list, the continuation records take none (§5.3). They exist for
  old readers that ignore `EX` keys; Altium Designer ignores them on load and regenerates them on save. **Readers
  MUST skip records with `IgnoreOnLoad=T`**; writers of > 50-vertex objects SHOULD emit them for other readers, but
  Altium Designer does not need them (see the load rule below). In Altium-written files of every era each record with
  extra vertices is followed by its continuation records, chunked as above, and carries `IndexInSheet=-1`.
* **Load rule** (illustrated with a 60-vertex polyline): Altium Designer takes every vertex from the main record and
  none from the continuation records.
  * Continuation record removed (main record with `EXTRALOCATIONCOUNT=10`, `EX51…EX60`): all 60 vertices load; the
    save writes the continuation record again.
  * `EXTRALOCATIONCOUNT` and `EX`/`EY` keys removed, continuation record kept: only the 50 vertices of the main record
    load; the continuation record is dropped on save (vertices 51–60 are lost).
  * One record with `LocationCount=60` and plain `X51…X60`/`Y51…Y60` keys, no continuation: all 60 vertices load, and
    the save writes the usual form (`LocationCount=50`, `EXTRALOCATIONCOUNT=10`, `EX51…`, plus a continuation record).
  So a reader MUST take vertices from `EX`/`EY` keys and SHOULD also accept `Xn`/`Yn` keys beyond 50 up to
  `LocationCount`; a writer MAY omit continuation records when only Altium Designer reads the file.
* Key order: `IgnoreOnLoad=T` comes directly after `IndexInSheet`, before `OwnerPartId`
  (`RECORD, [OwnerIndex], [IsNotAccesible], IndexInSheet, IgnoreOnLoad, OwnerPartId, …`); the extra vertices are
  written per vertex `EX51, EX51_Frac, EY51, EY51_Frac, …`, like `Xi`.
* A component polygon with **exactly 50** vertices and no extra ones keeps the `IndexInSheet` it was read with (−1 in
  some E0 files, otherwise an ordinal). In Altium-written files the marker follows the stored vertex count: records
  with `LocationCount=50` (exactly 50 vertices, or main records and chunks of longer objects) carry −1; no record with
  fewer vertices carries it except continuation chunks. Altium Designer 26 marks an object −1 once its vertex count
  reaches 50: an object of 49 vertices is saved with an ordinal, objects of 50 and 51 vertices with −1 (top-level
  polylines, wires and polygons; polygons and polylines inside a component); a 51-vertex object gets
  `EXTRALOCATIONCOUNT=1`, `EX51` and one continuation record of 2 vertices (50 and 51), also −1. Re-writers MUST keep
  the value as read.

### 4.4 Omission of defaults

Altium Designer writes a key only when its value differs from the type default: integers ≠ 0, booleans true, strings
non-empty, `_Frac` ≠ 0. Readers MUST default every missing key to 0 / false / "". On save Altium Designer removes
default-valued keys it finds (e.g. `LineWidth=0` on a rectangle, an empty `Description=`, a port's arrow `Style`
(§6.18)).

The table below also states which keys Altium Designer 26 adds to objects it *loads* and which it keeps exactly as
read. A writer that re-writes an existing file MUST NOT add keys that Altium Designer itself would leave absent
(`FormalType`, `SourceLibraryName`, `OwnerPartId`), or the file no longer loads into the same document (§9.0).

Exceptions — keys written even at their default value. Readers MUST still default each of them (§10 step 11):

| Key (record) | Written | Note |
|---|---|---|
| `RECORD`, `OwnerIndex` (unless 0) | always | |
| `OwnerPartId` | written when ≠ 0, i.e. `-1` for sheet-level objects; **omitted when 0** (pins/graphics shared by all parts; 31, 44–48 never have it) | top-level objects without it occur occasionally (components, wires, net labels, ports, power ports). Reader default for a top-level object: −1 |
| `PartIDLocked` (1) | `T` or `F` | always; absent is read as `F` and written `F` |
| `ShowNetName` (17) | `T` or `F` | always; a power port without the key is read as `T` (shown) and written `T` |
| `IsActive`, `SuppressAll`, `Symbol` (22) | `T`/`F`, `T`/`F`, name | always in E1–E3 and by Altium Designer 26; E0 No-ERCs usually have none of the three; Altium Designer 26 adds `Symbol=Thin Cross|IsActive=T|SuppressAll=T` when upgrading them |
| `PinPropagationDelay` (2) | `0.000000E+000` | E3 always, E2 sometimes, E0/E1 never; Altium Designer 26 adds it to every pin on save (a removed key is re-created; upgraded files get it) |
| `SwapIDPart` (2) | `Ž&Ž` when empty | Altium Designer 26 writes it on a pin it places from a library when the library pin stores a swap value, even the empty one `|&|` (`%UTF8%SwapIDPart=¦&¦|||SwapIDPart=Ž&Ž||`); a library pin whose swap field is empty (no `|&|`) is placed without the key (§6.2). Kept as read; older files often lack it. Upgrading may add the twin to pins lacking it |
| `FormalType` (2) | `1` | written by Altium Designer 26 on every pin it **places** whose library pin stores `FormalType` 1; a library pin storing 0 is placed without the key (§6.2); nearly always present in E1–E3 files. **Absent means 0**, the default of the general rule (§6.2): Altium Designer never adds the key on load, so pins without it stay without, and adding `FormalType=1` changes the loaded document. Re-writers MUST keep it as read |
| `PartCount`, `DisplayModeCount`, `CurrentPartId` (1) | even 1 | |
| `TargetFileName` (1) | `*` | nearly always |
| `LibraryPath` (1) | `*` or the library file's full path | Altium Designer 26 writes the full path when a part is placed from a library file, `*` otherwise; common but not universal in E3. A part placed from the library editor's own panel takes the key as the library's component record has it: `LibraryPath=*` from `*`, and no key from a record without one |
| `SheetPartFileName` (1) | `*` | not written for parts placed by Altium Designer 26, but **kept as read** on every part that has it; rare in E3. New parts: omit; re-writers: keep |
| `SourceLibraryName`, `LibraryPath` (1); top-level `OwnerPartId` | as read | Altium Designer 26 **never adds** them to objects it loads. Re-writers MUST keep presence as read |
| `FontID` (text records) | even 1 | net label without `FontID`: read as font 1 and written `FontID=1`; power port without `FontID`: kept absent; **E0 ports without `FontID`/`Height` get the `SystemFont` entry and `Height=10`** |
| `TextFontID` (16) | even 1 | always in E1–E3; Altium Designer 26 adds `TextFontID=1` to E0 sheet entries lacking it |
| `Display_Unit` (31) | 0 or 1 | always; Altium Designer 26 writes only **0 (imperial) or 1 (metric)** (§6.31) |
| `FontIdCount`, `Size1`, `FontName1`, `UseMBCS`, `IsBOC`, `SystemFont`, `SheetNumberSpaceSize`, `AreaColor`, `SnapGridSize`, `CustomX`, `CustomY` (31) | always | |
| `ArrowKind`, `TextStyle` (16, 216) | names | E1–E3 always; usually absent in E0 — defaults `Block & Triangle`, `Full` |
| `SymbolType` (15) | always (`Normal`) | |
| `IsSolid`, `ShowBorder` (209) | `T` always | |
| `TextMargin_Frac=5` (28) | default margin | the default text-frame margin **is** 5 raw units; Altium Designer 26 writes `TextMargin_Frac=5` for new frames and adds it when upgrading old ones (§6.28). **Absent = the default (5 raw units), not 0**: a frame whose margin was set to 0 is written without the key and reloads with `TextMargin_Frac=5`; a zero margin cannot be stored |
| `TextMargin=5` (209) | always | notes store their margin in whole units, `TextMargin=5` (50 mil); Altium Designer 26 adds it to E0 notes lacking it |
| `IndexInSheet=-1` | always where it applies (§5.3) | |

### 4.5 Text bytes and code page

* Records are byte strings in the **ANSI code page of the machine that saved them**, not fixed cp1252. Most ANSI
  values decode as cp1252; files saved on Chinese Windows use GBK/cp936; values not representable in the code page
  are lossy (`?`). E0 files contain bare locale bytes (`FONTNAME3=\xCB\xCE\xCC\xE5` = 宋体).
* Keys, numbers and ASCII text are pure ASCII. Reader procedure: split the payload as **latin-1** (byte = char,
  lossless), then decode each value: prefer the `%UTF8%` twin; otherwise cp1252 (or a user-selected code page for E0
  files). Strict cp1252 decoders fail on 0x81/0x8D/0x8F/0x90/0x9D; readers SHOULD use a lenient decoder.
* `UseMBCS=T` (always in 31): the meaning of this key is not specified (NOTE: it probably selects multi-byte ANSI
  conversion). A file without it loads unchanged, and Altium Designer 26 writes it as `T` on save. No known file holds
  another value. On a cp1252 machine the key has no effect on reading: with `UseMBCS=T`, `=F` or the key absent,
  untwinned labels holding the bytes `E9`, `C4 E3`, `81 40` and `8E 8E` load identically, each byte as one cp1252
  character (`é`; `Ä`,`ã`; U+0081,`@`), `8E 8E` as one `Ž` (§4.7); the file is saved with `UseMBCS=T`. Whether it
  changes the reading of double-byte code pages (e.g. cp936) is undetermined (§11).
* An untwinned non-ASCII value (as in E0 files) gets its `%UTF8%` twin on save, built from the decoded text; the ANSI
  value is written back byte for byte as read (U+0081 is twinned as `C2 81`).

### 4.6 `%UTF8%` twins

* Any string value containing a character beyond `~` (U+007E) is written twice, UTF-8 first:
  ```
  |%UTF8%Key=<UTF-8 bytes>|||Key=<ANSI bytes, best-fit or '?'>
  ```
  i.e. `%UTF8%` + key, two empty fields, then the plain key. Even cp1252-representable characters (`°`, `±`, `µ`,
  `€`) trigger it. The rule is: a value is twinned when its text contains any character above `~`, including
  U+007F and the 0x8E stand-in for `|` (Altium Designer 26 twins `Ž`, `€`, `é`, `Ω`, U+007F and a lone stand-in,
  and does not twin `~` or plain ASCII; Altium-written files that twin at all hold no untwinned value with a byte
  above 0x7E). So a writer SHOULD twin a value that contained `|`.
* The ANSI half is Windows' `WideCharToMultiByte` conversion **with best fit** (not a strict encoder). Pairs on cp1252
  machines: `Ω`→`O` (`10 kΩ` → `10 kO`), `μ` (U+03BC)→`µ` 0xB5, fullwidth `，`→`,` and `：`→`:`, `€`→0x80,
  `™`→0x99, CJK and `℃`→`?`. Byte-faithful writers need Microsoft's best-fit table for the target code page
  (`bestfit1252.txt`); otherwise write `?`. Readers never need the ANSI half when a twin exists. How Altium Designer
  stores characters outside the machine's code page typed interactively is unresolved (§11).
* **Surrounding white space**: Altium Designer 26 writes the `%UTF8%` form **trimmed** of leading and trailing white
  space while the ANSI form keeps it (e.g. twin `…required.`, ANSI `…required.\r`). `MinorVersion`-2 files
  contain untrimmed twins (both halves equal). Altium Designer 26 *reads* an untrimmed twin faithfully. Readers
  MUST use the twin as it is, and **writers MUST NOT trim**: trimming loses data such as CR, CRLF, trailing blanks of
  `ComponentDescription`, SPICE `Netlist` templates and note text. Only a writer imitating Altium Designer byte for
  byte would trim, and it would lose the same data on the next read.
* The `%UTF8%` key takes the plain key's slot in the key order and is immediately followed by the plain key. Key case
  follows the era (`%UTF8%TEXT` in E1).
* In E1–E3 files every non-ASCII value has its twin. E0 files normally have no twins (rare exceptions).
* Twins occur on any string key: `Text`, `Name`, `Description`, `LibReference`, `DesignItemId`, `ComponentDescription`,
  `SourceLibraryName`, `ModelName`, `ModelDatafile*`, `FontName*n*`, `TemplateFileName`, `TemplateVaultHRID`,
  `PinDefinedFunction*n*`, `SwapIDPart`, `DisplayMode` (third-party files only). Readers SHOULD accept it on any key.
* Reader: if both are present, use the `%UTF8%` value (the ANSI copy is lossy). Some third-party ASCII files contain a
  doubled prefix `%UTF8%%UTF8%TEXT`; readers SHOULD strip repeated prefixes.

### 4.7 Pipe stand-ins

| In | `|` is stored as |
|---|---|
| ANSI value | byte `0x8E` (cp1252 `Ž`); a literal `Ž` is escaped as **`0x8E 0x8E`** |
| `%UTF8%` value | `¦` U+00A6 (UTF-8 `C2 A6`) |
| text frame / note text (28, 209) | `~2` (§4.8); these texts never contain 0x8E |

`|` in a label, net label, port name, power-port text, parameter value, pin description and hyperlink URL is written
`0x8E` (ANSI) / `¦` (twin), always with the twin pair; `~` in those strings is literal and not doubled
(`a|b~1c` → `Text=a\x8Eb~1c`). A literal `Ž` is escaped as `0x8E 0x8E`: an untwinned label `L4` + `8E 8E` loads as
`L4Ž` (one character) and gets the twin `%UTF8%Text=L4Ž` on save (§4.5). Values with stand-ins occur in
pin `SwapIDPart` (`|&|` → `Ž&Ž`), SPICE `Netlist` templates of implementation parameters, PCB-rule parameter text
(`Rule`), labels and parameter values.

0x8E is an escape byte in the ANSI value: a single 0x8E = `|`, `0x8E 0x8E` = literal `Ž` (U+017D). In a value whose twin
contains `Ž`, the ANSI value holds 2 × (#`Ž`) + (#`¦`) bytes 0x8E when saved on a cp1252 machine; on other code pages
`Ž` becomes `?`. Every single 0x8E corresponds to `¦` in the twin.

**Reader rule:** if a `%UTF8%` twin exists (always in E1–E3 for such values), use it and map `¦` U+00A6 → `|` (the
format cannot distinguish a user-typed `¦`, which is read as `|` too). Without a twin (E0): scan the ANSI bytes left to
right, `8E 8E` → `Ž`, single `8E` → `|`. NOTE: the reading of a single `8E` without a twin follows from the escape
rule; no E0 value that needs it is known.
**Writer rule:** in the ANSI value write `|` as 0x8E and `Ž` as 0x8E 0x8E; in the twin write `|` as `¦`; always emit
the twin pair for such values; add one empty field after a value whose last character is a pipe (§3.2).

### 4.8 `~` escapes (multi-line text only)

Only text frames (28) and notes (209) interpret `~` in `Text`/`%UTF8%Text`:

| Sequence | Meaning |
|---|---|
| `~1` | line break |
| `~2` | literal `|` |
| `~~` | literal `~` |

Altium Designer 26 encodes newline → `~1`, `~` → `~~`, `|` → `~2`, and stores TAB characters raw. Example: the
text `a~b⏎line2⇥tab⏎~1 literal⏎… a|b~1c⏎~~ and ~2` is stored as
`a~~b~1line2⇥tab~1~~1 literal~1… a~2b~~1c~1~~~~ and ~~2`. No other `~` sequences are defined.
In every other string (labels, net labels, parameters, descriptions) `~` is literal and is not doubled
(`-55°C ~ 125°C`, `/~user/`).

### 4.9 Other text conventions

* **Overbar**: a backslash after each overbarred character (`R\E\S\E\T\`) in pin names, net labels, ports, power
  ports. Not a record escape.
* Parameter `Text` starting with `=`: indirection to another parameter / special string (§6.41). `*` = "not set"
  (sheet parameters).
* **Raw CR/LF occur** in values in all eras: `ComponentDescription`, parameter `Text`, label `Text`, note `Text`, model
  `Description` (e.g. `…first line\r\n, second line…`). The binary framing is length-based, so readers MUST keep them
  (never split a payload on line ends). **Altium Designer keeps them on load/save** (except where a `%UTF8%` twin is
  trimmed, §4.6): re-writers MUST keep them as read; new text SHOULD NOT contain raw CR/LF (use `~1` in
  28/209), which would break the ASCII form.

### 4.10 Key case and key order

* **Keys are case-insensitive** for reading: E0/E1 write UPPER (`LOCATION.X`), E2/E3 Mixed (`Location.X`). Within a
  binary file one style only. Readers MUST compare keys case-insensitively (old sheet entries even mix UPPER
  geometry with `TextFontID`). **Altium Designer reads keys case-insensitively and in any order** (all keys
  upper-cased, or each record's keys reversed with `RECORD` last, load identically). On save Altium Designer
  26 converts UPPER files to the Mixed spellings of this specification (every key; `EXTRALOCATIONCOUNT` stays
  upper-case).
* Mixed spellings to copy exactly (they are not regular): `IsNotAccesible` (sic), `OverideColors` (sic),
  `Display_Unit`, `SymBol_InnerEdge`/`SymBol_OuterEdge`/`SymBol_Inner`/`SymBol_Outer`/`SymBol_LineWidth` (capital B),
  `SwapIdPin`, `SwapIDPart`, `SwapIdPair`, `UniqueID`, `FontID`, `TextFontID`, `FontIdCount`, `PartIDLocked`,
  `OwnerPartId`, `PinUniqueId` (parameter name), `IsBOC`, `UseMBCS`, `DistanceFromTop_Frac1`, `NotUseDBTableName`,
  `OwnerIndexAdditionalList`, `PinName_PositionConglomerate`. Writers targeting Altium Designer 26 SHOULD use the
  Mixed spellings of §6 exactly.
* **Order**: Altium Designer writes a fixed key order per record type and re-orders keys on save (e.g.
  `Location.Y` directly after `Location.X`). It reads any order. §6 gives each record's order; the
  common prefix is `RECORD, OwnerIndex, IsNotAccesible, OwnerIndexAdditionalList, IndexInSheet, IgnoreOnLoad,
  OwnerPartId, OwnerPartDisplayMode, UnionIndex | SelectionMemory, GraphicallyLocked` (each only when present;
  `UnionIndex` and `SelectionMemory` never occur together, so their relative order is undetermined;
  `GraphicallyLocked` is written by Altium Designer 26 only for an object locked since the document was loaded, §9.4).
* **Brackets** in the §6 key-order lists mean "optional" only. Whether a key is written follows §4.4: the default is
  omitted unless the key is in the always-written table.

---

## 5. Document model

### 5.1 Record order in `FileHeader`

```
[header]                               §3.3
object 0   RECORD=31 sheet             always first
object 1…  top-level objects and their subtrees, depth-first pre-order
```

* The stream is a **depth-first pre-order of the ownership tree**: every record's owner precedes it and lies
  on the current ancestor chain, so each subtree is contiguous and directly follows its owner. A component's subtree
  directly follows the component.
* Top-level objects appear in z-order (`IndexInSheet` ascending), except that **automatic junctions
  (`IndexInSheet=-1`) are written last**, after every other object. The 27 default sheet parameters come
  first in a new sheet but may be anywhere in edited sheets.
* A sheet template (`RECORD=39`) is normally object 1, followed by its graphics; Altium Designer 26 always writes it
  directly after the sheet record (§5.3).
* Typical new-sheet layout: sheet; 27 sheet parameters; components each with subtree; wires; net labels;
  power ports; ports; No-ERCs; text …; automatic junctions. Any z-order is legal.

### 5.2 `OwnerIndex` and `OwnerIndexAdditionalList`

| Case | Meaning |
|---|---|
| `OwnerIndex` absent (`FileHeader` record) | owned by the sheet (object 0) = top-level object. Altium Designer never writes `OwnerIndex=0` |
| `OwnerIndex=k` (`FileHeader`) | owned by `FileHeader` object k (sheet = 0). Always k < own index |
| `OwnerIndexAdditionalList=T` + `OwnerIndex=k` | owner is record **k of the `Additional` stream**, counting the first record after the `Additional` header as 0; `OwnerIndex` absent ⇒ 0. Resolves to a harness connector 215, or for code-symbol children 221–223 to a code symbol 220 |
| `Additional` record without `OwnerIndexAdditionalList` | top-level object of the sheet (owner = `FileHeader` object 0) |
| `OwnerIndex` < 0 | only in some third-party ASCII files (e.g. `RECORD=15|OWNERINDEX=-1|OWNERPARTID=-1`); never in binary files. Its meaning is not specified; readers SHOULD treat it as absent (top-level) |

`FileHeader` records never point into `Additional`; `Additional` records never point into `FileHeader` objects other
than the sheet. Some E0/E1 files contain wires with `OWNERINDEX` (wires inside components); readers MUST keep them as
owned objects.

Owner → child types. The table is descriptive: readers MUST accept any owner/child pair (e.g. top-level pins
owned by the sheet) and keep unknown children with their owner.

| Owner (RECORD) | Children |
|---|---|
| 31 sheet | every top-level object: 1, 4–14, 15, 17, 18, 22, 23, 25, 26, 27, 28, 29, 30, 37, 39, 41 (sheet parameters), 43, 209, 210, 211, 226; `Additional` 215, 218, 220, 225 |
| 1 component | 2 pins, graphics 3–14, 28, 30, 41 parameters, 34 designator, 41 comment, 44 implementation list |
| 2 pin | 41: `PinUniqueId` (always), `HiddenNetName`, `PinNumberDisplay`, `Bank` (E3), `Value`, `Pin Visibility`, `SI_INPUT_MODEL`, `PINTYPE`, `PIN_ID_$$`, `Pin Number`, … (any name) |
| 15 sheet symbol | 16 sheet entries, 32 sheet name, 33 file name, 41 parameters (`VHDLENTITY`, `CmpIndex`, `SymIndex`, `Name`, `ADDRESS`, …) |
| 16 sheet entry | 41 (`PINTYPE`, `Pin Type`) |
| 17 power port | 41 (mostly from imported designs: `$$Internal_Resolution`, `CmpIndex`, `SymIndex`, `Global Signal Name`, `$$Internal_LastIdUsed`, `CrossRef`, `Name`, …) |
| 18 port | 41 (`CrossRef`, `$$Internal_*`, `CmpIndex`, `Name`, …) |
| 22 No-ERC | 41 (`$$Internal_*`, `CmpIndex`, `SymIndex`) |
| 39 template | 4, 6, 10, 13, 14, 27, 28, 30, 45 graphics of the template |
| 43 parameter set, 210 probe | 41 |
| 44 implementation list | 45 |
| 45 implementation | 46, 48 |
| 46 map-definer list | 47 |
| 48 implementation parameters | 41 |
| 215 harness connector (`Additional`) | 216 entries, 217 type label |
| 220 code symbol (`Additional`) | 221 entries, 222 name, 223 file name |

### 5.3 `IndexInSheet`

| Object | Value |
|---|---|
| **Slot model** (every owner, the sheet included) | An owner numbers its direct children in record order 0, 1, 2 …, and **every loaded child takes one slot**: pins, 44, 46, 48 and the template 39 (which never write the key), children written as `-1`, and the main record of a > 50-vertex object. Only `IgnoreOnLoad` continuation records take none. The value written is the slot number (0 omitted), except for −1-marked children and the never-written types. Consequently a −1 child that precedes other children shifts their numbers (six −1 polygons followed by polylines: the polylines are numbered from 13, not 7) |
| Top-level objects | the sheet's children of **both streams** form one sequence. Altium Designer 26 orders them by stored `IndexInSheet` (both streams interleaved; relative order preserved) and writes them back numbered 0…N−1 without gaps. The template 39 is written directly after the sheet record and holds slot 0 without a key; a template stored later is moved there on save. Writers MUST number `Additional` objects where they belong in the z-order; appending them after all `FileHeader` objects changes their z-order |
| First object of a list | value 0 ⇒ key omitted |
| `-1` (marker) | written for: designator 34 and component comment 41, implementation 45, sheet name/file name 32/33, every parameter of a 48, automatic junctions 29, the main record and the chunks of a > 50-vertex object, the connector's own harness-type object 217, code labels 222/223; in old files also top-level sheet parameters (E1/E2) and component polygons (E0). **For 217 the marker matters on load**: a connector has one −1 harness-type object, and a second 217 written as −1 replaces the first (its text is lost). For 34, the comment 41, 32 and 33 the marker does **not** matter on load: written with their slot number instead of −1, each still loads as the component's designator or comment or the sheet symbol's name or file name, and is written back as −1. But only one of each kind per owner survives: a second 34, `Name=Comment` 41, 32 or 33 under the same owner replaces the first (the second's text is kept, the first's is lost), whether the second carries −1 or an ordinal; the record count drops by one. Altium Designer 26 **replaces** −1 of top-level sheet parameters by their ordinal and keeps it on component polygons as read. Writers MUST keep −1 and ordinals as read; readers MUST accept −1 on any record type |
| Never written | pins (2), 31, 39, 44, 46, 48 — they still take a slot |
| Children of a pin | numbered like any owner's children: `PinUniqueId` is usually the only child (no key); after a `HiddenNetName` it is the second child and carries `IndexInSheet=1` |
| 47 map definers | numbered under their 46 (first omitted, then 1, 2 …) |
| E0 files | often absent or partly present; Altium Designer 26 adds them on save |
| **Altium Designer 26 on load** | uses stored values only to order top-level objects (z-order across both streams) and to keep the −1 marker; every ordinal is rebuilt by the slot model on save. A file with all `IndexInSheet` keys removed is written back with the same values as the original |

Children are numbered from 0 with pins counted (the first graphic of a component often has 1 or 2 only because pins
precede it).

### 5.4 `OwnerPartId` and `OwnerPartDisplayMode`

| Value | Meaning |
|---|---|
| `OwnerPartId=-1` | belongs to no specific part: all sheet-level objects (`Additional` too), component-level designator, parameters added on the sheet, `PinUniqueId` parameters, template graphics. Always written |
| `OwnerPartId=n` (n ≥ 1) | component child belonging to part (unit) n; drawn/connected only when the component's `CurrentPartId = n` |
| absent (= 0) | component child shared by **all** parts (pins/graphics on part 0); also 31, 44–48, which never carry it |
| `OwnerPartDisplayMode=m` | component child belongs to display mode m (0 = normal ⇒ omitted); drawn when the component's `DisplayMode = m` |

Library-derived component parameters (including `Comment`) keep the library's part id: normally `-1`, in some
components `1` or another part id (`SCHLIB-FORMAT.md` §10). NOTE: they are probably shown for every part (§5.5). Designators are nearly always `-1`.

### 5.5 Visibility rule for component children

A primitive child of component c is *active* (drawn, and for pins: connected) iff
`(OwnerPartId ≤ 0 or OwnerPartId == c.CurrentPartId) and (OwnerPartDisplayMode == c.DisplayMode)`.
Parameters, designator and comment are shown regardless of part (subject to `IsHidden`).

### 5.6 `UniqueID`

* **A `UniqueID` is not an identity key. The identity of a record is its position (stream + object index).** Readers
  MUST NOT index records by `UniqueID` (they would silently lose objects); writers re-pointing owners MUST use indices.
* Form: normally 8 upper-case letters (E2/E3 A–Z; E0/E1 A–Y, occasionally Z in E1). Other forms occur in Altium-written
  files: `1\ABCDEFGH` (digit + backslash prefix, E1–E3), GUIDs on component children
  (E2/E3; NOTE: probably from library symbols, §1.2), other strings (all eras). Readers MUST accept any string.
* **Not unique within a file**: duplicates occur in most E0 files (mainly parameter records 41, 2–20 records per id;
  also 18, 1, 15), occasionally in E1 (41, 45, 27) and E2 (45, 27, 6, 8, 12, 14, 41), rarely in E3. Not
  globally unique either (copied sheets keep them). Writers SHOULD still generate unique ids.
* **`UniqueID` behaviour of Altium Designer 26 on open/save**:
  * Object `UniqueID`s are **kept**, **except** the ids of parameters owned by pins (`PinUniqueId`, `HiddenNetName`),
    which get **new ids on every save**; their `Text` (the pin's id) is unchanged.
  * Objects without an id (E0/E1 graphics, pins, labels …) **get one** when the file is saved.
  * The header `UniqueID` is kept for repeated saves of one document and regenerated when a file is opened as a new
    document in the session (§3.3).
  * **Duplicates are renewed on load**: when objects share an id, Altium Designer 26 gives the duplicates new random
    ids at every load, so such ids are never stable. Its saves contain no duplicates.
  * NOTE: interactive editing operations can probably regenerate all object ids of a sheet.
  * When the header lacks `Weight` (§3.3), every id of the surviving records is new.
  Consequence: ids of pin parameters MUST NOT be relied upon to survive a save; other ids are stable.
* Records **without** `UniqueID` in Altium Designer 26 saves: 3 IEEE symbol, 9 pie, 23 error marker, 31, 39
  template, 44, 46, 47, 48 and **automatic** junctions. **Every other record carries one**, including locked
  (manual) junctions 29, probes 210, compile masks 211, 215–218, 225. Altium Designer 26 removes the id from 46
  records that have one (as in some E0/E1 files) and does not add ids to the types above; writers SHOULD NOT write ids
  on 46, 23 or automatic junctions (doing so changes the file on save). In E2 graphics/pins carry it per file (all or none), in
  E0/E1 not at all.
* `PinUniqueId` parameter text = the pin's `UniqueID` (Altium Designer regenerates both consistently).
* Writers SHOULD generate fresh random A–Z ids, unique in the file.

### 5.7 The parameter/attribute objects that are *records*, not keys

* A component's **designator** is a `RECORD=34`; its **comment** is a `RECORD=41 Name=Comment`; footprint and other
  model links are `RECORD=44 → 45 → 46/48` subtrees; per-pin ids are `RECORD=41 Name=PinUniqueId` under each pin.
* A sheet's **document parameters** (Title, Revision …) are top-level `RECORD=41` records (§6.41.3).
* A sheet symbol's **name** and **file name** are `RECORD=32`/`33` children.

---

## 6. Record reference

### 6.0 Conventions and fields common to many records

Each subsection gives: purpose · stream · owner → children · key order as written by Altium Designer (E3) · field
table · enumerations. "Default" is the value a reader MUST assume when the key is absent. Types: `int`, `bool` (T),
`coord` (+`_Frac`, §4.2), `colour` (§4.1), `str` (+`%UTF8%` twin, §4.6), `enum` (Appendix A). Keys are listed in
Mixed spelling; E0/E1 use the same names in UPPER case.

**Placement fields** (prefix of nearly every record, in this order; `UnionIndex` and `SelectionMemory`, when present,
follow directly after `OwnerPartId`/`OwnerPartDisplayMode` in every record type):

| Key | Type | Default | Meaning |
|---|---|---|---|
| `RECORD` | int | — | record type id |
| `OwnerIndex` | int | 0 (sheet) | owner object index (§5.2) |
| `IsNotAccesible` | bool | F | object is part of its owner and not selectable alone: **T on every graphic child of a component**, on the template record 39, and on pins in ASCII files; never on free objects; on template-owned graphics only exceptionally |
| `OwnerIndexAdditionalList` | bool | F | `OwnerIndex` refers to the Additional stream (§5.2) |
| `IndexInSheet` | int | 0 | §5.3 |
| `OwnerPartId` | int | 0 | §5.4 |
| `OwnerPartDisplayMode` | int | 0 | §5.4 |
| `GraphicallyLocked` | bool | F | locked against moving (rare); **dropped by Altium Designer 26 on load**, for top-level objects and children of every record type. Altium Designer 26 writes it only for an object locked since the document was loaded, so a lock does not survive a load and a second save. A pin stores its lock as bit 0x40 of `PinConglomerate` instead (§6.2) |

**Other shared fields**

| Key | Type | Default | Meaning |
|---|---|---|---|
| `UniqueID` | str(8) | none | §5.6; normally the last key |
| `Color` | colour | 0 | line / text / border colour |
| `AreaColor` | colour | 0 | fill colour |
| `LineWidth` | enum TSize | 0 | 0 Smallest (`eZeroSize`, omitted), 1 Small, 2 Medium, 3 Large — written 1/2/3 as set for line, rectangle, polyline, arc, wire. The drawn widths of the four sizes are undetermined (unresolved, §11) |
| `UnionIndex` | int | 0 | union (group) number; objects with equal value form one union (records 1, 4, 6, 10, 12, 14, 17, 25, 27, 28). 0 = no union. Values are small positive integers counted per file from 1, on top-level objects only; value sets need not be contiguous (e.g. {2, 3, 4, 7, 8, 10}). A new union created in the user interface gets the highest number in use on the sheet plus 1: a number freed by breaking a union is not reused unless it was the highest (unions 1 and 2 created; 1 broken, next new union 3; 3 broken, next new union 3 again) |
| `SelectionMemory` | int | 0 | meaning not specified (NOTE: probably a selection-memory slot bitmask). Values: 1, 2, 32, 128 |
| `Disabled`, `Dimmed`, `WiringDiagramOriginUniqueId` | bool/str | — | never present in Altium-written files and not written by Altium Designer 26: writers SHOULD NOT write them |

**Coordinate keys** `Location.X/Y` (anchor), `Corner.X/Y` (second corner) follow §4.2. Every box-like record (10, 14,
28, 30, 209, 211, 225, and transformed component rectangles) stores **`Location` = lower-left, `Corner` =
upper-right**; a line (13) uses the same keys for its two unordered end points.

**Text-object fields** (4, 17, 25, 32, 33, 34, 41, 217, 226):

| Key | Type | Default | Meaning |
|---|---|---|---|
| `Orientation` | enum 0–3 | 0 | text rotation 0°/90°/180°/270° counter-clockwise (`TRotationBy90`). On save Altium Designer 26 moves a text with orientation 1 or 3 to a font entry with a 90° `Rotation` (§6.31.2); the drawn rotation follows `Orientation`, not the font, and writers need not do this |
| `Justification` | enum 0–8 | 0 | which point of the text box `Location` is: 0 BottomLeft, 1 BottomCenter, 2 BottomRight, 3 CenterLeft, 4 Center, 5 CenterRight, 6 TopLeft, 7 TopCenter, 8 TopRight (`TTextJustification`) |
| `IsMirrored` | bool | F | text mirrored |
| `FontID` | int | — (written) | font table entry (§6.31.2) |
| `IsHidden` | bool | F | hidden |

---

### 6.1 `RECORD=1` — Component

Purpose: one placed **part (unit)** of a library symbol. A multi-part part placed as U1A and U1B is two records.
Stream FileHeader. Owner: sheet. Children (in this order, contiguous): the library symbol's pins (each followed by
its own 41 children), graphics and parameters interleaved in library order, **all parts and all display modes**;
then `34` designator, `41 Name=Comment`, `44` implementation list. Components normally end with exactly these three
records.

Key order (E3; optional keys in brackets): `RECORD, LibReference, [ComponentDescription], PartCount,
DisplayModeCount, IndexInSheet, OwnerPartId, [UnionIndex], Location.X, [Location.X_Frac], Location.Y,
[Location.Y_Frac], [DisplayMode], [IsMirrored], [Orientation], CurrentPartId, [ShowHiddenPins], [ShowHiddenFields],
[LibraryPath], SourceLibraryName, [DatabaseTableName], [SheetPartFileName], TargetFileName, UniqueID, AreaColor,
Color, [DisplayFieldNames], [PinColor], [OverideColors], [DesignatorLocked], PartIDLocked, [NotUseLibraryName],
[PinsMoveable], [NotUseDBTableName], [AliasList], DesignItemId, [VaultGUID, ItemGUID, RevisionGUID],
[SymbolVaultGUID, SymbolItemGUID, SymbolRevisionGUID], AllPinCount, [ComponentKind], [ComponentKindVersion2],
[ComponentKindVersion3]` (`ShowHiddenFields` after `CurrentPartId`, `DisplayFieldNames` after `Color`,
`ComponentKindVersion3` last; in E0/E1 `NotUseLibraryName` after `PartIDLocked`). The relative order of `ShowHiddenPins` and `ShowHiddenFields`, and of `DisplayFieldNames` and
`PinColor`/`OverideColors`, is undetermined.

| Key | Type | Default | Meaning |
|---|---|---|---|
| `LibReference` | str | — (always) | symbol name in the source library |
| `ComponentDescription` | str | "" | component description. A **parameter** named `Description` (any case) owned by a component or sheet symbol is **dropped by Altium Designer 26 on load**, and `ComponentDescription` is left unchanged; such a parameter survives only in a save made in the same session that created it. Writers MUST put the description here, never in a parameter |
| `PartCount` | int | — (always) | **number of parts + 1** (single-part = 2); part ids run 1…PartCount−1. Children with `OwnerPartId` > PartCount−1 occur rarely: readers MUST keep them |
| `DisplayModeCount` | int | 1 | number of display modes (normal + alternates). Components with alternate-mode children but `DisplayModeCount=1` occur: readers MUST NOT drop such children |
| `IndexInSheet`, `OwnerPartId` | | | placement; `OwnerPartId=-1` (almost always) |
| `Location.X/Y` | coord | 0 | sheet position of the library symbol's origin (0,0) |
| `Orientation` | enum 0–3 | 0 | quarter turns counter-clockwise (§7.1) |
| `IsMirrored` | bool | F | mirrored left↔right, applied after rotation (§7.1) |
| `DisplayMode` | int | 0 | display mode shown (0 normal); `DisplayMode=1` is written for the alternate mode |
| `CurrentPartId` | int | 1 (written) | part (unit) this record shows, 1-based |
| `ShowHiddenPins` | bool | F | show hidden pins |
| `LibraryPath` | str | `*` | full path of the library file when placed from it (Altium Designer 26), `*` none; often omitted in older E3 files; **never added on load** (§4.4) |
| `SourceLibraryName` | str | `*` | library file name it was placed from (`X.SchLib`, `.IntLib`, `.DbLib`, `.SVNDbLib`), `Altium Content Vault`, a workspace name; **never added on load** |
| `DatabaseTableName` | str | "" | DbLib table |
| `NotUseDBTableName` | bool | F | link by key only (sic spelling; the spelling `NotUsedBTableName` MUST NOT be assumed; third-party ASCII files write `NOTUSEDDBTABLENAME`, §1.2) |
| `NotUseLibraryName` | bool | F | E0/E1 only (rare); meaning not specified (NOTE: probably "do not use library name") |
| `SheetPartFileName` | str | `*` | sheet/project implementing a sheet part / FPGA core; Altium Designer 26 does not write it for newly placed parts but **keeps it as read** |
| `TargetFileName` | str | `*` | FPGA configuration name |
| `UniqueID` | str | — | §5.6 |
| `AreaColor` | colour | 0 | body fill; Altium Designer default `11599871` (#FFFFB0) |
| `Color` | colour | 0 | body line; default `128` (#800000) |
| `OverideColors` | bool | F | local colours on (sic); with it Altium Designer 26 writes `Color`, `AreaColor`, `PinColor` |
| `PinColor` | colour | 0 | pin colour with local colours |
| `DesignatorLocked` | bool | F | designator locked against annotation |
| `PartIDLocked` | bool T/F | F | part id locked; written as `F` too (all eras). T on most multi-part placements |
| `PinsMoveable` | bool | F | pins may be moved on the sheet ("Lock pins" off) |
| `AliasList` | str | "" | library aliases (E0/E1) |
| `DesignItemId` | str | — | design item id: usually = `LibReference` for SchLib parts; otherwise the DbLib key (e.g. MPN) or the vault item id |
| `VaultGUID`, `ItemGUID`, `RevisionGUID` | GUID | "" | managed component link |
| `SymbolVaultGUID`, `SymbolItemGUID`, `SymbolRevisionGUID` | GUID | "" | managed symbol link |
| `AllPinCount` | int | 0 | **number of distinct pin designators among the pins of display mode 0** (all parts); e.g. a symbol with 20 pin records but 9 distinct designators has `AllPinCount=9`. Altium Designer 26 computes it when absent; omitted when 0 (pinless parts); a stored value is **kept as read** even when it differs from this rule |
| `ComponentKind` | enum | 0 | component type 1–4 (Mechanical, Graphical, Net Tie (In BOM), Net Tie); 0 omitted |
| `ComponentKindVersion2`, `ComponentKindVersion3` | enum | — | written **instead of** `ComponentKind`: kind 5 Standard (No BOM) → `ComponentKindVersion2=5`; kind 6 **Jumper** → `ComponentKindVersion3=6`. `ComponentKindVersion2` takes only the value 5 |
| `UnionIndex`, `SelectionMemory`, `GraphicallyLocked` | | | shared fields (rare) |
| `ShowHiddenFields`, `DisplayFieldNames` | bool | F | "show hidden fields": Altium Designer 26 writes **both** `ShowHiddenFields=T|DisplayFieldNames=T` |
| `SymbolReference`, `DatabaseLibraryName`, `LibraryIdentifier`, `LibIdentifierKind`, `ConfigurationParameters`, `ConfiguratorName`, `IsUserConfigurable`, `Revision*`, `UseDBTableName`, `UseLibraryName`, `VariantOption`, `VaultHRID`, `GenericComponentTemplateGUID`, `Disabled`, `Dimmed` | | | never present in Altium-written files: writers SHOULD NOT write them |

Component kind (`TComponentKind`): effective kind = `ComponentKindVersion2` if present (or `ComponentKindVersion3`
for kind 6), else `ComponentKind`, else 0.

| Value | Name | BOM | PCB |
|---|---|---|---|
| 0 | Standard | yes | yes |
| 1 | Mechanical | yes | yes |
| 2 | Graphical | no | no |
| 3 | Net Tie (In BOM) | yes | yes |
| 4 | Net Tie | no | yes |
| 5 | Standard (No BOM) — only via `ComponentKindVersion2` | no | yes |
| 6 | Jumper — only via `ComponentKindVersion3` | not specified | not specified |

### 6.2 `RECORD=2` — Pin (text form on a sheet)

Purpose: one pin of a placed component. Stream FileHeader. Owner: a `RECORD=1` (top-level pins occur only
exceptionally). Children: `41 Name=PinUniqueId` (E3 always), optionally `41 Name=HiddenNetName` (net of a
hidden power pin) and in E0/E1 `PinNumberDisplay`, `SI_INPUT_MODEL`, `SI_OUTPUT_MODEL`, `GENERATED_NET_NAME`,
`PULL_UP`, `Order`. **Pins never write `IndexInSheet`** but occupy a slot in the owner's child numbering (§5.3).

Key order (E3): `RECORD, OwnerIndex, OwnerPartId, [OwnerPartDisplayMode], [SymBol_InnerEdge], [SymBol_OuterEdge],
[SymBol_Inner], [SymBol_Outer], [Description], [FormalType], [Electrical], PinConglomerate, PinLength,
[PinLength_Frac], Location.X, [_Frac], Location.Y, [_Frac], [Color], [Name], [Designator], [SwapIdPin],
[%UTF8%SwapIDPart, SwapIDPart (+ empty field)], [DefaultValue], [SwapIdPair], [PinName_PositionConglomerate,
Name_CustomPosition_Margin(+_Frac), Name_CustomPosition_VerticalMargin, Name_CustomFontID, Name_CustomColor],
[PinDesignator_PositionConglomerate, Designator_CustomPosition_Margin(+_Frac), Designator_CustomPosition_VerticalMargin,
Designator_CustomFontID, Designator_CustomColor], [SymBol_LineWidth], [PinPackageLength(+_Frac)],
PinPropagationDelay, UniqueID, [HidePinNameAsFunction], [PinSelectedFunctionsCount, PinSelectedFunction1…],
[PinDefinedFunctionsCount, PinDefinedFunction1…]`.

| Key | Type | Default | Meaning |
|---|---|---|---|
| `OwnerIndex` | int | — | the component |
| `OwnerPartId` | int | 0 | part 1…; absent = all parts |
| `OwnerPartDisplayMode` | int | 0 | display mode |
| `Description` | str | "" | pin description |
| `FormalType` | int | **0** | `TStdLogicState` (Appendix A.13); `1` when present (Altium Designer never writes `FormalType=0`); absent = 0, omitted like any default value (§4.4). When Altium Designer 26 places a part it copies the library pin's value: a library pin storing 1 gets `FormalType=1`, a library pin storing 0 (`SCHLIB-FORMAT.md` §7.1) gets no key, also per display mode; it never adds the key to pins it loads. In most files a component has the key on all its pins or on none (pins without it typically also lack `SwapIDPart`, as do the library pins that store `FormalType` 0); a part placed from a library whose pins differ gets it per pin, so readers MUST NOT assume all or none |
| `Electrical` | enum TPinElectrical | 0 (Input) | 0 Input, 1 I/O, 2 Output, 3 Open Collector, 4 Passive, 5 HiZ, 6 Open Emitter, 7 Power. Input is omitted |
| `PinConglomerate` | int bits | 0 | bit field below |
| `PinLength` | coord | 0 | length from body end to tip |
| `Location.X/Y` | coord | 0 | **body end** of the pin (the electrical hot spot is the tip, §7.4) |
| `Color` | colour | 0 | pin colour (only with local colours) |
| `Name` | str | "" | pin name, `\` overbar convention |
| `Designator` | str | "" | pin number |
| `SymBol_InnerEdge`, `SymBol_OuterEdge`, `SymBol_Inner`, `SymBol_Outer` | enum TIeeeSymbol | 0 | IEEE decorations (table below); Altium Designer 26 writes the value set in the library unchanged, including 35/36 (internal pull-up/down) in `SymBol_Inner`. Spelling `SymBol_` (capital B) in E2/E3, `SYMBOL_` in E0/E1 |
| `SymBol_LineWidth` | enum TSize | 0 | line width of the decorations |
| `SwapIdPin` | str | "" | pin swap group |
| `SwapIDPart` | str | "" | `<partSwapGroup>|&|<partPinSequence>` with pipe stand-ins and the extra empty field after a trailing pipe (§3.2). Altium Designer 26 writes it on a pin it places when the library pin stores a swap value (`|&|` → `Ž&Ž`; swap ids `A` and `1` → `SwapIDPart=AŽ&Ž1`, twin `A¦&¦1`), and omits it when the library pin's field is empty (whatever its `FormalType`); older files often lack it |
| `SwapIdPair` | str | "" | differential-pair swap id (`bank12`) |
| `DefaultValue` | str | "" | never present in Altium-written files; meaning not specified |
| `PinName_PositionConglomerate`, `PinDesignator_PositionConglomerate` | int bits | 0 | bit0 custom position, bit1 rotation anchored to component, bits 2–3 quarter-turn rotation (with bit0), bit4 custom font/colour. Example: custom position + anchor component + rotation 90° + custom font → `23`; custom position only → `1` |
| `Name_CustomPosition_Margin`, `…_VerticalMargin`, `Designator_CustomPosition_Margin`, `…_VerticalMargin` | coord | 0 | custom offsets (with bit0): 50 mil → `5`, 30 mil → `3` |
| `Name_CustomFontID`, `Name_CustomColor`, `Designator_CustomFontID`, `Designator_CustomColor` | int/colour | 0 | custom font (sheet font id) and colour (with bit4) |
| `PinPackageLength` | coord | 0 | pin package length (length tuning), with `_Frac`. In a library the value is held in the `PinPackageLength` side stream as one integer in units of 1/10 000 mil, i.e. this value × 100 000 (`SCHLIB-FORMAT.md` §8.4) |
| `PinPropagationDelay` | real (`E` format) | 0 | seconds; Altium Designer 26 writes `0.000000E+000` on every pin and re-creates the key when missing |
| `UniqueID` | str | — | = `Text` of the pin's `PinUniqueId` parameter |
| `HidePinNameAsFunction` | bool | F | rare, from `MinorVersion` 9; meaning not specified (NOTE: probably "show the selected function instead of the name") |
| `PinDefinedFunctionsCount`, `PinDefinedFunction<n>` (n from 1), `PinSelectedFunctionsCount`, `PinSelectedFunction<n>` | int/str | none | alternate pin functions (multi-function pins, Altium Designer 21 and later; `FileVersionInfo` "Custom names for multifunctional pins") |
| `HiddenNetName` | — | — | **not a pin key on sheets**: a pin-owned `41 Name=HiddenNetName` |
| `Width`, `Disabled`, `Dimmed` | | | never present in Altium-written files; writers SHOULD NOT write them |

`PinConglomerate` bits:

| Bit | Meaning |
|---|---|
| 0–1 | direction from body end to tip: 0 right (+x), 1 up (+y), 2 left, 3 down |
| 0x04 | hidden pin (`HID` pin: 60 = 0x3C) |
| 0x08 | show name (pins with name hidden: 33/35 = 0x21/0x23) |
| 0x10 | show designator (number) |
| 0x20 | not accessible (part of component). **Altium Designer 26 sets it on every pin it places** (values 56, 58, 60, 33, 35); set on nearly all pins in Altium-written files. Altium Designer accepts pins without it. Writers SHOULD set it |
| 0x40 | graphically locked (§6.0 `GraphicallyLocked`); combines with the other bits. Altium Designer 26 writes it for a pin locked since the document was loaded, clears it on load, and does not carry it over when a library component is placed |
| 0x80 | never set |

Pin IEEE decorations use the `TIeeeSymbol` numbering (Appendix A.6), the same ordinals as `Symbol` of record 3. Legal
values per slot:

| Key | Values |
|---|---|
| `SymBol_InnerEdge` | 0 none, 3 clock |
| `SymBol_OuterEdge` | 0, 1 dot (negation), 4 active-low input, 17 active-low output |
| `SymBol_Inner` | 0, 8 postponed output, 9 open collector, 10 HiZ, 11 high current, 12 pulse, 13 Schmitt, 22 open collector pull-up, 23 open emitter, 24 open emitter pull-up, 30 shift left, 32 open output, 35 internal pull-up, 36 internal pull-down (value 3 occurs in some old pins = clock in the wrong slot) |
| `SymBol_Outer` | 0, 2 right-left signal flow, 5 analog in, 6 not logic connection, 25 digital in, 33 left-right flow, 34 bidirectional |

SchLib ↔ SchDoc: in a `.SchLib` Data stream a pin is a **binary** record (flags 1): i32 type 2, u8 0, i16
OwnerPartId, u8 OwnerPartDisplayMode, u8×4 symbols (inner-edge, outer-edge, inner, outer), Pascal string
Description, u8 FormalType, u8 Electrical, u8 PinConglomerate, i16 PinLength, i16 X, i16 Y (whole units), i32
Color, Pascal strings Name, Designator, SwapIdPin, SwapIDPart (real `|&|`), DefaultValue; fractions and wide text live
in SchLib side streams (`PinFrac`, `PinWideText`, `PinTextData`, `PinVerticalMarginData`, `PinFunctionData`,
`PinMiscData`, `PinPackageLength`, `PinSymbolLineWidth`) and become inline keys on a sheet (`SCHLIB-FORMAT.md` §7, §8,
§13). On placement Altium
Designer adds `PinPropagationDelay`, `UniqueID` and the `PinUniqueId` parameter and transforms coordinates (§7).

### 6.3 `RECORD=3` — IEEE symbol

Purpose: IEEE/ANSI logic qualifier drawn inside a symbol body. Owner: component (always). No `UniqueID`, no
`AreaColor`.

Key order: `RECORD, OwnerIndex, IsNotAccesible, IndexInSheet, OwnerPartId, [OwnerPartDisplayMode], Symbol,
Location.X, [_Frac], Location.Y, [_Frac], ScaleFactor, [ScaleFactor_Frac], [Orientation], LineWidth, Color, [Mirror]`.

| Key | Type | Default | Meaning |
|---|---|---|---|
| `Symbol` | enum TIeeeSymbol | 0 | which symbol (Appendix A.6). Altium Designer 26 writes values 1…36 exactly as set (35/36 = internal pull-up/down) |
| `Location.X/Y` | coord | 0 | anchor |
| `ScaleFactor` | coord | 0 | size; size 10 → `ScaleFactor=10` |
| `Orientation` | enum 0–3 | 0 | rotation |
| `Mirror` | bool | F | mirrored — note: **`Mirror`**, not `IsMirrored` |
| `LineWidth`, `Color` | | 0 | stroke |

### 6.4 `RECORD=4` — Label (text string)

Purpose: single-line free text. Owners: sheet, component, template (39). Special strings: a `Text` starting with `=`
shows a parameter/special string (`=SheetNumber`, `=CurrentDate`, `=Title`, `=PROJECT_TITLE_LINE_1`…).

Key order: `RECORD, [OwnerIndex], [IsNotAccesible], IndexInSheet, OwnerPartId, [OwnerPartDisplayMode], [UnionIndex],
Location.X, [_Frac], Location.Y, [_Frac], [Orientation], [Justification], [Color], FontID, [%UTF8%Text], Text,
[IsMirrored], [URL], UniqueID`.

| Key | Type | Default | Meaning |
|---|---|---|---|
| `Location.X/Y` | coord | 0 | anchor = justification point |
| `Orientation`, `Justification`, `IsMirrored`, `FontID` | | | §6.0; Altium Designer 26 writes `Justification` 1–8 and `IsMirrored=T` as set |
| `Color` | colour | 0 | text colour (Altium Designer default for new text 8388608 navy) |
| `Text` | str | "" | text, `~` literal, `|` as 0x8E |
| `URL` | str | "" | hyperlink target on a label (rare). Altium Designer 26 has a separate hyperlink object (`RECORD=226`, §6.226) |
| `IsHidden` | bool | F | never present in binary files |

### 6.5 `RECORD=5` — Bezier

Owners: component (most), sheet. Cubic Bézier chain. No `Location`, `AreaColor`, line style.

Key order: `RECORD, OwnerIndex, IsNotAccesible, IndexInSheet, OwnerPartId, LineWidth, Color, LocationCount, Xn, Yn…,
UniqueID`.

| Key | Type | Default | Meaning |
|---|---|---|---|
| `LocationCount` | int | 0 | control points; valid 4 + 3k (4, 7, 10, 13, 16 …; Altium Designer 26 writes e.g. 7 for a two-segment curve); other counts (3, 5, 11) occur in old files |
| `Xn`, `Yn` | coord | 0 | P0, P1, P2, P3, P4 …; segment k uses P(3k)…P(3k+3) |
| `LineWidth`, `Color` | | 0 | stroke |

NOTE: Altium Designer probably flattens each cubic by recursive midpoint subdivision, depth 5 (32 segments).

### 6.6 `RECORD=6` — Polyline

Owners: component, template, sheet. Open line through vertices with optional end shapes.

Key order: `RECORD, OwnerIndex, IsNotAccesible, IndexInSheet, OwnerPartId, [OwnerPartDisplayMode], LineWidth,
[LineStyle], [StartLineShape], [EndLineShape], [LineShapeSize], Color, LocationCount, X1, [X1_Frac], Y1, [Y1_Frac], …,
[LineStyleExt], UniqueID`.

| Key | Type | Default | Meaning |
|---|---|---|---|
| `LocationCount`, `Xn/Yn` | | 0 | vertices (§4.3; `ExtraLocationCount`/`EXn` beyond 50) |
| `LineWidth` | enum TSize | 0 | |
| `LineStyle`, `LineStyleExt` | enum | 0 | line style (table); Altium Designer 26 adds `LineStyleExt` equal to `LineStyle` where only `LineStyle` is stored |
| `StartLineShape`, `EndLineShape` | enum TLineShape | 0 | end decoration: 0 None, 1 Arrow, 2 SolidArrow, 3 Tail, 4 SolidTail, 5 Circle, 6 Square — all 7 written as set |
| `LineShapeSize` | enum TSize | 0 | decoration size 0–3 |
| `Color` | colour | 0 | |

**Line style** (records 6, 13, 14, 225; not 5, 7–12, 26, 27, 37):

| Style | `LineStyle` | `LineStyleExt` | Note |
|---|---|---|---|
| 0 Solid | — | — | |
| 1 Dashed | 1 | 1 | line 13, blanket 225; a rectangle writes only `LineStyleExt=1` |
| 2 Dotted | 2 | 2 | line; a rectangle writes only `LineStyleExt=2` |
| 3 Dash-dot | — | 3 | line, rectangle, blanket |

`LineStyle` is the legacy `TLineStyle` (0–2); `LineStyleExt` (later) carries 0–3. Readers MUST use
`LineStyleExt` if present, else `LineStyle`. Writers: dash-dot → only `LineStyleExt=3`; dashed/dotted → both;
rectangles (14) write only `LineStyleExt`, never `LineStyle`. Wires, buses, bus entries, polygons and rounded
rectangles carry no line style.

### 6.7 `RECORD=7` — Polygon

Owners: component (most), sheet. Closed (last vertex joins the first implicitly), optionally filled. No line style.

Key order: `RECORD, OwnerIndex, IsNotAccesible, IndexInSheet, OwnerPartId, [OwnerPartDisplayMode], LineWidth, Color,
AreaColor, [IsSolid], [Transparent], LocationCount, X1, [X1_Frac], Y1, [Y1_Frac] …, [ExtraLocationCount, EX51 …],
UniqueID`.

| Key | Type | Default | Meaning |
|---|---|---|---|
| `LocationCount`, `Xn/Yn` | | 0 | ≤ 50 vertices |
| `ExtraLocationCount`, `EXn/EYn` (n ≥ 51) | | 0 | further vertices (§4.3) |
| `LineWidth`, `Color` | | 0 | border |
| `AreaColor` | colour | 0 | fill |
| `IsSolid` | bool | F | filled |
| `Transparent` | bool | F | fill drawn semi-transparent |
| `IgnoreOnLoad` | bool | F | **legacy continuation chunk** of a point list longer than 50 vertices (§4.3): after the main record (`LocationCount=50` + `EXTRALOCATIONCOUNT` + `EX51…`), Altium Designer writes further records of the same type, same `UniqueID`, `IgnoreOnLoad=T`, holding vertices 50–99, 99–148, … (overlapping by one vertex) for readers that ignore `EX` keys. Altium Designer skips them on load and regenerates them on save. Readers MUST skip them. Altium Designer does not need them: it reads all vertices from the main record (§4.3); writers SHOULD still write them for other readers |

### 6.8 `RECORD=8` — Ellipse (and circle)

Owners: component, sheet.

Key order: `RECORD, OwnerIndex, IsNotAccesible, IndexInSheet, OwnerPartId, [OwnerPartDisplayMode], Location.X,
[_Frac], Location.Y, [_Frac], Radius, [Radius_Frac], SecondaryRadius, [SecondaryRadius_Frac], LineWidth, Color,
AreaColor, [IsSolid], [Transparent], UniqueID`.

| Key | Type | Default | Meaning |
|---|---|---|---|
| `Location.X/Y` | coord | 0 | centre |
| `Radius` | coord | 0 | x radius |
| `SecondaryRadius` | coord | 0 | y radius (= Radius for a circle) |
| `LineWidth`, `Color`, `AreaColor`, `IsSolid`, `Transparent` | | | border / fill |

### 6.9 `RECORD=9` — Pie

Owners: component, sheet. Filled circular sector. **No `UniqueID`**.

Key order: `RECORD, OwnerIndex, IsNotAccesible, IndexInSheet, OwnerPartId, [OwnerPartDisplayMode], Location.X,
[_Frac], Location.Y, [_Frac], Radius, [Radius_Frac], [LineWidth], StartAngle, EndAngle, Color, AreaColor, IsSolid`.

| Key | Type | Default | Meaning |
|---|---|---|---|
| `Location.X/Y`, `Radius` | coord | 0 | centre, radius (no SecondaryRadius) |
| `StartAngle`, `EndAngle` | real `%.3f` | 0 | degrees, §6.12 convention |
| `LineWidth`, `Color`, `AreaColor` | | 0 | |
| `IsSolid` | bool | F | always T in Altium-written files |

### 6.10 `RECORD=10` — Rounded rectangle

Owners: component, sheet. No line style, no `Transparent`.

Key order: `RECORD, OwnerIndex, IsNotAccesible, IndexInSheet, OwnerPartId, [OwnerPartDisplayMode], Location.X, [_Frac],
Location.Y, [_Frac], Corner.X, [_Frac], Corner.Y, [_Frac], CornerXRadius, [_Frac], CornerYRadius, [_Frac], LineWidth,
Color, AreaColor, [IsSolid], UniqueID`.

| Key | Type | Default | Meaning |
|---|---|---|---|
| `Location`, `Corner` | coord | 0 | lower-left, upper-right |
| `CornerXRadius`, `CornerYRadius` | coord | 0 | corner radii (elliptical when different) |
| `LineWidth`, `Color`, `AreaColor`, `IsSolid` | | | |

### 6.11 `RECORD=11` — Elliptical arc

Owner: component (always). Key order: `RECORD, OwnerIndex, IsNotAccesible, IndexInSheet, OwnerPartId,
[OwnerPartDisplayMode], Location.X, [_Frac], Location.Y, [_Frac], Radius, [Radius_Frac], SecondaryRadius,
[SecondaryRadius_Frac], LineWidth, [StartAngle], EndAngle, Color, UniqueID`.

Fields as §6.12 plus `SecondaryRadius` (y radius). No fill.

### 6.12 `RECORD=12` — Arc

Owners: component, sheet. Key order: `RECORD, OwnerIndex, IsNotAccesible, IndexInSheet, OwnerPartId,
[OwnerPartDisplayMode], Location.X, [_Frac], Location.Y, [_Frac], Radius, [Radius_Frac], LineWidth, [StartAngle],
EndAngle, Color, UniqueID`.

| Key | Type | Default | Meaning |
|---|---|---|---|
| `Location.X/Y` | coord | 0 | centre |
| `Radius` | coord | 0 | radius, whole units + `Radius_Frac` (§4.2): 25.4 mil → `Radius=2|Radius_Frac=54000` |
| `StartAngle`, `EndAngle` | real `%.3f` | 0 | degrees; 0° = +x, counter-clockwise (y up); drawn CCW from start to end (if end < start, end + 360). `StartAngle` is omitted when 0. Full circle = `StartAngle` absent + `EndAngle=360.000`; `StartAngle=360.000` also occurs and means 0 — readers SHOULD normalise |
| `LineWidth`, `Color` | | 0 | |

No fill, no `AreaColor`, no line style.

### 6.13 `RECORD=13` — Line

Owners: component, template, sheet. Key order: `RECORD, OwnerIndex, IsNotAccesible, IndexInSheet,
OwnerPartId, [OwnerPartDisplayMode], Location.X, [_Frac], Location.Y, [_Frac], Corner.X, [_Frac], Corner.Y, [_Frac],
LineWidth, [LineStyle], Color, [LineStyleExt], UniqueID` (`LineStyleExt` follows `Color`; apart from files written by
Altium Designer 26, line-style keys on lines occur only in E1 files).

| Key | Type | Default | Meaning |
|---|---|---|---|
| `Location.X/Y` | coord | 0 | first end point |
| `Corner.X/Y` | coord | 0 | second end point — **not normalised** (Location > Corner is common) |
| `LineWidth`, `Color` | | 0 | |
| `LineStyle`, `LineStyleExt` | | 0 | §6.6; Altium Designer 26: dashed 1/1, dotted 2/2, dash-dot only `LineStyleExt=3` |

### 6.14 `RECORD=14` — Rectangle

Owners: component, sheet, template. Key order: `RECORD, OwnerIndex, IsNotAccesible, [IndexInSheet],
OwnerPartId, [OwnerPartDisplayMode], Location.X, [_Frac], Location.Y, [_Frac], Corner.X, [_Frac], Corner.Y, [_Frac],
[LineStyleExt], [LineWidth], Color, AreaColor, [IsSolid], [Transparent], UniqueID` (`LineStyleExt` **before**
`LineWidth`).

| Key | Type | Default | Meaning |
|---|---|---|---|
| `Location`, `Corner` | coord | 0 | lower-left, upper-right (always normalised) |
| `LineWidth` | enum TSize | 0 | border; Altium Designer drops `LineWidth=0` on save (§4.4) |
| `LineStyleExt` | enum | 0 | only this key, never `LineStyle` (Altium Designer 26 writes 1, 2, 3) |
| `Color`, `AreaColor`, `IsSolid`, `Transparent` | | | border, fill |

### 6.15 `RECORD=15` — Sheet symbol

Purpose: hierarchical block standing for a child document. Owner: sheet. Children in this order: `16` sheet entries,
`32` sheet name, `33` sheet file name.

Key order: `RECORD, IndexInSheet, OwnerPartId, Location.X, [_Frac], Location.Y, [_Frac], XSize, [XSize_Frac], YSize,
[YSize_Frac], [LineWidth], Color, AreaColor, IsSolid, [ShowHiddenFields], UniqueID, SymbolType, [DesignItemId,
SourceLibraryName, RevisionName, VaultGUID, ItemGUID, RevisionGUID]`.

| Key | Type | Default | Meaning |
|---|---|---|---|
| `Location.X/Y` | coord | 0 | **top-left** corner |
| `XSize`, `YSize` | coord | 0 | width to the right, height **downward** |
| `LineWidth` | enum TSize | 0 | border |
| `Color` / `AreaColor` | colour | 0 | defaults 128 / 8454016 (#80FF80) |
| `IsSolid` | bool | F | always T |
| `ShowHiddenFields` | bool | F | |
| `SymbolType` | text enum | `Normal` | `Normal`, `Device Sheet`, `Design Item` (always written in E2/E3; readers SHOULD also accept an integer). Nearly all sheet symbols are `Normal`. A device-sheet symbol differs from a normal one only by `SymbolType=Device Sheet` and its default `AreaColor` (device-sheet paragraph below) |
| `DesignItemId`, `SourceLibraryName`, `RevisionName`, `VaultGUID`, `ItemGUID`, `RevisionGUID` | str | "" | reusable design item (rare); not written for a file-based device sheet |
| `LibIdentifierKind`, `LibraryIdentifier` | | | never present in Altium-written files, and dropped by Altium Designer 26 on load |

A sheet symbol has **no mirror key** (Altium Designer 26 writes none, and drops an `IsMirrored` key on load).
Mirroring a sheet symbol (X or Y while dragging) is stored by rewriting its entries (§6.16) and moving `Location`
(mirrored about the cursor); the name and file-name texts are re-placed at the new top-left corner, not mirrored.
X flip: `Side` 0 ↔ 1 with `DistanceFromTop` unchanged; a top or bottom entry keeps its `Side` and gets
`DistanceFromTop` = W − d, W = `XSize` in 100-mil steps. Y flip: `Side` 2 ↔ 3 with the same distance; a left or right
entry gets `DistanceFromTop` = H − d, H = `YSize` in 100-mil steps. `IOType`, `ArrowKind` and the entry order do not
change.

Multi-channel: repeated sheets are separate symbols pointing to the same file (`CH1`, `CH2` …). A `Repeat(CH,1,4)`
designator is stored verbatim as the 32 `Text`, with no extra keys on 15/16/32; entries named `Repeat(SIG)`
likewise. Repeated and device sheets re-save without new keys.

Device sheets: Altium Designer 26 writes a new device-sheet symbol (sheet taken from a device-sheet folder of the
preferences) with the normal key set and order: `RECORD=15, IndexInSheet, OwnerPartId=-1,
Location, XSize=150, YSize=50, Color=128, AreaColor=10942152` (#C8F6A6), `IsSolid=T, UniqueID, SymbolType=Device Sheet`;
no `DesignItemId`, `SourceLibraryName` or GUID keys and no folder path anywhere. Its 32 name is `U_` + the sheet's file
name, and its 33 file name is the file name **without** `.SchDoc` (`U_DS1`, `DS1`). NOTE: Altium Designer probably
finds the device sheet again by that name in the device-sheet folders of the user's preferences. Readers MUST NOT
expect a path or an extension in a device-sheet file name.

### 6.16 `RECORD=16` — Sheet entry

Owner: a `15`. Key order: `RECORD, OwnerIndex, IndexInSheet, OwnerPartId, [Side], DistanceFromTop,
[DistanceFromTop_Frac1], Color, AreaColor, TextColor, TextFontID, TextStyle, Name, [HarnessType], UniqueID, [IOType],
[Style], ArrowKind`.

| Key | Type | Default | Meaning |
|---|---|---|---|
| `Side` | enum `TLeftRightSide` | 0 | 0 Left (omitted), 1 Right, 2 Top, 3 Bottom |
| `DistanceFromTop` (+`DistanceFromTop_Frac1`) | 100-mil steps (§4.2) | 0 | offset from the symbol's top edge (left/right) or left edge (top/bottom): 150 mil → `1` + `500000`; 105 mil → `1` + `50000`; 400 mil → `4`; 50 mil → `DistanceFromTop_Frac1=500000` alone |
| `Name` | str | "" | joins the same-named port in the child sheet |
| `IOType` | enum TPortIO | 0 | 0 Unspecified, 1 Output, 2 Input, 3 Bidirectional; may differ from the child port (ERC only) |
| `Style` | enum TPortArrowStyle | 0 | legacy arrow style. Altium Designer 26 writes it when it is set on a newly created entry, but **drops it on every load, whatever the IOType**; absent in nearly all MinorVersion 13 files. Writers SHOULD omit it |
| `ArrowKind` | text enum | `Block & Triangle` | `Block & Triangle`, `Triangle`, `Arrow`, `Arrow Tail` (index 0–3), written by name; usually absent in E0 |
| `TextStyle` | text enum | `Full` | `Full`, `Prefix` (bus-name display), written by name; usually absent in E0 |
| `HarnessType` | str | "" | entry carries a harness of that type |
| `TextFontID` | int | — (always) | font (note: **TextFontID**, not FontID); Altium Designer 26 adds `TextFontID=1` to E0 entries lacking it |
| `Color` / `AreaColor` / `TextColor` | colour | 0 | defaults 128 / 8454143 (#FFFF80) / 128 |
| `HarnessColor` | colour | — | never present in Altium-written files; meaning not specified |

Hot spot: §8.1.

### 6.17 `RECORD=17` — Power port (power object) and off-sheet connector

Owner: sheet. Key order: `RECORD, IndexInSheet, OwnerPartId, [UnionIndex], [Style], ShowNetName,
Location.X, [_Frac], Location.Y, [_Frac], [Orientation], Color, [FontID], Text, [IsCrossSheetConnector], UniqueID`.

| Key | Type | Default | Meaning |
|---|---|---|---|
| `Location.X/Y` | coord | 0 | **hot spot** (single connection point) |
| `Style` | enum | 0 | symbol (table); 0 omitted |
| `Orientation` | enum 0–3 | 0 | direction from the hot spot to the symbol: 0 right, 1 up, 2 left, 3 down. Bars/arrows usually 1, grounds 3 |
| `ShowNetName` | bool T/F | T (always written) | show `Text`; `ShowNetName=F` written when off; absent in E0 — Altium Designer 26 reads absent as T and writes `T` |
| `Text` | str | "" | net name (global scope) |
| `IsCrossSheetConnector` | bool | F | T ⇒ off-sheet connector; then `Style` uses `TCrossSheetConnectorStyle`: 0 Left, 1 Right |
| `Color` | colour | 0 | default 128; cross-sheet 255 |
| `FontID` | int | not specified (NOTE: probably 1) | sometimes absent; a power port without `FontID` is loaded and saved without it |
| `IsCustomStyle`, `IsMirrored`, `Justification`, `AreaColor`, `ObjectDefinitionId`, `OverrideDisplayString` | | | never present in Altium-written files and not written by Altium Designer 26; meaning not specified |

Power-port `Style` (`TPowerObjectStyle`: `ePowerCircle` … `ePowerGndEarth`, `eGOSTPowerArrow`, `eGOSTPowerGndPower`,
`eGOSTPowerGndEarth`, `eGOSTPowerBar`). Altium Designer 26 writes each value 0–10 as set, at every orientation, and
draws each correctly:

| Value | Name |
|---|---|
| 0 | Circle |
| 1 | Arrow |
| 2 | Bar |
| 3 | Wave |
| 4 | Power ground (GND) |
| 5 | Signal ground |
| 6 | Earth |
| 7 | GOST arrow |
| 8 | GOST power ground |
| 9 | GOST earth |
| 10 | GOST bar |

Off-sheet connector: `IsCrossSheetConnector=T`, `Style` 0 (omitted) / 1 = TCrossSheetConnectorStyle
Left/Right, `Orientation` 0–3, `Color=255`. NOTE: special names `GNDBUS[..]`/`VCCBUS[..]` (old files) are probably
displayed as GND/VCC.

### 6.18 `RECORD=18` — Port

Owner: sheet (may own 41 parameters, §5.2). Key order: `RECORD, IndexInSheet, OwnerPartId,
[Style], [IOType], [Alignment], Width, [Width_Frac], Location.X, [_Frac], Location.Y, [_Frac], Color, FontID,
AreaColor, TextColor, Name, [HarnessType], UniqueID, Height, [Height_Frac], [BorderWidth], [AutoSize],
[PortNameIsHidden]` (`BorderWidth` before `AutoSize`, `PortNameIsHidden` after `AutoSize`).

| Key | Type | Default | Meaning |
|---|---|---|---|
| `Location.X/Y` | coord | 0 | one end of the port body on its centre line |
| `Width` | coord | 0 | body length: horizontal ports extend **right** (x + Width); vertical ports (Style 4–7) extend **up** (y + Width) |
| `Height` | coord | 0 | body thickness: 10 by default (occasionally 11 in E3 files); `Height=20` written when set; Altium Designer 26 adds `Height=10` (and the `SystemFont` entry as `FontID`) to old ports lacking them |
| `Name` | str | "" | port/net name; may be a bus range `X[0..7]` |
| `IOType` | enum TPortIO | 0 | 0 Unspecified, 1 Output, 2 Input, 3 Bidirectional (written as set) |
| `Style` | enum TPortArrowStyle | 0 | 0 None (horizontal), 1 Left, 2 Right, 3 Left&Right, 4 None (vertical), 5 Top, 6 Bottom, 7 Top&Bottom. Altium Designer 26 writes every style 1–7 as set on a newly created port, with any IOType. **On load it keeps only the orientation**: 1–3 → 0 (key dropped), 5–7 → 4, 0 and 4 unchanged, **for every IOType**. The drawn arrows follow `IOType` and what is connected to the port's ends (§6.18.1). Writers SHOULD write `Style=4` for vertical ports and nothing for horizontal ones |
| `Alignment` | enum THorizontalAlign | 0 | name alignment in the body: **0 Centre (omitted), 1 Left, 2 Right** — the file value equals the `THorizontalAlign` ordinal. On a vertical port 1 (Left) puts the name at the **top** end (§6.18.1). Note: 1 = Right MUST NOT be assumed |
| `AutoSize` | bool | F | body sized to the name; Altium Designer 26 writes `AutoSize=T` on newly created ports |
| `BorderWidth` | enum TSize | 0 | border width (e.g. `BorderWidth=2`) |
| `HarnessType` | str | "" | harness port: the harness type |
| `PortNameIsHidden` | bool | F | name hidden (`PortNameIsHidden=T`) |
| `Color` / `AreaColor` / `TextColor` | colour | 0 | defaults 128 / 8454143 / 128 |
| `FontID` | int | — | |
| `ConnectedEnd`, `CrossReference`, `HarnessColor`, `IsCustomStyle`, `ObjectDefinitionId`, `OverrideDisplayString`, `ShowNetName` | | | **not written by Altium Designer 26**: a port with custom colours gets only `Color`/`AreaColor`. TPortConnectedEnd (not stored): 0 None, 1 Origin, 2 Extremity, 3 Both |

ASCII files may write the misspelt key `ALIGMENT=0`: readers SHOULD accept it as `Alignment`.

#### 6.18.1 Drawn shape

Altium Designer 26 draws a port's arrows from `IOType` and from what is connected to its two ends; nothing about the
shape is stored (`Style` keeps only the orientation, §6.18). The table below applies with the schematic preferences
"Port Direction" and "Unconnected Left To Right" both on; drawing with other preference settings is not specified. The
*location end* is `Location`; the *far end* is `Location` + `Width` (to the right, or upwards on a vertical port).

| `IOType` | Nothing connected | One end connected | Both ends connected |
|---|---|---|---|
| 0 Unspecified | horizontal: point at the far (right) end; vertical: point at the location (bottom) end | plain box, no point | not specified (NOTE: probably a plain box) |
| 1 Output | as Unspecified | point at the **free** end, away from the connection | undetermined |
| 2 Input | as Unspecified | point at the **connected** end | undetermined |
| 3 Bidirectional | both ends pointed | both ends pointed | both ends pointed |

"Connected" means a wire or bus vertex on the end. Readers that draw ports SHOULD find connections with the hot-spot
rules of §8.1/§8.2 (wire and bus vertices; NOTE: pin tips, power ports, sheet entries and other ports' ends probably
count as well). Occasional connected Output or Input ports are drawn plain; the cause is undetermined (unresolved, §11).

Geometry: the body is `Height` thick, centred on the line through `Location`; a pointed end is a triangle of
length `Height`/2 (5 units for `Height=10`) whose tip lies on the end point. The point length of short ports is not
specified (NOTE: probably min(`Height`/2, `Width`/2)).

Name: font `FontID`, colour `TextColor`, hidden when `PortNameIsHidden=T`. Alignment 1/2 put the name **10
units (100 mil) from the end**, whether that end is pointed or not, measured to the start or end of the text; 0
centres it on the full `Width`. Across the port, the font's GDI cell (§6.31.2) is centred on the port's centre line.
NOTE: on a vertical port the text probably reads upwards, Alignment 1 placing it at the top end and 2 at the bottom end.

NOTE: a port meeting a signal harness (no `HarnessType` stored) is probably drawn filled with the harness colour and
pointed at both ends (unresolved, §11).

### 6.22 `RECORD=22` — No-ERC directive

Owner: sheet. Key order: `RECORD, IndexInSheet, OwnerPartId, Location.X, [_Frac], Location.Y, [_Frac],
Color, [Orientation], Symbol, IsActive, SuppressAll, [ErrorKindSetToSuppress], [ConnectionPairsToSuppress], UniqueID`.

| Key | Type | Default | Meaning |
|---|---|---|---|
| `Location.X/Y` | coord | 0 | point where violations are suppressed (pin tip / wire end) |
| `Symbol` | text enum | `Thin Cross` | `Thin Cross`, `Thick Cross`, `Small Cross`, `Checkbox`, `Triangle` (index 0–4); written in E1–E3 and by Altium Designer 26, usually absent in E0 |
| `Orientation` | enum 0–3 | 0 | rotation; written as set; `1` on most No-ERCs in Altium-written files |
| `Selection` | not specified | — | rare (E1); meaning not specified (NOTE: probably editor state); **dropped by Altium Designer 26 on load**. Writers MUST NOT write it |
| `IsActive` | bool T/F | T | enabled; `IsActive=F` written for an inactive marker; usually absent in E0 (Altium Designer 26 adds `T` on upgrade) |
| `SuppressAll` | bool T/F | T | T: suppress all violations at the point; F: only the listed ones. Usually absent in E0 (Altium Designer 26 adds `T` on upgrade) |
| `ErrorKindSetToSuppress` | str | "" | with SuppressAll=F: comma-separated Altium Designer ERC violation names (`Nets with multiple names`). Quoted values in old files (`"Nets with multiple names"`) are **dropped by Altium Designer 26 on load**, unquoted ones kept: writers MUST write names unquoted |
| `ConnectionPairsToSuppress` | str | "" | with SuppressAll=F: comma-separated connection-matrix pairs `A_B` (`PNO_PNO` = output pin–output pin); codes `PN*` pin (I input, B bidir, O output, C open collector, P passive, Z HiZ, E open emitter, R power), `PT*` port (I,O,B,U), `SE*` sheet entry (I,O,B,U), `UNC` unconnected |
| `Color` | colour | 0 | default 255 |

### 6.23 `RECORD=23` — Error marker

An ERC error marker. In E0 files it occurs rarely, as `INDEXINSHEET, OWNERPARTID=-1, LOCATION.X/Y, COLOR=255` at a wire end.
Altium Designer 26 writes an error marker as exactly `|RECORD=23|IndexInSheet=n|OwnerPartId=-1|Color=255` (no
location). Readers MUST keep it as a top-level object; writers MUST NOT write it (Altium Designer creates it itself).

### 6.25 `RECORD=25` — Net label

Owner: sheet. Key order: `RECORD, IndexInSheet, OwnerPartId, [UnionIndex], Location.X, [_Frac],
Location.Y, [_Frac], [Orientation], [Justification], Color, FontID, Text, [IsMirrored], UniqueID`.

| Key | Type | Default | Meaning |
|---|---|---|---|
| `Location.X/Y` | coord | 0 | **hot spot** = text anchor; normally lies on a wire segment, less often on a bus segment or a pin tip; floating labels are rare |
| `Text` | str | "" | net name; bus name if it contains `[a..b]` (§8.6) |
| `Orientation`, `Justification`, `IsMirrored` | | | §6.0 |
| `FontID` | int | — | §6.0; a net label without `FontID` is loaded with font 1 and saved with `FontID=1` |
| `Color` | colour | 0 | default 128; other colours (e.g. 8388608) are kept as written |

### 6.26 `RECORD=26` — Bus

Owner: sheet. Key order: `RECORD, IndexInSheet, OwnerPartId, LineWidth, Color, LocationCount, X1, Y1 …,
UniqueID` (note: UniqueID **after** the vertices, unlike wires).

Fields as wire (§6.27): `LineWidth` (always 1), `Color` (8388608), vertices, `UnderlineColor` (old; dropped by Altium
Designer 26 on load). Altium Designer 26 writes the same keys. A bus carries no name itself; see §8.6.

### 6.27 `RECORD=27` — Wire

Owner: sheet (some E0/E1 wires carry an `OwnerIndex`). Key order: `RECORD, [OwnerIndex], IndexInSheet,
OwnerPartId, [UnionIndex], [SelectionMemory], LineWidth, Color, [UnderlineColor], UniqueID, LocationCount, X1,
[X1_Frac], Y1, [Y1_Frac] …, [EXTRALOCATIONCOUNT, EX51 …]`; `IgnoreOnLoad` directly after `IndexInSheet`
(§4.3). Note the **upper-case `EXTRALOCATIONCOUNT`**, even in Mixed-era files (also on E0 polygons) (§1.4).

| Key | Type | Default | Meaning |
|---|---|---|---|
| `LineWidth` | enum TSize | 0 | 1 (Small) in nearly all wires |
| `Color` | colour | 0 | default 8388608 (#000080) |
| `LocationCount`, `Xn/Yn` | | | ≥ 2 vertices; consecutive pairs are segments; > 50 vertices → `EXTRALOCATIONCOUNT` + `EX51…` plus `IgnoreOnLoad` continuation records (§4.3) |
| `UnderlineColor` | colour | 0 | old records only; **Altium Designer 26 drops it on load** (wires and buses) |
| `AssignedInterface`, `AssignedInterfaceSignal`, `LineStyle`, `AreaColor`, `IsSolid`, `Transparent`, `AutoWire` | | | not written by Altium Designer 26 (no `AutoWire`, no line style on wires); meaning not specified |
| `IgnoreOnLoad` | bool | F | continuation chunk of a > 50-vertex wire (§4.3); readers MUST skip it |

### 6.28 `RECORD=28` — Text frame

Owners: sheet, component, template. Key order: `RECORD, [OwnerIndex], [IsNotAccesible], IndexInSheet,
OwnerPartId, [UnionIndex], Location.X, [_Frac], Location.Y, [_Frac], Corner.X, [_Frac], Corner.Y, [_Frac],
[LineWidth], [Color], AreaColor, [TextColor], FontID, [IsSolid], [ShowBorder], [Alignment], [WordWrap], [ClipToRect],
[%UTF8%Text], Text, [TextMargin], TextMargin_Frac, UniqueID`.

| Key | Type | Default | Meaning |
|---|---|---|---|
| `Location`, `Corner` | coord | 0 | lower-left / upper-right |
| `Text` | str | "" | multi-line text: CRLF → `~1`, `|` → `~2`, `~` → `~~`, TAB raw |
| `FontID` | int | — | |
| `TextColor` | colour | 0 | text colour |
| `Color` | colour | 0 | border colour |
| `AreaColor` | colour | 0 | fill (Altium Designer default 16777215 white) |
| `IsSolid` | bool | F | draw fill (`T` for new frames) |
| `ShowBorder` | bool | F | draw border |
| `LineWidth` | enum TSize | 0 | border width |
| `Alignment` | enum THorizontalAlign | 0 | **0 centre (omitted), 1 left, 2 right** (file value = `THorizontalAlign` ordinal); new frames default to 1 (left). Note: the encodings 1 left / 2 centre / 3 right and 0 left / 1 centre MUST NOT be assumed |
| `WordWrap`, `ClipToRect` | bool | F | wrap at frame width; clip |
| `TextMargin` + `TextMargin_Frac` | coord | **5 raw units** | inner margin. The default margin is **5 raw units** (file `TextMargin_Frac=5`); 50 mil → `TextMargin=5`. A margin set to 0 is written without the key and **reloads as 5 raw units**: absent means the default, and a zero margin cannot be stored |
| `Orientation`, `LineStyle`, `Transparent` | | | not part of Altium Designer 26's model: never written, and dropped on load (with no effect on the drawing). They occur only in files written by other programs. A text frame has no stored rotation. Rotating a placed sheet-level text frame turns its rectangle 90° about its centre, stores the turned rectangle's lower-left corner in `Location` and sets `Corner` = `Location` + the **unchanged** width and height; the text stays horizontal (e.g. 50,360–230,440 → 100,310–280,390) |

### 6.29 `RECORD=29` — Junction

Owner: sheet. Key order: `RECORD, IndexInSheet, OwnerPartId, Location.X, [_Frac], Location.Y,
[_Frac], [Size], Color, [Locked], [UniqueID]`.

| Key | Type | Default | Meaning |
|---|---|---|---|
| `Location.X/Y` | coord | 0 | dot centre |
| `Color` | colour | 0 | always 128 in Altium-written files |
| `IndexInSheet` | int | 0 | **−1 for automatic junctions** (Altium-placed); ≥ 0 for user-placed |
| `UniqueID` | str | none | written on locked (manual) junctions (`IndexInSheet=29|…|Locked=T|UniqueID=ABCDEFGH`; Altium Designer 26 adds it to locked junctions of old files); automatic junctions never |
| `Locked` | bool | F | **decides on load whether a junction is manual**: a junction with `Locked=T` is kept as a user junction, with or without `IndexInSheet`. A junction without it is treated as automatic: it is dropped, also when it lies away from any point where wires meet (near-miss points, the middle of a lone wire, empty space) and regardless of `IndexInSheet`, `UniqueID`, colour or `Size`, and automatic junctions are regenerated only where wires meet. In E0 files without `IndexInSheet`, `Locked` is also the way to tell them apart. No automatic junction is generated where a locked one lies (§8.3) |
| `Size` | enum TSize | 0 | dot size (e.g. `Size=2`) |

Automatic junctions are regenerated by Altium Designer on open/save (§8.3); a load and save may therefore add or remove
automatic junctions. User-placed junctions are rare in E3 files. Writers SHOULD write user junctions with
`Locked=T`; automatic ones MAY be omitted.

### 6.30 `RECORD=30` — Image

Owners: template, sheet, component. Key order: `RECORD, [OwnerIndex], [IsNotAccesible], IndexInSheet,
OwnerPartId, Location.X, [_Frac], Location.Y, [_Frac], Corner.X, [_Frac], Corner.Y, [_Frac], [LineWidth],
[Color], [IsSolid], [KeepAspect], [EmbedImage], FileName, UniqueID` (`Orientation` falls between `Corner` and `Color`;
its exact place is not specified).

| Key | Type | Default | Meaning |
|---|---|---|---|
| `Location`, `Corner` | coord | 0 | lower-left / upper-right of the image box |
| `FileName` | str | "" | source path or clipboard pseudo-name; key into `Storage` (§2.5): the Storage entry of an embedded image is named by this path |
| `EmbedImage` | bool | F | bytes stored in `Storage`; F = linked file, no Storage entry; two embedded images of one file share **one** Storage entry |
| `KeepAspect` | bool | F | keep aspect ratio |
| `Orientation` | enum 0–3 | 0 | rotated ×90° (then a `FileName=…|Orientation=N Degrees` Storage entry exists; this naming is unresolved, §11) |
| `IsSolid` | bool | F | draw border, with `LineWidth` and `Color` |
| `LineWidth`, `Color` | | 0 | border |

### 6.31 `RECORD=31` — Sheet (document options)

Object 0 of `FileHeader`; exactly one per file. The record carries no `OwnerIndex`, `IndexInSheet`, `OwnerPartId` or
`UniqueID`.

Key order: `RECORD, FontIdCount, {Size<n>, [Rotation<n>], [Underline<n>], [Italic<n>], [Bold<n>],
[StrikeOut<n>], [%UTF8%FontName<n>], FontName<n>} for n = 1…FontIdCount, UseMBCS, IsBOC, HotSpotGridOn,
HotSpotGridSize, [_Frac], [SheetStyle], SystemFont, [DocumentBorderStyle], [WorkspaceOrientation], [BorderOn],
[TitleBlockOn], SheetNumberSpaceSize, AreaColor, SnapGridOn, SnapGridSize, [_Frac], VisibleGridOn, VisibleGridSize,
[_Frac], CustomX, [_Frac], CustomY, [_Frac], [UseCustomSheet], [ReferenceZonesOn], [CustomXZones], [CustomYZones],
[CustomMarginWidth, _Frac], [ShowTemplateGraphics], [TemplateFileName], [TemplateVaultGUID, TemplateItemGUID,
TemplateRevisionGUID, TemplateVaultHRID, TemplateRevisionHRID], Display_Unit, [ReferenceZoneStyle],
[FileVersionInfo]`. The order of the per-font style keys is given in §6.31.2.

| Key | Type | Default if absent | Meaning |
|---|---|---|---|
| `FontIdCount` | int | — (always) | number of entries in the font table |
| font table keys | | | §6.31.2 |
| `UseMBCS` | bool | T | Altium Designer 26 re-creates `UseMBCS=T` when the key is missing; content is interpreted the same either way |
| `IsBOC` | bool | T | Altium Designer 26 re-creates `IsBOC=T` when the key is missing; positions are unchanged |
| `HotSpotGridOn` | bool | F | electrical grid enabled; normally `T` |
| `HotSpotGridSize` | coord | 0 (new sheet: 4) | electrical grid range. On load, Altium Designer 26 resets a stored **8 or 10** (exactly: whole value, no `_Frac`) to 4 and keeps other values, among them 0 (absent), 0.1, 0.39, 0.4, 1, 1.5748, 1.9685, 2, 2.5, 3, 3.93701, 4, 5, 6, 7, 7.87402, 7.99999, 8.00001, 9, 9.84252, 9.9, 9.99999, 10.00001, 11 to 16, 19.68504, 20, 25, 30, 40, 50, 64, 100, 1000 and −4. The reset does not depend on `SnapGridSize` or `HotSpotGridOn` (`T`, `F`, absent). NOTE: 8 and 10 are probably treated as defaults of older releases. Values in files: 4 (most common), 3, 5, 10, 2, metric values and 19.68504. The handling of values above 10 and below 0.4 in general is unresolved (§11) |
| `SheetStyle` | enum TSheetStyle | 0 = A4 | standard sheet size (§6.31.3). A4 is written by omission; A3 → `1`, ANSI B → `6` |
| `SystemFont` | int | — (always) | font id of the system font (normally 1) |
| `DocumentBorderStyle` | enum | 0 | 0 Standard, 1 ANSI; drawn layouts §6.31.6 |
| `BorderOn` | bool | **F** | draw the sheet border: `T` when on, **absent when off**; an explicit `F` (older files) is equivalent to absent. It switches only the page and inner rectangles; zones and title block are drawn either way (§6.31.6) |
| `TitleBlockOn` | bool | F | title block (style per `DocumentBorderStyle`): `T` when on, absent when off; drawn layouts §6.31.6 |
| `SheetNumberSpaceSize` | int | — (always) | 12 (Altium Designer 26 writes 12 and changes 4 to 12 when upgrading); 4 in eras E0/E1. Meaning not specified (NOTE: probably the width of the sheet-number field) |
| `AreaColor` | colour | — (always) | sheet background; 16317695 (#FFFCF8) in current files, 16777215 in older ones |
| `SnapGridOn`, `SnapGridSize` | bool, coord | F, 0 (new sheet: T, 10) | snap grid. Kept as read on load and save: 0 (absent), 0.5, 200, 1000 |
| `VisibleGridOn`, `VisibleGridSize` | bool, coord | F, 0 (new sheet: T, 10) | visible grid. Kept as read: 0 (absent), 2000 |
| `CustomX`, `CustomY` | coord | — (always) | custom sheet size, written even when unused (current default 1500 × 950; older 1000 × 800) |
| `UseCustomSheet` | bool | F | use `CustomX`/`CustomY`. Example, custom 300 × 200 mm: `UseCustomSheet=T|CustomX=1181|CustomX_Frac=10236|CustomY=787|CustomY_Frac=40157` |
| `CustomXZones`, `CustomYZones` | int | 0 (new sheet: 6, 4) | reference-zone counts for custom sheets, written as set |
| `CustomMarginWidth` | coord | 0 (new sheet: 20) | border band width for custom sheets, written as set |
| `WorkspaceOrientation` | enum TSheetOrientation | 0 | 0 landscape, 1 portrait (A4 portrait → `WorkspaceOrientation=1`) |
| `ReferenceZonesOn` | bool | F | **inverted**: `ReferenceZonesOn=T` means reference zones are **hidden**; absent means zones are shown. With zones hidden the margin is 0: the page rectangle is the border and the title block sits in the page corner |
| `ReferenceZoneStyle` | enum | 0 | 0 Default, 1 ASME (`TSheetReferenceZoneStyle`: `eSheetReferenceZone_Default`, `eSheetReferenceZone_ASME`); `ReferenceZoneStyle=1` written as set |
| `ShowTemplateGraphics` | bool | F | draw template graphics |
| `TemplateFileName` | str | "" | `.SchDot` template path |
| `TemplateVaultGUID`, `TemplateItemGUID`, `TemplateRevisionGUID`, `TemplateVaultHRID`, `TemplateRevisionHRID` | str | "" | managed template |
| `Display_Unit` | enum | — (always) | Altium Designer 26 writes only **0 (imperial) or 1 (metric)**: the imperial units (mil, in, DXP, auto-imperial) are stored as 0, the metric units (mm, cm, m, auto-metric) as 1. Older files hold TUnit ordinals (0 mil, 1 mm, 3 cm, 4 DXP); readers MUST map even values 0/2/4/6 to imperial and odd values 1/3/5/7 to metric. Altium Designer 26 rewrites such a value as 0 or 1 on save |
| `FileVersionInfo` | base64 | none | §6.31.4; Altium Designer 26 always writes the same 3 entries and re-creates the key when it is missing |
| `Color`, `DisplayUnit`, `SheetNumber` | | | not written by Altium Designer; occasionally present in files written by other tools. Readers MAY ignore them |

#### 6.31.2 Font table

* Entries n = 1…`FontIdCount`. Per entry: `Size<n>` (int, point size; always), `FontName<n>` (str, always; can have a
  `%UTF8%FontName<n>` twin), `Rotation<n>` (degrees; 0 omitted; 90, 180, 270, also −1), `Italic<n>`, `Bold<n>`,
  `Underline<n>`, `StrikeOut<n>` (bool, written only when `T`). Altium Designer 26 groups the keys per font in the
  order **`Size, Rotation, Underline, Italic, Bold, StrikeOut, FontName`**. Some files break the grouping (a `FontName<n>` without `Size<n>`): readers MUST read the table by
  key number, not by position.
* Every `FontID`, `TextFontID`, `Name_CustomFontID` and `Designator_CustomFontID` refers to this table. Placing a
  library symbol merges its fonts into the table by value, including fonts used only by hidden texts, plus a rotated
  entry where a rotated copy needs one; the children's font ids are remapped.
* Altium Designer 26 **rebuilds the font table on every save**: entry 1 stays entry 1; the table holds exactly
  the fonts in use (every `FontID`/`TextFontID`/`*_CustomFontID`) plus the `SystemFont` entry, without duplicates; every
  reference is remapped. The **order of entries 2…n is not derived from the file alone**: it follows a font list that
  Altium Designer keeps for the whole session, so the same file saved in another session can number its fonts
  differently. The list grows as files are opened: fonts it does not yet hold are appended in the order of the opened
  file's own font table, fonts it holds keep their place, and a saved file lists its fonts 2…n in list order. Example,
  with fonts not yet in the list: a sheet opened first and saved keeps its own order; a second sheet with the same
  fonts in reverse order is saved in the first sheet's order; the first sheet, reopened and saved, is unchanged.
  Whether fonts of documents reopened at start-up or from preferences
  enter the list is unresolved (§11). Writers cannot reproduce Altium Designer's numbering;
  implementations SHOULD compare fonts by value, not by number.
* A text with `Orientation` 1 or 3 is moved on save to a font entry with `Rotation<n>=90` (created if needed);
  `Orientation` 0/2 use the unrotated font. `Rotation<n>` does not decide the drawn rotation (`Orientation`
  does); texts with `Orientation=3` occur with 0° and with 90° fonts alike. Writers MAY use one 0° font for every text.
* New sheet: `FontIdCount=1|Size1=10|FontName1=Times New Roman`, `SystemFont=1`.
* **`Size<n>` is the font's cell height, not its em**. At 1:1 a size of 10 is a cell 10 units high
  (usWinAscent + usWinDescent of the font's OS/2 table, as GDI sizes a font with a positive `lfHeight`), so the em is
  `Size` / ((usWinAscent + usWinDescent) / unitsPerEm): Times New Roman 10 → em 9.03 units. A renderer that uses `Size`
  as the em draws text about 10 % too large. Vertical justification uses the same cell: the cell's centre for centred
  text and its bottom (baseline − usWinDescent) for bottom-justified text.

#### 6.31.3 Sheet sizes (`SheetStyle`, `TSheetStyle`)

Drawing-area sizes in DXP units, landscape; portrait swaps the size and the zone counts. Zones are given as x × y, the
margin in DXP units. Every size has 4 zones in y.

| Value | Name | Size | Zones / margin |
|---|---|---|---|
| 0 | A4 | 1150 × 760 | 4×4 / 20 |
| 1 | A3 | 1550 × 1110 | 8×4 / 20 |
| 2 | A2 | 2230 × 1570 | 8×4 / 30 |
| 3 | A1 | 3150 × 2230 | 12×4 / 30 |
| 4 | A0 | 4460 × 3150 | 16×4 / 40 |
| 5 | A | 950 × 750 | 4×4 / 20 |
| 6 | B | 1500 × 950 | 6×4 / 20 |
| 7 | C | 2000 × 1500 | 6×4 / 30 |
| 8 | D | 3200 × 2000 | 8×4 / 30 |
| 9 | E | 4200 × 3200 | 16×4 / 40 |
| 10 | Letter | 1100 × 850 | 4×4 / 20 |
| 11 | Legal | 1400 × 850 | 4×4 / 20 |
| 12 | Tabloid | 1700 × 1100 | 6×4 / 20 |
| 13 | OrCAD A | 990 × 790 | 4×4 / 20 |
| 14 | OrCAD B | 1540 × 990 | 6×4 / 20 |
| 15 | OrCAD C | 2060 × 1560 | 6×4 / 30 |
| 16 | OrCAD D | 3260 × 2060 | 8×4 / 30 |
| 17 | OrCAD E | 4280 × 3280 | 16×4 / 40 |

Custom sheet: `UseCustomSheet=T`, size `CustomX × CustomY`, zones `CustomXZones × CustomYZones`, band
`CustomMarginWidth`.

#### 6.31.4 `FileVersionInfo`

Base64 of a **gzip** member (header `1F 8B 08 00 00000000 00 0A` in files of `MinorVersion` 9–13, `… 04 00` in files of
`MinorVersion` 3–9, §1.4; NOTE: probably written by Altium Designer 24–26 and 21–23 respectively). Plain text: entries separated by `~~`, each `Key=Value|…`:

| Guid | MinorVersion | ReleaseVersion | Message (shown by older Altium Designer versions) |
|---|---|---|---|
| 8eacd639-b9a5-4ba5-b569-98c751e249bc | 3 | 21.9.0 | Internal Pull Up/Down resistor in components are not supported in this version. |
| 6d666af1-a54d-421c-b54d-a686006b24a6 | 1 | 21.9.0 | Custom names for multifunctional pins are not supported in this version. |
| 89808370-8831-11ec-a8a3-0242ac120002 | 4 | 22.3.0 | Custom diff pair suffixes are not supported in this version. |

Entry keys: `Guid`, `DocumentType` (=0; present from header MinorVersion 9), `MinorVersion`, `ReleaseVersion`,
`CompatibilityType` (=0), `Message`. Older files hold one, two or all three entries. **Altium Designer 26 always
writes the same three entries**, each with `DocumentType=0`, whatever the sheet contains (including sheets that use
internal pull-up/pull-down pin symbols), and re-creates the key when it is missing.

The key is **optional**: Altium Designer opens a sheet without it and adds it on save. Writers MAY copy the
value of an Altium-written sheet.

#### 6.31.5 New-sheet record

```
|RECORD=31|FontIdCount=1|Size1=10|FontName1=Times New Roman|UseMBCS=T|IsBOC=T|HotSpotGridOn=T|HotSpotGridSize=4
|SystemFont=1|BorderOn=T|TitleBlockOn=T|SheetNumberSpaceSize=12|AreaColor=16317695|SnapGridOn=T|SnapGridSize=10
|VisibleGridOn=T|VisibleGridSize=10|CustomX=1500|CustomY=950|CustomXZones=6|CustomYZones=4|CustomMarginWidth=20
|Display_Unit=0|FileVersionInfo=H4sIAAAAAAAACp3P…
```

`SheetStyle` is omitted (A4). Altium Designer 26 loads this record and keeps it on save, apart from the font-table
rebuild of §6.31.2.

#### 6.31.6 Drawn frame and title blocks

All frame lines use the smallest line width (about 0.17 units, 1.7 mil) and the system font (`SystemFont`). W × H is
the sheet size, m the margin (§6.31.3, or `CustomMarginWidth`; 0 when zones are hidden).

* **Rectangles** (`BorderOn=T` only): the page 0…W × 0…H, and the inner rectangle at m (none when m = 0).
* **Zones** (unless `ReferenceZonesOn=T`): the zones divide the **whole sheet**, not the inner rectangle: x dividers at
  W·i/nx, y dividers at H·j/ny, each drawn as a tick across the margin band on both sides. Numbers 1…nx run left to
  right in the top and bottom bands, letters A… from the top in the left and right bands, each centred in its zone's
  band.
* **Standard title block** (`DocumentBorderStyle` 0): 350 × 80 in the bottom-right corner of the inner rectangle (x1 =
  W − m, y0 = m, x0 = x1 − 350). Rows from the bottom: 10 (File / Drawn By), 10 (Date / Sheet), 30 (Size / Number /
  Revision), 30 (Title). Vertical lines: x0 + 50 and x0 + 250 in the 30-unit row, x0 + 200 in the two 10-unit rows. Only
  its top and left edges are its own lines; the inner rectangle closes it, so with `BorderOn` off it is open at the right
  and bottom.
* **Its texts** (bottom-justified on the GDI cell, §6.31.2; every height below is the **bottom** of the text's cell):
  labels 5 units right of their column's left line, each at the top of its row — "Title" at y0 + 70 (its cell
  reaching the block's top edge, y0 + 80), "Size", "Number" and "Revision" at y0 + 40 (cell top on the row line
  y0 + 50), "Date:" and "Sheet" at y0 + 10, "File:" and "Drawn By:" at y0. Values: the size name at (x0 + 10,
  y0 + 25); the date and the file at x0 + 50, at the same height as their row's label. Altium Designer writes the date as
  month/day/year regardless of the system's regional date order, shortens a long path to
  `<drive>:\<first folder>\..\<name>.SchDoc` and leaves the sheet numbers blank ("Sheet   of")
  unless a project numbers the sheets. The size field shows the `SheetStyle` name even on a custom sheet (a custom
  sheet with `SheetStyle` absent shows "A4"). The positions of the title, number, revision and drawn-by values are
  unresolved (§11).
* **ANSI title block** (`DocumentBorderStyle=1`; layout specified for A4, other sizes unresolved, §11): 625 × 175 in
  the same corner. With x1 and y0 as above, lines: top edge y0 + 175 from x1 − 625 to x1; left edge x1 − 625; a
  full-height line at x1 − 425; horizontal lines from x1 − 425 to x1 at y0 + 25, y0 + 63 and y0 + 125; between
  y0 + 25 and y0 + 63 vertical lines at x1 − 387, x1 − 276 and x1 − 36; between y0 and y0 + 25 at x1 − 325 and
  x1 − 175. Texts (5 units right of their line, cell bottom at the given height): "Size", "FCSM No.", "DWG No.", "Rev"
  at y0 + 53 in the four cells of the y0 + 25…63 row; the size name at y0 + 40; "Scale" and "Sheet" at y0 + 15 in the
  bottom row. The two upper cells and the left box carry no text.

### 6.32 / 6.33 `RECORD=32` Sheet name, `RECORD=33` Sheet file name

Owner: a `15`. Label-like. Key order: `RECORD, OwnerIndex, IndexInSheet(-1), OwnerPartId(-1), Location.X,
[_Frac], Location.Y, [_Frac], [Orientation], [Justification], Color, FontID, [IsHidden], Text, [IsMirrored],
UniqueID` (`IsHidden` before `Text`).

| Key | Meaning |
|---|---|
| 32 `Text` | sheet symbol designator (instance name, e.g. `U_child1`, `CH1`; room/channel names) |
| 33 `Text` | child document file name, relative to the project, normally without a directory (`.SchDoc`, `.OpenBus`, `.vhd`, `.vhdl`, or no extension) |
| `Location` | free; Altium Designer places the file name at the symbol's top-left corner and the name 100 mil (10 units) above it |
| `Color` | default 8388608 |
| others | as label §6.4 |

Whether Altium Designer depends on the `IndexInSheet=-1` marker of records 32 and 33 on load is unresolved (§11);
writers SHOULD write it as specified.

### 6.34 `RECORD=34` — Designator

Owner: a `1`; exactly one per component, always the third-from-last direct child. Key order: `RECORD,
OwnerIndex, IndexInSheet(-1), OwnerPartId(-1), Location.X, [_Frac], Location.Y, [_Frac], [Orientation],
[Justification], Color, FontID, [IsHidden], Text, Name, ReadOnlyState, UniqueID, [NotAllowLibrarySynchronize],
[IsMirrored], [OverrideNotAutoPosition]` (`NotAllowLibrarySynchronize` directly after `UniqueID`; its position
relative to `IsMirrored` is not specified).

| Key | Value / default | Meaning |
|---|---|---|
| `Name` | `Designator` | always |
| `Text` | `U1`; `U?` when unannotated | **no part suffix** for multi-part parts; the displayed suffix (A, B… or numeric, per project option) derives from `CurrentPartId` |
| `IndexInSheet` | −1 | |
| `OwnerPartId` | −1 (occasional library-derived records carry a part id; the designator is shown for every part) | |
| `ReadOnlyState` | 1 (name read-only); 3 rare | |
| `IsHidden` | F | hidden designator |
| `OverrideNotAutoPosition` | F | the user moved the designator (its equivalent of `NotAutoPosition`), written last. Altium Designer writes `OverrideNotAutoPosition=T` when the designator is moved |
| `NotAllowLibrarySynchronize` | F | excluded from update-from-library (§6.41); rare; written `T` (§6.41) |
| `Color` | 8388608 | |
| `Orientation`, `Justification`, `IsMirrored`, `Location`, `FontID` | | as §6.0; auto-positioned, see §7.5 |

Whether Altium Designer depends on the `IndexInSheet=-1` marker on load is unresolved (§11); writers SHOULD write it.

### 6.37 `RECORD=37` — Bus entry

Owner: sheet. Key order: `RECORD, IndexInSheet, OwnerPartId, UniqueID, Location.X, Location.Y, Corner.X,
Corner.Y, LineWidth, Color` (`UniqueID` early).

| Key | Meaning |
|---|---|
| `Location`, `Corner` | the two ends, usually ±10 units in x and y (45°). One end lies on a bus, the other on a wire vertex, in **either order** (both orders are common). Altium Designer 26 stores the ends as drawn |
| `LineWidth` | 1 (occasionally 2) |
| `Color` | 8388608 |

### 6.39 `RECORD=39` — Template

Owner: sheet. Normally object 1. No `UniqueID`; `IndexInSheet` rarely written. Key order: `RECORD, IsNotAccesible,
[IndexInSheet], OwnerPartId, FileName`.

| Key | Meaning |
|---|---|
| `IsNotAccesible` | always `T` |
| `OwnerPartId` | −1 |
| `FileName` | `.SchDot` path the graphics came from |

Template graphics are ordinary records owned by the 39 (`OwnerIndex` = its index, usually 1): labels 4 (mostly with
special strings `=SheetNumber`, `=CurrentDate`, `=DocumentName`…), 6, 10, 13, 14, 27 (wires), 28, 30 and, rarely, 45.
They carry `OwnerPartId=-1`, normally **no** `IsNotAccesible`, their own `IndexInSheet` and `UniqueID`, and normally
follow the 39 contiguously. The sheet record carries `TemplateFileName`, `ShowTemplateGraphics=T` and the vault keys.
Altium Designer 26 writes the 39 and its children **directly after the sheet record** (moving them there when they are
stored later); the 39 holds top-level slot 0 without writing `IndexInSheet` (§5.3).

### 6.41 `RECORD=41` — Parameter

Owners: sheet (document parameters), component (1), pin (2), sheet symbol (15), port (18), parameter set (43),
probe (210), implementation parameters (48).

Key order: `RECORD, [OwnerIndex], [IndexInSheet], OwnerPartId, [OwnerPartDisplayMode],
[GraphicallyLocked], Location.X, [_Frac], Location.Y, [_Frac], [Orientation], [Justification], [Color], FontID,
[IsHidden], [%UTF8%Text], [Text], [ParamType], [%UTF8%Name], Name, [ShowName], [ReadOnlyState], UniqueID,
[%UTF8%Description, Description], [NotAllowLibrarySynchronize], [NotAllowDatabaseSynchronize], [NotAutoPosition],
[IsMirrored], [TextHorzAnchor], [TextVertAnchor]` (`ParamType` after `Text`, `ShowName` after `Name`;
`Description`, `NotAllowLibrarySynchronize` → `NotAllowDatabaseSynchronize`, `NotAutoPosition`, `IsMirrored` and the
anchors all after `UniqueID`. The relative order of `Description` and the `NotAllow…` keys, and of `NotAutoPosition`
and `IsMirrored`, is not specified).

| Key | Type | Default | Meaning |
|---|---|---|---|
| `Name` | str | — | parameter name. Reserved: `Comment` (component comment), `PinUniqueId`, `HiddenNetName`; `Designator` exists only as RECORD=34 |
| `Text` | str | "" (omitted) | value. `*` = not set (sheet parameters). A value starting with `=` is an **indirection**: `=Value` shows the value of the owner's parameter `Value` (case-insensitive), `="Part Number"` quotes a name with spaces, and expressions such as `=Resistance+' '+Tolerance` concatenate (`+`, `'…'` literals). Indirection is common (e.g. Comment `=Value`) |
| `IsHidden` | bool | F | hidden (most component parameters are hidden) |
| `ShowName` | bool | F | display "Name: value" (`ShowName=T`) |
| `ReadOnlyState` | enum | 0 | `TParameter_ReadOnlyState`: 0 none, 1 name, 2 value, 3 name and value (written as set) |
| `ParamType` | enum | 0 | `TParameterType`: 0 string (omitted), 1 boolean, 2 integer, 3 float (written as set) |
| `Location.X/Y` | coord | 0 | text anchor (sheet space) |
| `Orientation`, `Justification`, `IsMirrored` | | 0 | §6.0; mirroring normally follows the component |
| `FontID` | int | — | |
| `Color` | colour | 0 | default 8388608. Sheet parameters written without `Color` stay without it; Altium Designer gives regenerated `PinUniqueId` parameters `Color=8388608` |
| `NotAutoPosition` | bool | F | the user placed the text; written when the Comment or parameter is moved. Altium Designer does not re-place such a text |
| `NotAllowLibrarySynchronize`, `NotAllowDatabaseSynchronize` | bool | F | excluded from update-from-library / database. Written only as `T`, after `UniqueID`, the library flag first. They occur on component parameters, probe parameters, parameter-set parameters, designators (§6.34) and, rarely, sheet parameters |
| `Description` | str | "" | parameter description (DbLib) |
| `OwnerPartId` | int | | −1 for sheet-, pin- and designator-level parameters; library parameters keep the library part id (normally −1, in some components 1 or another part, §5.4) |
| `IndexInSheet` | int | 0 | child ordinal (§5.3); `-1` for the component `Comment` (almost always) |
| `TextHorzAnchor`, `TextVertAnchor` | enum | 0 | text anchors (TTextHorzAnchor/TTextVertAnchor: 0 None, 1 Both, 2 Left/Top, 3 Right/Bottom). **Written by Altium Designer 26** after `UniqueID` (`…|Name=…|UniqueID=…|TextHorzAnchor=2|TextVertAnchor=3`); absent from older files |
| `IsImageParameter`, `IsConfigurable`, `IsRule`, `IsSystemParameter`, `PhysicalDesignator`, `VariantOption`, `AreaColor` | | | do not occur in Altium-written files; meaning not specified |

#### 6.41.1 Component parameters

* `Comment` is a 41 with `Name=Comment`, always the second-from-last direct child, `IndexInSheet=-1`, visible by
  default.
* Any other name is allowed (`Value`, `Manufacturer`, `Supplier 1`, `ComponentLink1URL`, `HelpURL`, …).
* A parameter named `Description` (any case), on a component or a sheet symbol: **Altium Designer 26 drops it on
  load**. It does **not** copy the text to `ComponentDescription`, which stays unchanged. A file Altium
  Designer writes may still contain such parameters if they were created in the same session; they are dropped at
  the next load. Older files often contain them. Writers MUST put the description in `ComponentDescription` and MUST
  NOT write a `Description` parameter.
* Auto-positioned visible parameters: §7.5.

#### 6.41.2 Pin parameters

| Name | Content |
|---|---|
| `PinUniqueId` | hidden, `OwnerPartId=-1`, `IndexInSheet` by the slot model (none when it is the pin's first child, `1` after a `HiddenNetName`), Location = pin location, `FontID=1`, `Color=8388608`, `Text` = pin UniqueID. Present on every pin in every era (in E0/E1 the pin itself has no UniqueID). Its own `UniqueID` is renewed at every save (§5.6). Whether Altium Designer accepts a pin without it is unresolved (§11) |
| other names | `PinNumberDisplay`, `Bank` (E3), `Value`, `Pin Visibility`, `SI_INPUT_MODEL`/`SI_OUTPUT_MODEL`, `PINTYPE`, `PIN_ID_$$`, `Pin Number`, `GENERATED_NET_NAME`, `PULL_UP`, `Order` — readers MUST keep any name |
| `HiddenNetName` | net a hidden power pin connects to (`Text=VCC`) |
| `PinNumberDisplay`, `SI_INPUT_MODEL`, `SI_OUTPUT_MODEL`, `GENERATED_NET_NAME`, `PULL_UP`, `Order` | E0/E1 only |

#### 6.41.3 Sheet (document) parameters

A new Altium Designer 26 sheet has these 27, in this order, each with `OwnerPartId=-1`, `FontID=1`, `IsHidden=T`,
`Text=*`, `ReadOnlyState=1`, `Color=8388608`, and `IndexInSheet` 0…26 when they come first (some E1/E2 files
write them with `IndexInSheet=-1`):

`CurrentTime, CurrentDate, Time, Date, DocumentFullPathAndName, DocumentName, ModifiedDate, ApprovedBy, CheckedBy,
Author, CompanyName, DrawnBy, Engineer, Organization, Address1, Address2, Address3, Address4, Title, DocumentNumber,
Revision, SheetNumber, SheetTotal, Rule, ImagePath, ProjectName, Application_BuildNumber`

Older files have 25 (no `ProjectName`, `Application_BuildNumber`) or 26. Other names that occur:
`ConfigurationParameters`, `ConfiguratorName`, `IsUserConfigurable`, `VersionControl_RevNumber`,
`VersionControl_ProjFolderRevNumber`, `SPICEModelCache<UID>`, and user parameters.

Altium Designer 26 behaviour:

* It **keeps `Text=*`** of `SheetNumber`/`SheetTotal` on load and save.
* It **appends** `ProjectName` and `Application_BuildNumber` (`Text=*`) to files lacking them.
* It gives sheet parameters written with `IndexInSheet=-1` their ordinal (§5.3).
* The standard title block shows Title/Revision only through special strings (`=Title`).

Whether Altium Designer opens a sheet without these parameters is unresolved (§11).

### 6.43 `RECORD=43` — Parameter set (directive)

Owner: sheet. A directive flag attaching its child parameters to the wire, bus or blanket at its hot spot
(differential pair, net class, PCB rule). There is **no separate differential-pair record**: a differential-pair
directive is a 43 with a child `41 DifferentialPair=True`.

Key order: `RECORD, IndexInSheet, OwnerPartId, Location.X, [_Frac], Location.Y, [_Frac], Color,
[Orientation], Name, [Style], UniqueID`.

| Key | Type | Default | Meaning |
|---|---|---|---|
| `Location.X/Y` | coord | 0 | hot spot (flag-pole foot): normally on a wire, otherwise on a blanket edge or a bus; occasionally on nothing |
| `Orientation` | enum 0–3 | 0 | flag orientation (`TRotationBy90`, A.3) |
| `Style` | enum | 0 | 0 Large, 1 Tiny (`Style=1`) |
| `Color` | colour | 0 | default 255 |
| `Name` | str | "" | displayed name (`DIFFPAIR`, `PWR`, `50_Ohms`) |
| `AreaColor`, `ShowHiddenFields`, `BorderWidth`, `IsSolid` | | | not part of Altium Designer 26's model: dropped on load and not written back. Writers SHOULD NOT write them |

Child 41 names: `DifferentialPair`=`True`, `ClassName` (net class), `DifferentialPairClassName`, `Rule` (encoded PCB
rule, e.g. `UNIONINDEX{}0[]RULEKIND{}Width…` or a `KEY=VALUE` list joined by 0x8E/`¦`), `Impedance`, user names;
usually `IsHidden=T`.

### 6.44 `RECORD=44` — Implementation list

Only `RECORD=44|OwnerIndex=<component>`; exactly one per component, also when the component has no models; the last
direct child of the component.

### 6.45 `RECORD=45` — Implementation (model link)

Owner: the 44. 0…n per component (most components have one). Children: one `46`, one `48`.

Key order: `RECORD, OwnerIndex, IndexInSheet(-1), [%UTF8%Description, Description],
[UseComponentLibrary], ModelName, ModelType, [DatafileCount], [ModelVaultGUID, ModelItemGUID, ModelRevisionGUID],
{[ModelDatafile<i>], ModelDatafileEntity<i>, ModelDatafileKind<i>} i = 0…DatafileCount−1, [IsCurrent],
[DatalinksLocked], [DatabaseDatalinksLocked], [IntegratedModel], [DatabaseModel], UniqueID`.

| Key | Type | Default | Meaning |
|---|---|---|---|
| `ModelName` | str | — | model name (footprint name for PCBLIB) |
| `ModelType` | str | — | `PCBLIB` (footprint; `PCBLib` in old files), `SIM`, `SI`, `PCB3DLib`, `VHDL`, `VHDMDL`, `SIMPLIS`, `PCADLib`, `IBIS`, or empty; SIM source sub-types `DC Source`, `Pulse`, `Sinusoidal`. Readers MUST compare case-insensitively |
| `Description` | str | "" | model description; Altium Designer drops it when empty |
| `DatafileCount` | int | 0 | number of datafile triples |
| `ModelDatafile<i>` | str | "" | explicit library file path (e.g. `<folder>\<name>.PcbLib`; kept by Altium Designer) |
| `ModelDatafileEntity<i>` | str | "" | entity in that file (for footprints almost always = `ModelName`) |
| `ModelDatafileKind<i>` | str | "" | `PCBLib`, `PCB3DLib`, `PCADLib`, `CKT`/`MDL` or `ckt`/`mdl` (SIM), `ibs`, `SIM`, `PCBLIB`, `VHDMDL`, `UNKNOWN.`; models added in Altium Designer 26 get `PCBLIB` / `SIM`. Readers MUST compare case-insensitively |
| `IsCurrent` | bool | F | the current model **of its ModelType**. A file written by Altium Designer can hold two current models of one type; **on load Altium Designer 26 keeps `IsCurrent=T` only on the first model of each type** |
| `UseComponentLibrary` | bool | F | search the component's own library (written for a vault model) |
| `DatalinksLocked`, `DatabaseDatalinksLocked` | bool | F | links locked against library / database update |
| `IntegratedModel`, `DatabaseModel` | bool | F | model came from an IntLib / DbLib (older versions) |
| `ModelVaultGUID`, `ModelItemGUID`, `ModelRevisionGUID` | GUID | "" | managed model. Written without `DatafileCount`/datafile keys when placed; at the next load Altium Designer 26 adds `DatafileCount=1|ModelDatafileEntity0=<ModelName>|ModelDatafileKind0=PCBLib` |
| `UniqueID` | str | — | |

### 6.46 `RECORD=46` — Map-definer list

Only `RECORD=46|OwnerIndex=<45>`; exactly one per 45. Some E0 records also carry `UniqueID`; Altium Designer
26 drops it.

### 6.47 `RECORD=47` — Map definer (pin ↔ pad mapping)

Owner: the 46; absent in almost all implementations (identity mapping). Key order: `RECORD, OwnerIndex,
[IndexInSheet], [DesIntf], DesImpCount, DesImp0 …`. `IndexInSheet` numbers the 47s under their 46 (first omitted,
then 1, 2 …).

| Key | Meaning |
|---|---|
| `DesIntf` | symbol pin designator |
| `DesImpCount` | number of pad designators |
| `DesImp<i>` | pad designator(s) (`null` = unmapped). Altium Designer 26 writes one 47 per **non-identity** pin only: the map (1:3),(2:4),(3:3)… gives two records, `DesIntf=1|DesImpCount=1|DesImp0=3` and `DesIntf=2|…|DesImp0=4` |

NOTE: The scripting interface has a read-only property `IsTrivial` (true when only one mapping is possible, e.g. one
pin and one pad). Altium Designer 26 does not store it, and no file has been seen with it.

Example: `|RECORD=47|OwnerIndex=208|DesIntf=1|DesImpCount=1|DesImp0=3` (pin 1 → pad 3). Records with only
`OwnerIndex`, or with `DesImpCount=1|DesImp0=null`, also occur.

### 6.48 `RECORD=48` — Implementation parameters

As a child of a 45: only `RECORD=48|OwnerIndex=<45>`. This record is the parameter-list object (object kind
`eParameterList`, Appendix A.17); a free-standing parameter-list object is written as
`RECORD=48|IndexInSheet=n|OwnerPartId=-1`. Creating an implementation writes records 45, 46 and 48, the last
two owned by the 45.

Owns the 41 parameters of the model (SIM: `Spice Prefix`, `Netlist`, `Kind`, `SubKind`, `Initial Voltage`…;
PCB3DLib: `Available Preview Images`…). In `Netlist` templates `|` is 0x8E
(`?"INITIAL VOLTAGE"ŽIC=@"INITIAL VOLTAGE"Ž`).

### 6.209 `RECORD=209` — Note

Owner: sheet only. Stream `FileHeader`. A text frame with a folded corner, an author and a collapsed state. In SchDoc
files 209 is always the Note; it is not a component child.

Key order: `RECORD, IndexInSheet, OwnerPartId, Location.X, [_Frac], Location.Y, [_Frac], Corner.X, [_Frac],
Corner.Y, [_Frac], [LineWidth], [Color], AreaColor, [TextColor], FontID, IsSolid, ShowBorder, Alignment, WordWrap,
ClipToRect, [%UTF8%Text], Text, TextMargin, [Collapsed], Author, UniqueID`.

| Key | Type | Default | Meaning |
|---|---|---|---|
| text-frame keys | | | as §6.28 |
| `IsSolid`, `ShowBorder` | bool | — | always written `T` |
| `Alignment` | enum | 0 | always 1 (left) |
| `TextMargin` | coord | 5 | notes write whole units: always `TextMargin=5` (50 mil); Altium Designer 26 adds it to E0 notes lacking it |
| `LineWidth` | enum TSize | 0 | border width: written when set (`LineWidth=2`) but **dropped by Altium Designer 26 on load**: not persistent |
| `Collapsed` | bool | F | note folded to its icon: `Collapsed=T`, written after `TextMargin`, before `Author` |
| `Author` | str | "" | author (`Author=Bob`) |
| `AreaColor` | colour | 0 | Altium Designer default 9895935 (#FFFF96 pale yellow); border and text colours default 0 |

### 6.210 `RECORD=210` — Probe (instrument probe)

Rare; occurs only in era E0 files. Keys (upper-case spelling): `OWNERPARTID=-1`, `LOCATION.X/Y`, `COLOR=255`, `NAME` (e.g.
`<name>`, `Instrument Probe`), `INDEXINSHEET`. Owns 41 parameters `InstrumentProbe` (`Text` = probed net) and a
hidden `ProbeValueDisplay`. The probe is a subclass of the parameter set. Altium Designer 26 writes
this record for a new probe object (Appendix A.17). Readers SHOULD treat it like a parameter set (§6.43); writers SHOULD NOT
write it.

### 6.211 `RECORD=211` — Compile mask

Owner: sheet. Stream **`FileHeader`** (all eras, also in Altium Designer 26). A rectangle that excludes the
objects inside it from compilation.

Key order: `RECORD, IndexInSheet, OwnerPartId, UniqueID, Location.X, Location.Y, Corner.X, Corner.Y, Color,
AreaColor, [Collapsed], [LineWidth]` (`UniqueID` early).

| Key | Meaning |
|---|---|
| `Location`, `Corner` | box (lower-left / upper-right) |
| `Color` | always 128 |
| `AreaColor` | always 16448250 |
| `Collapsed` | collapsed (`Collapsed=T`) |
| `LineWidth` | border (`LineWidth=2`) |

Semantics: objects lying **entirely inside** the box are excluded from the netlist, not objects that merely
have a hot spot inside it. A label is excluded only when its whole text box is inside; a wire only when the whole wire
is inside (its labels then leave the netlist with it); a mask over part of a wire removes nothing. A mask with `Collapsed=T`
excludes nothing that the same mask uncollapsed excludes; whether collapsing always disables exclusion is
unresolved (§8.8, §11).

### 6.215 `RECORD=215` — Harness connector (Additional)

Owner: sheet (no `OwnerIndex`), top-level `IndexInSheet`. Children in the `Additional` stream, directly after it: its
`216` entries, then exactly one `217` type label, all with `OwnerIndexAdditionalList=T` and `OwnerIndex` = the
connector's `Additional` index.

Key order: `RECORD, IndexInSheet, OwnerPartId, Location.X, [_Frac], Location.Y, [_Frac], XSize, [_Frac],
YSize, [_Frac], LineWidth, Color, AreaColor, PrimaryConnectionPosition, [_Frac], [HarnessConnectorSide], UniqueID`.

| Key | Type | Default | Meaning |
|---|---|---|---|
| `Location.X/Y` | coord | 0 | **top-left** corner |
| `XSize`, `YSize` | coord | 0 | width to the right, height **downwards** |
| `HarnessConnectorSide` | enum | 0 | side where the bundle attaches: 0 Left (key omitted), 1 Right, 2 Top, 3 Bottom. Sides 0 and 1 are equally common, 2 is rare and 3 rarer still. A signal harness attached to a connector has a vertex on the bundle point of §8.1 for the connector's side, never on the point of another side. In the user interface the connector's Rotation sets the side: 0° → 1, 90° → 2, 180° → 0, 270° → 3 (sides turn counter-clockwise); `Location`, `XSize`/`YSize`, `PrimaryConnectionPosition` and the entries' `DistanceFromTop` stay as they were |
| `PrimaryConnectionPosition` | coord (**DXP units**, unlike `DistanceFromTop`) | 0 | offset of the bundle point from the top (sides 0/1) or left (2/3): 100 mil → `PrimaryConnectionPosition=10` |
| `LineWidth` | enum TSize | 0 | normally 1 (Small) |
| `Color` / `AreaColor` | colour | 0 | defaults 13213327 / 16511725 |

### 6.216 `RECORD=216` — Harness entry (Additional)

Owner: a 215 via `OwnerIndexAdditionalList=T`. Same layout as a sheet entry without `IOType`/`Style`/`ArrowKind`.
Key order: `RECORD, OwnerIndex, OwnerIndexAdditionalList, IndexInSheet, OwnerPartId, [Side],
DistanceFromTop, [DistanceFromTop_Frac1], Color, AreaColor, TextColor, TextFontID, TextStyle, Name, [HarnessType],
UniqueID`.

| Key | Meaning |
|---|---|
| `Side` | `TLeftRightSide`; entries sit on the side **opposite** the bundle (entry 0 ↔ connector 1, 1 ↔ 0, 2 ↔ 3, 3 ↔ 2): entries of side-1 connectors omit `Side` (0), entries of side-0 connectors have `Side=1`, entries of side-2 connectors have `Side=3`, entries of a side-3 connector have `Side=2` |
| `DistanceFromTop` (+`_Frac1`) | 100-mil steps (§4.2) from the connector's top (sides 0/1) or left (sides 2/3; the entries of side-2 connectors lie within `XSize`) |
| `Name` | member name |
| `HarnessType` | nested harness (rare) |
| `TextStyle` | `Full`/`Prefix`, always written |
| `Color` / `AreaColor` / `TextColor` | defaults 7354880 / 8454143 / — |
| `IndexInSheet` | ordinal within the connector |

### 6.217 `RECORD=217` — Harness type label (Additional)

Owner: a 215 via `OwnerIndexAdditionalList=T`. Every connector has **exactly one** harness-type object marked
`IndexInSheet=-1`, holding the harness type. A second 217 under one connector, stored as an ordinary child with an
ordinal (e.g. `IndexInSheet=3` after three entries), occurs only in sheets built through the scripting interface: a
harness-type object created separately and added to a connector is stored beside the connector's own −1 object, which
then keeps `Text=*`. Sheets edited in the user interface never have it: each connector has exactly one 217, always −1.
Writers MUST **keep the marker as read**: when two 217s under one connector both carry −1, Altium Designer 26 keeps
only the last one on load and the other's text is lost. Altium Designer 26 does not draw an ordinal 217, does not show
it (the −1 object's text is the one shown, with a visibility switch), and does not write it back: after a save only
the −1 object remains under each connector.

Key order: `RECORD, OwnerIndex, OwnerIndexAdditionalList, IndexInSheet, OwnerPartId, Location.X, [_Frac],
Location.Y, [_Frac], [Orientation], [Justification], Color, FontID, [IsHidden], Text, [IsMirrored],
[NotAutoPosition], [TextHorzAnchor], [TextVertAnchor], UniqueID`.

| Key | Meaning |
|---|---|
| `Text` | harness type name (= `HarnessType` of the ports/entries the bundle reaches; `*` = none) |
| `NotAutoPosition` | `T` ⇒ the stored location is used (Altium Designer writes `T` when the label is moved); otherwise Altium Designer re-places the label next to the connector |
| label keys | as §6.4; `Color` 8388608 |

### 6.218 `RECORD=218` — Signal harness (Additional)

Owner: sheet; top-level `IndexInSheet`. Wire-like. Key order: `RECORD, IndexInSheet, OwnerPartId, LineWidth,
Color, [UnderlineColor], LocationCount, X1, [_Frac], Y1, [_Frac] …, UniqueID, [AssignedInterface],
[AssignedInterfaceSignal]`.

| Key | Meaning |
|---|---|
| `LocationCount`, `Xn/Yn` | vertices |
| `LineWidth` | normally 2 (Medium) |
| `Color` | 15187117 |
| `UnderlineColor`, `AssignedInterface`, `AssignedInterfaceSignal` | not written by Altium Designer; meaning not specified |

### 6.220–6.223 Code symbol records (Additional; FPGA era)

C-code / high-level-code symbols, occurring only in era E0 files. Owned children via `OwnerIndexAdditionalList`.

| RECORD | Object | Keys |
|---|---|---|
| 220 | code symbol (like a sheet symbol) | `Location`, `XSize`, `YSize`, colours, `SymbolType`, `ExportedRoutineCount`, `RoutineName<n>`, `ParameterCount<n>`, `DataIdentifier<r>_<p>`, `DataType<r>_<p>`, `DataWidth<r>_<p>`, `Role<r>_<p>`, `InterfaceMode<n>`, `AddressWidth<n>`, `MAU<n>`, `NoWait<n>`, `IsLinked<n>`, `InternalMemoryCount/Size`, `ExternalMemoryCount`, `ExternalMemory_{Name,AddressWidth,DataWidth,DeviceType,Interface,IsReserved,MAU,Scope}<n>`, `JTAGBufferDepth/Width`, `JTAGDebugInterface`, `EnableResetLogic`, `RegisterOutputs`, `ReserveAddressZero`, `ResetUninitializedVariables`, `StartOnRisingEdge`, `ToolchainC_Misc`, `AdditionalFileCount`, `AdditionalFile<n>`, `IsSolid`, `Scope<n>`, `DataWidth<n>`, `ExternalMemory_Offset<n>` |
| 221 | code entry | sheet-entry keys incl. `IOType`, `Style`, `ArrowKind` (e.g. `Arrow Tail`), plus `DataIdentifier`, `DataType`, `DataWidth`, `EntryType`, `ParentRoutine` |
| 222 | code symbol name label | label keys, `IndexInSheet=-1` |
| 223 | code symbol file-name label | label keys, `IndexInSheet=-1` |

Readers SHOULD keep these records opaque; writers MUST NOT write them. **Altium Designer 26 discards every
220–223 record on load**. In files containing them it also loses every harness entry 216 and resets the
harness type labels and port `HarnessType` to `*` (NOTE: probably because the `Additional` `OwnerIndex` values no
longer resolve once the code records are gone; the mechanism is unresolved, §11). A converter SHOULD drop 220–223 itself
and renumber the `Additional` owner indices.

### 6.225 `RECORD=225` — Blanket (Additional)

Owner: sheet; top-level `IndexInSheet`; stream `Additional`, **never `FileHeader`** in binary files. A
polygonal area: the parameter set whose hot spot lies on its edge applies to every net it covers. The link between a
blanket and its parameter set is geometric only; there is no owner link.

Key order: `RECORD, IndexInSheet, OwnerPartId, Location.X, [_Frac], Location.Y, [_Frac], Corner.X, [_Frac],
Corner.Y, [_Frac], [LineWidth], Color, AreaColor, [Collapsed], [LineStyle], LocationCount, X1, [_Frac], Y1, [_Frac] …,
LineStyleExt, UniqueID`.

| Key | Type | Default | Meaning |
|---|---|---|---|
| `Location`, `Corner` | coord | 0 | bounding box of the vertices |
| `LocationCount`, `Xn/Yn` | | | outline (normally 4 vertices; up to 20 occur) |
| `Color` | colour | 0 | 255 |
| `AreaColor` | colour | 0 | always 16777215 |
| `LineStyle`, `LineStyleExt` | enum | 0 | normally 1/1 (dashed); for dash-dot Altium Designer 26 writes only `LineStyleExt=3`, without `LineStyle` |
| `LineWidth` | enum TSize | 0 | border (`LineWidth=2`) |
| `Collapsed` | bool | F | blanket collapsed: `Collapsed=T`, written after `AreaColor`, before `LineStyle` |
| `IsSolid`, `Transparent` | bool | F | not written by Altium Designer; meaning not specified |

### 6.226 `RECORD=226` — Hyperlink

Written by Altium Designer 26; absent from older files. Owner: sheet; stream `FileHeader`. Key order:
`RECORD, IndexInSheet, OwnerPartId, Location.X, [_Frac], Location.Y, [_Frac], [Orientation], [Justification], Color,
FontID, Text, [IsMirrored], [%UTF8%URL], URL, UniqueID`. Example:
`|RECORD=226|IndexInSheet=28|OwnerPartId=-1|Location.X=100|Location.Y=250|Orientation=1|Color=8388608|FontID=3|Text=rotated link|%UTF8%URL=https://example.com/a¦b|||URL=https://example.com/aŽb|UniqueID=ABCDEFGH`.
Fields as label (§6.4) plus `URL` (str, the link; `|` stand-ins and `%UTF8%` twin as usual). Older files use labels
(`RECORD=4`) with a `URL` key; readers MUST handle both. Writers targeting Altium Designer 26 SHOULD write
`RECORD=226`.

### 6.x Other record ids

The following records do not occur in ordinary SchDoc files, but Altium Designer 26 writes them when the
corresponding objects are created: 40, 104–124, 126, 127, 128, 130, 132–137, 139–147, 149–152 and 200. Known
meanings:

| RECORD | Object |
|---|---|
| 106 | harness component (written with a child designator 34 and an implementation list 44) |
| 108 | harness splice |
| 109 | harness layout label |
| 110 | harness layout connection point |
| 111 | harness bundle |
| 126 | empty record (`IndexInSheet`/`OwnerPartId` only; object kind `eLineView`, Appendix A.17); kept unchanged when Altium Designer 26 loads and saves a sheet |
| 128 | harness covering |
| 140 | record with `Name`/`Width`/`Height` |
| 141 | record with a component-like body |

For the other ids, Appendix A.17 gives the object-kind name where one is published; their content is not specified.

Records 129, 138, 240 and 241 cannot be created in Altium Designer 26 and do not occur in Altium-written files; their
meaning is not specified (129 and 138: unresolved, §11). NOTE: from object kind 104 on, record ids are probably the
kind plus 24 (A.17: 104 → 128,
106 → 130, 108 → 132 … 113 → 137, 115 → 139, 116 → 140, 117 → 141 … 128 → 152; the earlier kind 103 is stored as 126); the gaps 129, 131 and 138 match
the kinds 105 `eObjectDefinition`, 107 `eAssociatedObjects` and 114 `eReuseBlockImplementationInfo`, none of which
can be created on its own.

When a sheet containing one of the records 129, 138, 240 or 241 (with only `IndexInSheet`/`OwnerPartId`) is loaded and saved by Altium Designer 26:

* `RECORD=240`, `RECORD=241`: silently dropped; the rest of the sheet is written unchanged.
* `RECORD=129`, `RECORD=138`: dropped as well, but the saved sheet holds the 27 sheet parameter records (41,
  §6.41.3) **twice**. For 129 the `IndexInSheet` numbering of the later parameters leaves a gap at the record's own
  index; for 138 it does not.

Readers MUST keep these records verbatim; writers SHOULD NOT emit them. The streams `ObjectDefinitions` and
`__Previews` do not occur in SchDoc files. A reader that re-writes a file MUST keep unknown records verbatim, with
their owner links.

---

## 7. Component placement

What a library component supplies to a placed part, and the library side of the records, are specified in
`SCHLIB-FORMAT.md` §13.

### 7.1 Library → sheet transform

All component children are stored in **absolute sheet coordinates**. Given the component's `Location` L,
`Orientation` q (quarter turns counter-clockwise) and `IsMirrored` m, a library point p = (x, y) maps to:

```
1. rotate about the library origin:  q=0 (x,y)   q=1 (−y,x)   q=2 (−x,−y)   q=3 (y,−x)
2. if m: x := −x                      (mirror left↔right AFTER rotation, about the component location)
3. translate: + L
```

| Child | Transform |
|---|---|
| point objects (pin location, label, parameter, IEEE symbol, junction-like) | point transform |
| pin direction d (`PinConglomerate & 3`) | `d := (d + q) mod 4`; if m and d is even (0 right / 2 left): `d := d xor 2` (up/down unchanged) |
| line (13), polyline, polygon, bezier vertices | every point |
| rectangle, round rectangle, text frame, image | transform both corners, store **min corner in `Location`, max in `Corner`** |
| ellipse, round-rectangle radii | swap X/Y radii for odd q |
| arc, pie, elliptical arc | centre by point transform; angles `+ 90·q`; if m: `(s, e) → (180 − e, 180 − s)`; normalise to [0, 360); keep a full circle (\|e − s\| ≥ 360) as 0…360 |
| text (label, parameter, designator, IEEE symbol) | location by point transform; `Orientation := (o + q) mod 4`; `IsMirrored ^= m` (IEEE symbol: `Mirror`) |

An arc angle stored as 360° and one stored as 0° are equivalent; comparisons MUST treat them as equal.

Worked example: component at (150, 500), q = 3, not mirrored. Library pin 1 at (20, 0), direction 2 → sheet
(150, 480), direction 1; library line (20,0)–(27,0) → (150,480)–(150,473); library arc centre (44.314, 0),
135°–225° → centre (150, 455.686) (`Location.Y_Frac=68600`), 45°–135°.

Fonts: children use the **sheet's** font table; placing a symbol merges its fonts into it (§6.31.2).

### 7.2 Multi-part components

* One `RECORD=1` per placed part. `PartCount` = parts + 1; `CurrentPartId` = this record's part.
* Every part record carries **all** parts' pins and graphics (a part placed as part 1 still holds the pins and lines
  of part 2). Child `OwnerPartId` says which part each child belongs to (0/absent = all parts).
* Only children passing the visibility rule (§5.5) are drawn and connected.
* All parts of one physical component share the designator `Text` (no suffix); `PartIDLocked=T` is usually set.
* Writers MUST copy the complete library symbol into each part record and set `CurrentPartId`; they MUST NOT filter
  children by part.

### 7.3 Display modes

`DisplayModeCount` modes are all stored; children carry `OwnerPartDisplayMode`; the component's `DisplayMode`
(omitted for 0) selects which are drawn and connected. A component with `DisplayModeCount=1` may still carry
alternate-mode children: readers MUST keep them and MUST NOT draw or connect them. Selecting an alternate mode
writes `DisplayMode=1` and leaves the children unchanged.

### 7.4 Pin geometry

```
tip = Location + PinLength · dir,   dir = (1,0) | (0,1) | (−1,0) | (0,−1)   for PinConglomerate & 3 = 0 | 1 | 2 | 3
```

`Location` is the body end (where the pin meets the body); the **tip is the electrical hot spot**. The pin name is
drawn inside the body near `Location`, the number along the pin (per bits 0x08/0x10 and the custom position keys).
Hidden pins (bit 0x04) are not drawn. NOTE: a hidden power pin with a `HiddenNetName` parameter probably joins the
net of that name; its precedence over other naming objects is not specified.

### 7.5 Auto-positioned text

* Visible designator, comment and visible parameters **without** `NotAutoPosition` / `OverrideNotAutoPosition` are
  auto-positioned by Altium Designer beside the body **when the part is placed, rotated, mirrored or otherwise
  edited**: a part rotated by 180° gets its designator and comment re-placed beside the body with `Orientation` 0
 .
* **Altium Designer does not re-run auto-positioning or normalise text orientation when it merely opens or saves a
  file**: a sheet whose part has designator/comment text with `Orientation=2` opens without error and draws
  that text upside down; loading and saving leaves every text position unchanged.
* **Writer rule**: when placing or rotating a part, a writer SHOULD write designator, comment and visible parameter
  text with a readable `Orientation` (0, or 1 for vertical text; never 2 or 3 for auto-positioned text) at positions
  it computes (e.g. by the positions below), or set `NotAutoPosition` / `OverrideNotAutoPosition` for deliberate
  placements. Altium Designer itself writes `Orientation=2` only for user-placed (`NotAutoPosition=T`) text of a
  rotated part.
* Text with `NotAutoPosition=T` (parameters) / `OverrideNotAutoPosition=T` (designator) keeps its stored position;
  Altium Designer writes these flags itself when the user moves the Comment / Designator.
* Hidden parameters keep their transformed library position (e.g. a hidden parameter at library (0,0) of a component
  at (150, 500) with q = 3 is stored at (150, 500), `Orientation=3`).
* Positions written by Altium Designer 26 (parts placed or rotated to 0°, 90°, 180°, 270°). Every
  auto-positioned text gets `Orientation` 0 and its `Location` is the text's bottom-left corner. Order: Designator
  first, then the visible parameters in stored order. Texts are one font cell (`Size`, §6.31.2) apart, not a fixed
  100 mil. "Body" is the body rectangle after rotation; "cell" the font size of the text.
  * Pins only on the left and right: the designator's bottom-left on the body's top-left corner; the other texts
    under the body, the first with its top at the body bottom, each next one cell lower. If a pin goes down within
    the texts' x range, the first text's top is 20 mil below that pin's end instead.
  * Pins only up and down: all texts in a column at x = body right edge, the first with its top at the body top.
  * Pins on the right side and pins up or down: the column at x = rightmost pin tip + 20 mil, the first text with its
    bottom at the body top.
  * Pins on the left and right plus a pin going up: the designator under the body (top at the body bottom), the rest
    below it.
  The rule that chooses between these cases when pins are on several sides, and the layout for multi-part, mirrored
  or non-default-justified parts, are unresolved (§11). Writers that want stable files SHOULD either compute
  positions like these or set `NotAutoPosition`.
* Altium Designer 26 never re-orders component children on load or save (§9.4). Interactive editing may move the
  Comment to directly after the Designator and give it `IndexInSheet=-1`. Writers SHOULD put the children in the
  order of §6.1 (…, 34, 41-Comment, 44).

### 7.6 Placing a library symbol — writer recipe

The library side of each step is in `SCHLIB-FORMAT.md` §13. When Altium Designer 26 places a part from a library or an
integrated library through its scripting interface, the placed component and every child that has a `UniqueID` in the
library (graphics, text frames, parameters, designator, comment, implementation records) keep the library's id; pins,
which have no id in a library, get new ids. Writers MAY keep the library ids or generate new ones (§5.6).

1. `RECORD=1` with `LibReference`, `ComponentDescription` (from the library description), `PartCount` = parts + 1,
   `DisplayModeCount`, `IndexInSheet` (next top-level slot), `OwnerPartId=-1`, `Location`, `Orientation`,
   `IsMirrored`, `CurrentPartId`, `LibraryPath=*` (optional), `SourceLibraryName`, `TargetFileName=*`,
   `UniqueID`, `AreaColor=11599871`, `Color=128`, `PartIDLocked=F|T`, `DesignItemId`, `AllPinCount` (distinct
   designators of the display-mode-0 pins, §6.1). Omit `SheetPartFileName` for a new part (rarely present; keep it
   when re-writing a part that has it).
2. Each library child in library order, transformed (§7.1), with `OwnerIndex` = component, `IsNotAccesible=T`
   (graphics), `IndexInSheet` = slot ordinal (§5.3; pins take a slot but write no key), `OwnerPartId`,
   `OwnerPartDisplayMode`, `UniqueID` (the library's or a new one).
3. Each pin: text `RECORD=2` (§6.2) with `FormalType=1` (omitted when the library pin stores 0),
   `PinConglomerate |= 0x20`, `PinPropagationDelay=0.000000E+000`, `UniqueID`, `SwapIDPart` (Altium Designer 26
   writes `%UTF8%SwapIDPart=¦&¦|||SwapIDPart=Ž&Ž|` + extra empty field on every pin it places whose library pin
   stores a swap value, and no key when that field is empty; older files often lack it); directly followed by its `41 Name=PinUniqueId` child (`Text` = pin UniqueID, hidden, `Color=8388608`,
   `FontID=1`, at the pin location).
4. Library parameters as 41 children (keep library `OwnerPartId`), except `Description` → `ComponentDescription`
   (a `Description` parameter is dropped at the next load, §6.41.1).
5. `34` designator (`IndexInSheet=-1`, `OwnerPartId=-1`, `ReadOnlyState=1`), then `41 Name=Comment`
   (`IndexInSheet=-1`).
6. `44`, then per model `45` (`IndexInSheet=-1`, …, `IsCurrent=T` on the first model of each type only) → `46`, `48`.

---

## 8. Connectivity semantics

### 8.1 Connection points ("hot spots")

| Object | Points |
|---|---|
| Pin (2) | tip (§7.4); only active pins (§5.5) |
| Wire (27), bus (26), signal harness (218) | every vertex; segments are conductors |
| Bus entry (37) | `Location` and `Corner` |
| Junction (29) | `Location` |
| Net label (25) | `Location` (connects only where it touches a conductor or pin tip) |
| Power port / off-sheet connector (17) | `Location` |
| Port (18) | `Location` and `Location + Width` along x (Style 0–3) or y (Style 4–7) |
| Sheet entry (16) / harness entry (216) / code entry (221) | owner box (sx, sy) top-left, W, H; d = `DistanceFromTop·10 + DistanceFromTop_Frac1/1e5`: Side 0 → (sx, sy − d); 1 → (sx + W, sy − d); 2 → (sx + d, sy); 3 → (sx + d, sy − H) |
| Harness connector (215) | bundle point: side 0 (x, y − p), 1 (x + W, y − p), 2 (x + p, y), 3 (x + p, y − H), p = `PrimaryConnectionPosition` |
| No-ERC (22), parameter set (43), compile mask (211) | attach (not connect) at `Location` / box |

Example: sheet symbol at (290, 510), 110 × 50; entry `IN` on side 0 with `DistanceFromTop=1` (d = 10) → hot spot (290, 500); a wire
240,500 → 290,500 connects to it.

### 8.2 Geometric rules on one sheet

1. Two connection points at the same coordinate connect (wire end–wire end, wire end–pin tip, pin tip–pin tip, power
   port–wire end, …).
2. A connection point on the **interior** of a wire segment connects to it (T-junction). For a wire end, pin tip, power
   port or port end, Altium Designer then saves an automatic junction there (§8.3; net labels and sheet entries get
   none), and compilation reports a missing-junction warning while still connecting.
3. Two wires that only **cross** (interior–interior) do not connect unless a junction (29) lies on the crossing; a
   junction connects every conductor passing through or ending at its location.
4. Collinear overlapping wire segments connect, horizontal and vertical alike. Collinear wires that meet end
   to end connect; a gap of 0.1 units between their ends does not.
5. Matching tolerance. *Connection* (which items share a net in the compiled netlist) and *automatic
   junctions* (where Altium Designer saves a dot, §8.3) follow different tolerances:
   * **Imperial sheets** (`Display_Unit` even: 0 mil, 2 inch, 4 DXP default, 6 auto-imperial): everything is exact.
     A connection point joins a wire only on a vertex or segment, on whole + frac coordinates; an offset of 0.0001
     units leaves it unconnected, for every kind of connection point (wire end, a wire's middle vertex, pin
     tip, power port, port end, net label, sheet entry).
   * **Metric sheets** (`Display_Unit` odd: 1 mm, 3 cm, 5 m, 7 auto-metric): a connection point (wire end or middle
     vertex, pin tip, power port, port end, net label, sheet entry) **connects to a wire when some point of one of
     its segments lies within 0.2 units (2 mil) of it in x and in y** (Chebyshev distance ≤ 0.2, segment ends
     included), and two connection points connect without any wire when they are within 0.2 of each other in x and
     in y (pin tip to pin tip; port end, power port or net label to pin tip). The distance is measured along the
     sheet's axes, not across the wire: a pin tip 0.2 right of and 0.2 above a wire end or another pin tip (0.283
     away) connects; on a 45° wire a pin tip 0.28 off its middle (0.198 in x and y) connects and one 0.29 off does
     not; a pin tip 0.28 beyond its end along the wire connects, one 0.21 right of its end does not. An offset of
     0.2001 never connects.
   * **Automatic junctions are stricter** (both unit systems): items count at a point only when they coincide
     exactly, and a segment counts as passing through a point only when the point lies on its **interior**: within
     the tolerance (0.2 metric, exact imperial) of the line and more than the tolerance from both ends. So on a
     metric sheet a pin tip 0.1 from a wire's middle vertex or 0.1 inside its end connects but gets no junction,
     while a pin tip or a wire's middle vertex 0.1 off a segment's interior gets one, at the item's own point, off
     the wire. "Within" and "from the ends" are Chebyshev distances too (a pin tip 0.28 across a 45° wire gets a
     junction).
   * The tolerance of buses, bus entries, signal harnesses and harness entries on metric sheets, and of port end to
     port end and sheet entry to port off-grid, is unresolved (§11).
6. Buses and bus entries do not merge nets geometrically: two wires on bus entries of one bus, labelled `D0`
   and `D1`, stay two nets, each joined only to the bus member of its own name (§8.6). Signal harnesses do not merge
   wire nets.
7. Net labels and power ports join everything they touch; same `Text` ⇒ same net (§8.4).

### 8.3 Automatic junctions

Altium Designer regenerates automatic junctions (`RECORD=29`, `IndexInSheet=-1`, no `UniqueID`, `Color=128`) on load
wherever the junction rule below gives a degree of 3 or more. They are written **after all other records**. Readers MAY ignore
automatic junctions except at crossings (§8.2 rule 3). Writers need not write them (Altium Designer adds them); manual junctions are needed only on crossings and MUST carry `Locked=T`: on load Altium Designer 26 keeps only
locked junctions as manual and treats every other junction, including an unlocked junction away from any meeting
point, as automatic, i.e. drops it and regenerates junctions by the rule below (§6.29).

**Junction rule (Altium Designer 26).** At every point where a wire vertex, pin tip, power port, port end or sheet
entry lies, compute a degree:

* 1 per wire end vertex;
* 2 per wire vertex in the middle of a polyline;
* 2 per wire segment passing through the point's interior — counted only where a wire vertex, pin tip, power port or
  port end lies at the point (a sheet entry alone does not make a passing segment count);
* 1 per pin tip, power port, port end and sheet entry;
* 0 for net labels.

Items count only when they coincide exactly. A segment passes through a point when the point lies on its interior
under §8.2 rule 5: exactly on imperial sheets; on metric sheets within 0.2 units of it and more than 0.2 units from
both ends, in Chebyshev (x/y) distance. Degree ≥ 3, with at least one item other than a passing segment, and no
locked junction at the point ⇒ automatic junction, placed at the item's own point.

Consequences of the rule:

1. **Net labels do not count**: a net label on a wire's interior makes no junction; a point made only of segments
   passing through and net labels is a plain crossing.
2. **Buses get no automatic junctions**: a bus end on another bus's vertex or segment has none.
3. **No automatic junction where a locked junction lies.**
4. **Degenerate segments need no special case**: a wire whose last vertex lies a tiny distance (e.g. 0.00006 units)
   from the one before it has no junction at its end, because with exact matching each of the two vertices has
   degree 2. Readers SHOULD drop only exactly repeated vertices, never merge near-coincident ones.
5. **A sheet entry on a wire's interior makes no junction**: it connects but gets no automatic junction. Where wire
   ends meet it, it counts 1 like a port end: an entry where two wire ends meet, or on a wire's middle vertex, gets a
   junction.

Files last saved by older versions keep the junctions those versions wrote; these agree closely with the
rule for era E2/E3 files, but E0/E1 files lack many junctions that Altium Designer 26 adds on load (chiefly
T-junctions: a wire end on a segment interior). A reader that wants Altium Designer's view SHOULD regenerate
junctions by this rule rather than draw the stored ones (§10 step 9a).

### 8.4 Net naming

Net naming is controlled by project (`.PrjPcb`) options (`PRJPCB-FORMAT.md` §6.1), not by the SchDoc.

* Default options: *Allow Ports to Name Nets* **off**, *Power Port Names Take Priority* **off**, *Allow Single Pin
  Nets* **off**; *Allow Sheet Entries to Name Nets* **on**. The `.PrjPcb` keys are `AllowPortNetNames`,
  `AllowSheetEntryNetNames`, `PowerPortNamesTakePriority` (value 1 = on, 0 = off). With `AllowSheetEntryNetNames`
  absent, a sheet entry names a net without pins; with `AllowSheetEntryNetNames=0` that net is unnamed.
* Priority with default options: net labels, then power ports; ports do not name nets, sheet entries name only nets
  without pins. A wire with a net label, a power port and a port is named by the label; with a power port and a
  port, by the power port; with only a port, the net is unnamed (`N00001` style).
* With *Power Port Names Take Priority* on (`PowerPortNamesTakePriority=1`), a power port beats a net label.
* With *Allow Ports to Name Nets* on (`AllowPortNetNames=1`), a port alone names its net; a net label or a power port
  on the same net still beats it.
* A sheet entry never names a net that has a pin: with the key absent and with `AllowSheetEntryNetNames=1`, a net
  holding a pin and a sheet entry (and no label or power port) is named after its lowest pin (`NetC1_2`), both in the
  parent sheet's own view and in the flattened design; with `AllowPortNetNames=1` the child's port names the flattened
  net. A net with no pins takes the entry's name.
* A sheet entry names a pinless net that the child's port leaves unnamed. The relative priority of a sheet entry and
  a port when both may name a pinless net is unresolved (§11). The off-sheet connector's place in the order is unresolved (§11)
  (NOTE: it probably ranks between the net label and the power port).
* Where net labels name both sides of a sheet-entry/port connection (one label on the parent wire, another in the
  child), the flattened net takes the child's label name, while the parent sheet's own view uses the parent's label
  (the general rule is unresolved, §11).
* Unnamed nets: `Net<designator>_<pin>` of the pin whose designator sorts lowest **by number** (C3 and C20 on one net
  give `NetC3_1`, not `NetC20_1`; C1 and C2 give `NetC1_1`). Which of several pins of one component is taken is
  unresolved (§11).
* Case sensitivity: net names are **not** case-sensitive: labels `abc` and `ABC` on separate wires are one net (named
  by the first, `abc`).
* Several names on one net: Altium Designer reports the warning "Nets with multiple names".
* Scope: the project option *Net Identifier Scope* (Automatic, Flat, Global, Hierarchical) controls which names join
  across sheets. With the default (Automatic) on a project of sheets without sheet symbols: power port names and
  port names join across sheets; net label names do **not**. This is Flat behaviour (only ports and power ports
  global). NOTE: net labels are probably global only in Global scope. The option is stored in the `.PrjPcb` as
  `[Design] HierarchyMode` (`PRJPCB-FORMAT.md` §6.1, Appendix A.1); a key `NetIdentifierScope` with values 0…3 has no
  effect on net joining. Hierarchical and Global scope
  behaviour is unresolved (§11).

### 8.5 Hierarchy

* A sheet symbol (15) stands for the document named by its 33 label `Text`, resolved relative to the project
  (`.PrjPcb` `[Document<n>] DocumentPath=`, `PRJPCB-FORMAT.md` §6.3, §7). The 32 `Text` is the instance name.
* Each sheet entry (16) joins, by `Name`, the port (18) of the same `Name` in the child sheet; `IOType` may differ
  (the join holds under every net-naming option of §8.4). Harness entries/ports also carry a matching
  `HarnessType`.
* Repeated sheets (two symbols → one file) are separate instances with their own nets: two symbols of one
  child sheet give two nets, each joined to its own entry; both nets may carry the same name.
* Ports of the same name on two sheets of a project without sheet symbols are one net with the default (Automatic)
  scope.
* Off-sheet connectors (17 with `IsCrossSheetConnector=T`) join same-named nets across sheets: connectors of
  the same name on two sheets join the two sheets' labelled wires into one net, named by the first label.

### 8.6 Buses

* Bus names come from net labels placed on the bus: `PREFIX[a..b]`, a and b decimal, ascending or descending
  (`D[15..0]`, `BUS-[0..33]`). Members are `PREFIX` + index (`BUS-32`). For ascending ranges, a bus labelled
  `D[0..3]` compiles to the bus net `D[0..3]` and the member nets `D0`…`D3`, each holding the bus label.
* Member wires are named by ordinary net labels on the wires attached through bus entries; the bus entry itself has no
  name (e.g. a wire on a bus entry labelled `D0` joins member `D0`, one labelled `D1` member `D1`).
* Ports / sheet entries with a bus-range name carry the whole bus through the hierarchy: with sheet entry and
  port `D[0..3]`, a child wire labelled `D0` and a parent wire labelled `D0` are one flat net, and a child wire
  labelled `D2` joins the parent's member `D2`.
* A bus without a name (e.g. a child bus reached only through the port) compiles as `N00001_[0..3]` with members
  `N00001_0`…`N00001_3`; a member whose wire carries a label takes that name.
* Descending ranges in compilation, and a label outside the bus range on a bus-entry wire, are unresolved (§11).

### 8.7 Harnesses

Harness entries of connectors on one bundle (joined by signal harnesses, harness ports or a net label) join by entry
name: entry `A` of one connector and entry `A` of another are one net. Member nets are named (Altium Designer 26
compilation):
* a net label on the signal harness names them `Label.Entry` (`BUSL.A`);
* a harness port names them `Port.Entry` (`BUSP.A`) only with *Allow Ports to Name Nets* on (`AllowPortNetNames=1`,
  §8.4); with the default options the nets keep their pin-based names (`NetR1_2`);
* with neither, the nets keep pin-based names: the harness type (type label `Text`) never names nets.
The entry's wire side joins ordinary nets. Ports/sheet entries with `HarnessType` pass the bundle between sheets,
matched by name like ordinary ports. Compiling also writes, for each sheet with harness connectors, a harness
definition file named like the sheet (`<name>.SchDoc` → `<name>.Harness`) in the sheet's folder, listing each harness
type of the sheet's connectors with its entry names (`HT1=A,B`, `*=A,B` without a type). Its format and rewrite rules
are specified in `HARNESS-FORMAT.md`.

### 8.8 Directives

* Parameter set (43): attaches its child parameters to the wire/bus at its hot spot, or — on a blanket's edge — to
  every net inside the blanket (225).
* No-ERC (22): suppresses ERC at its location (all, or the listed kinds/pairs).
* Compile mask (211): objects lying **entirely inside** the box are excluded from compilation. A mask over a
  net label's hot spot and part of its text leaves the label in its net; a mask over the label's whole text box
  removes it; a mask around a whole wire removes the wire (its labels then form no net); a mask over only the wire's
  middle or one end vertex removes nothing. A collapsed mask (`Collapsed=T`) of the same size and position as an
  excluding one excludes nothing (the reason, and whether collapsing always disables exclusion, are unresolved,
  §11).
* ERC by pin electrical type uses Altium Designer's connection matrix (a project option), which is not stored in the
  SchDoc.

---

## 9. Writer checklist

### 9.0 Two targets: "loads identically" and "byte-identical to Altium Designer"

* **Target L — Altium Designer loads the document the writer meant**. This is what an interoperable
  reader/writer needs. A file that meets the requirements below opens and saves in Altium Designer 26 without a
  prompt, loads with exactly the objects the writer intended, and the document Altium Designer saves from it
  matches the one it saves from an equivalent Altium-written file. Requirements:
  1. The container and framing of §9.1; `Weight` correct; every record in pre-order directly after its owner;
     `OwnerIndex` correct in both streams.
  2. **Keep what Altium Designer keeps**: keys and values as read — in particular `OwnerPartId`/`FormalType`/
     `SourceLibraryName`/`LibraryPath`/`SheetPartFileName` presence (§4.4), `Text=*` of sheet parameters, colour high
     bytes, untrimmed `%UTF8%` twins (§4.6), raw CR/LF, child order (Altium Designer never re-orders children).
  3. **Markers that change the loaded document**: `IndexInSheet=-1` of 217 (§6.217), `Locked=T` on user junctions
     (§6.29), the z-order of top-level objects across both streams (§5.3). The value of an ordinal does not matter
     (Altium Designer renumbers); its rank among the sheet's objects does.
  4. **Data Altium Designer discards on load** (so a writer cannot store it): `Description` parameters (§6.41.1),
     port and sheet-entry arrow styles other than the orientation (§6.18), `GraphicallyLocked` and pin bit 0x40, wire/bus
     `UnderlineColor`, note `LineWidth`, No-ERC `Selection` and quoted `ErrorKindSetToSuppress`, a zero text-frame
     margin, records 220–223, duplicate `UniqueID`s, a second `IsCurrent` per model type.
  5. New objects: §9.2 and §7.6.
* **Target A — the bytes Altium Designer itself writes** (canonical form). Only needed for byte-level comparison.
  Follow §9.3, the §6 key orders and the §9.4 normalisations. Some differences are **unavoidable**: the font-table
  order (session state, §6.31.2), re-encoded images, the root CLSID, the header id and pin-parameter ids, and anything
  Altium Designer recomputes (automatic junctions, ordinals, `AllPinCount`). A byte comparison SHOULD mask these.

### 9.1 Minimum file

A file built as follows opens, draws and compiles in Altium Designer 26.

1. CFB v3 file, 512-byte sectors, zero header CLSID; the Root CLSID MAY be zero; streams `FileHeader`, `Storage`,
   `Additional`. A missing `Additional` stream is tolerated and re-created on save; behaviour with a missing
   `Storage` stream is unresolved, so writers SHOULD write all three. Any valid CFB writer MAY be used.
2. `FileHeader`:
   * header `|HEADER=Protel for Windows - Schematic Capture Binary File Version 5.0|Weight=<N>|MinorVersion=13|UniqueID=<8 A–Z>`
     with N = number of following records. **`Weight` is mandatory**: Altium Designer 26 reads no more records than
     `Weight` states and, without it, loads only the first 28 records; an off-by-one value is tolerated
    . An extra header key (`BINARY=1`) is ignored;
   * object 0 = `RECORD=31` (copy §6.31.5; `FileVersionInfo` optional; set `SheetStyle`/custom size as needed);
   * the 27 default sheet parameters (§6.41.3). Writers SHOULD write them; whether Altium Designer requires them is
     unresolved (§11);
   * the objects, each subtree depth-first directly after its owner, `OwnerIndex` = object index of the owner
     (sheet = 0 ⇒ omit), `IndexInSheet` by the slot model of §5.3 (top level 0…N−1 shared with Additional objects,
     template 39 first).
3. `Storage`: `|HEADER=Icon storage` (+ `|Weight=k` and k image records if images are embedded).
4. `Additional`: `|HEADER=Protel for Windows - Schematic Capture Binary File Version 5.0` (+ `|Weight=k` and harness /
   blanket records).
5. Every text record: `|`-prefixed, NUL-terminated, length incl. NUL in the u24 prefix, flags 0.

### 9.2 Per-object essentials (what makes an object appear and connect)

| Object | Must have |
|---|---|
| Component | §7.6 (full subtree incl. 34, 41-Comment, 44; all parts' children; pins as text records) |
| Wire | `LineWidth=1`, `Color=8388608`, `LocationCount` ≥ 2, vertices |
| Net label | `Location` on a wire/pin tip, `Text`, `FontID`, `Color` |
| Power port | `Style`, `ShowNetName=T\|F`, `Location`, `Orientation`, `Text`, `FontID`, `Color=128` |
| Port | `IOType`, `Width`, `Height=10`, `Location`, `Name`, colours, `FontID`; `Style` only 4 for vertical ports (Altium Designer keeps nothing else on load, §6.18) |
| No-ERC | `Symbol=Thin Cross`, `IsActive=T`, `SuppressAll=T` |
| Junction | only on crossings, with `Locked=T` (an unlocked junction is treated as automatic on load, §6.29); never needed at T-points |
| Text frame | `Location` < `Corner`, `Text` with `~1`/`~2`/`~~`, `FontID`, `TextMargin_Frac=5` |
| Everything | `OwnerPartId=-1` for sheet-level objects, fresh unique `UniqueID` (not on 3, 9, 23, 31, 39, 44, 46–48 and automatic junctions, §5.6) |

### 9.3 Value formatting rules

* Omit every key whose value is 0 / F / "" except the always-written keys of §4.4.
* Coordinates: split into whole + `_Frac` with equal signs (§4.2); `DistanceFromTop` in 100-mil steps + `_Frac1`.
* Booleans `T`; `F` only for `PartIDLocked`, `ShowNetName`, `SuppressAll` (and `IsActive` if false).
* Angles `%.3f`; `PinPropagationDelay=0.000000E+000`.
* Non-ASCII ⇒ `|%UTF8%K=<utf8>|||K=<ansi>`; `|` ⇒ 0x8E / `¦`; empty field after a value ending in 0x8E; text frames
  and notes: newline `~1`, `|` `~2`, `~` `~~`.
* Use the Mixed key spellings of §4.10/§6 and the key order given per record in §6 (Altium Designer re-orders
  anyway).
* Colours as Altium Designer defaults unless the user sets them (Appendix A.16).
* `PinConglomerate`: set 0x20, plus 0x08/0x10 as in the library.

### 9.4 What Altium Designer rewrites when it loads and saves a file (expected byte differences)

Every row describes Altium Designer 26. A byte difference between a written file and Altium Designer's save of it is
**expected** in every row below; none of them changes the loaded document except where the row says that data is
lost.

| Altium Designer rewrites … | Detail |
|---|---|
| Container | new random root CLSID every save; sector layout FileHeader, FAT, [Storage], mini stream, mini-FAT, [Additional], directory (§2.2) |
| Header | `MinorVersion=13`, `Weight` recounted, header `UniqueID` new for every newly opened document (§3.3) |
| Key spelling and order | Mixed spellings, canonical per-record order (§4.10, §6); upper-case `EXTRALOCATIONCOUNT` stays |
| Defaults | drops keys at their default (`LineWidth=0`, empty `Description=`); adds the always-written keys of §4.4 (`PinPropagationDelay`, `TextMargin_Frac=5` on frames, `TextMargin=5` on notes, `TextFontID=1`, port `FontID`/`Height`, E0 No-ERC keys, `LineStyleExt`=`LineStyle`) |
| Font table | rebuilt: used fonts + `SystemFont`, no duplicates, entry 1 kept, the rest in Altium Designer's session order; all font references remapped (§6.31.2). The most frequent source of byte differences |
| `IndexInSheet` | every ordinal recomputed by the slot model; top-level objects of both streams kept in stored order and renumbered 0…N−1; template 39 moved first; −1 of E1/E2 sheet parameters replaced by ordinals (§5.3) |
| `UniqueID` | kept, except: pin-owned parameters renewed every save; duplicates renewed every load; ids added to objects that lack one; removed from 23, 46 and unlocked junctions (§5.6) |
| Automatic junctions | recomputed by the junction rule (§8.3), written last with −1 and no id; unlocked junctions are treated as automatic (§6.29) |
| `IgnoreOnLoad` chunks | regenerated for > 50-vertex objects (§4.3) |
| Images | each embedded image re-encoded: zlib default level (`78 9C`), BMP header rewritten (`biSizeImage=0`, `biClrImportant` set); pixel data unchanged |
| Sheet parameters | appends `ProjectName`, `Application_BuildNumber` (`Text=*`) when missing; **keeps** `SheetNumber`/`SheetTotal` `*` |
| `AllPinCount` | computed when absent (distinct display-mode-0 pin designators), kept when present (§6.1) |
| Models | vault footprints get `DatafileCount=1`, `ModelDatafileEntity0`, `ModelDatafileKind0=PCBLib`; only the first `IsCurrent` per model type stays (§6.45) |
| `HotSpotGridSize` | 8 and 10 → 4; every other value kept, also 0, negative and large values (§6.31); `SnapGridSize`, `VisibleGridSize` kept |
| Port / sheet-entry `Style` | ports keep only orientation (0/4), entries lose it (§6.16, §6.18) — the arrow style is not stored |
| UTF-8 twins, text frames | twin written trimmed of surrounding white space, ANSI value not (§4.6); a text-frame `Text` may lose a trailing blank |
| **Data dropped on load** | `Description` parameters (§6.41.1); `GraphicallyLocked` and pin bit 0x40 (§6.2); `UnderlineColor` on wires/buses; note `LineWidth`; No-ERC `Selection` and quoted `ErrorKindSetToSuppress`; a zero text-frame margin (reloads as 5 raw units, §6.28); a second −1 harness-type 217 per connector (§6.217); the first of two designators 34, comments 41, sheet names 32 or file names 33 under one owner (§5.3); the vertices of continuation records (§4.3); records 220–223 and, in the same files, all harness entries (the mechanism is unresolved, §11) |
| Keeps as read | child order; `FormalType`/`SourceLibraryName`/`LibraryPath`/`SheetPartFileName`/`OwnerPartId` presence; colour high bytes; raw CR/LF; `PartIDLocked=F`; `ModelDatafile0` paths; pins without bit 0x20; `IsNotAccesible`; `AllPinCount` values; −1 of component polygons (§4.3, §5.3); key presence per §4.4 |
| Upgrades old eras | all of the above, plus `UniqueID`/`IndexInSheet` everywhere, `FileVersionInfo`, `%UTF8%` twins where missing, `SheetNumberSpaceSize` 4 → 12, `Display_Unit` 4 → 0, an `Additional` stream |
| **Not** done on load/save | object ids are not regenerated; `SheetNumber`/`SheetTotal` are not filled; component children are not re-ordered; auto-positioned texts are not re-placed (§7.5). NOTE: these probably change only when the sheet is edited interactively |

### 9.5 Editing an existing file (pass-through writer)

* A pass-through writer MUST keep every record it does not model verbatim, including unknown record ids, unknown keys, key order and case,
  `%UTF8%` twins and empty fields; identify records by position, not `UniqueID` (§5.6); re-point `OwnerIndex`
  (FileHeader object indices and Additional-list indices) when inserting or deleting records; keep subtrees
  contiguous and in pre-order.
* It MUST recompute `Weight` of each stream; keep top-level `IndexInSheet` a permutation 0…N−1 across both streams; new
  top-level objects take the next free index (before automatic junctions).
* Writers SHOULD NOT mix key-case styles within a file: when adding records to an E0/E1 file, they SHOULD write
  UPPER keys (Altium Designer reads either).
* Writers MUST keep the `Storage` entries referenced by `RECORD=30 EmbedImage=T` (matched by `FileName`).
* A pass-through rewrite that follows these rules loads with the original's objects and keeps their ids, except
  pin-parameter ids, which Altium Designer renews on every save.

---

## 10. Reader checklist

1. **Container**: open with a complete CFB reader (follow DIFAT: files > ~6.8 MiB use it); read `FileHeader`,
   `Storage`, `Additional` if present; ignore CLSIDs and directory order; tolerate missing `Additional`/`Storage`,
   0-byte streams and an `Additional` header other than the usual one.
1a. **Era**: detect E0–E3 from the header (§1.4): no `MinorVersion` → E0; `MinorVersion=2` + `WEIGHT` → E1, + `Weight`
   → E2; ≥ 3 → E3. Apply era-specific defaults (step 11).
2. **Framing**: u24 LE length + flags; flags 0 = text (strip one trailing NUL), flags 1 = binary (Storage only). Stop
   cleanly on a truncated record. Read every record of the stream, whatever its header's `Weight` says; report a
   mismatch (§3.3).
3. **Fields**: decode bytes as latin-1, split on `|`, skip empty fields, split each at the first `=`; accept payloads
   without a leading `|` (E0 28/209).
4. **Keys**: compare case-insensitively (`LOCATION.X` = `Location.X`); for duplicate keys keep the last; accept
   misspellings `IsNotAccesible`, `OverideColors`, `ALIGMENT`, `NotUseDBTableName`/`NOTUSEDDBTABLENAME`, and the
   upper-case `EXTRALOCATIONCOUNT` in Mixed files; strip repeated `%UTF8%` prefixes.
5. **Strings**: prefer `%UTF8%K` and map `¦` → `|` in it; otherwise decode K with cp1252 (lenient) or a configured
   code page (E0 files written on Chinese systems use GBK), first turning `8E 8E` → `Ž` and single `8E` → `|` (§4.7); in 28/209 text
   decode `~1` → newline, `~2` → `|`, `~~` → `~` (one left-to-right pass). Values may contain raw CR/LF (§4.9).
6. **Numbers**: missing ⇒ 0/F/""; combine `K` + `K_Frac`/100000 (same sign; either may be absent; leading zeros
   allowed); `DistanceFromTop·10 + DistanceFromTop_Frac1/100000`; booleans `T`/`TRUE`/`1` (any case) true, else
   false; mask colours with `& 0xFFFFFF` for the RGB but keep the raw value for writing (values up to 0x020000FF
   occur and Altium Designer keeps them; NOTE: a high byte 0x02 is probably the Delphi palette-relative flag);
   reals with `.`; text enums (`ArrowKind`, `TextStyle`, `SymbolType`, No-ERC `Symbol`) by name or integer.
7. **Structure**: object index from 0 = sheet; resolve `OwnerIndex` (FileHeader) and
   `OwnerIndexAdditionalList` (Additional list index); build top-level order by merging both streams on
   `IndexInSheet`; tolerate missing `IndexInSheet` (E0), gaps/duplicates and `-1` on any type.
   **Identity of an object = its stream and index, never its `UniqueID`** (duplicates occur, §5.6). Accept any
   owner/child combination (§5.2).
8. **Component children**: apply the active-child rule (§5.5); treat `OwnerPartId` absent as all parts; pins are
   text records with direction in `PinConglomerate & 3`, hot spot at the tip.
9. **Point lists**: `LocationCount` + `X1…`, then `ExtraLocationCount` (often upper-case) + `EX51…`; missing
   coordinate = 0. **Skip records with `IgnoreOnLoad=T`** (continuation chunks of the previous record, §4.3).
9a. **Load-time normalisations Altium Designer applies** (a reader that wants Altium Designer's view does the same,
   §9.4): reduce port `Style` to 0/4 and drop sheet-entry `Style`; drop `Description` parameters,
   `GraphicallyLocked` and pin bit 0x40 (§6.2), wire/bus `UnderlineColor`, note `LineWidth`, No-ERC `Selection`
   and quoted `ErrorKindSetToSuppress`; treat junctions without `Locked=T` as automatic and regenerate automatic
   junctions by the rule of §8.3; keep one −1 harness-type 217 per connector and one `IsCurrent` per model
   type; skip records 220–223; map `Display_Unit` to imperial/metric; renumber ordinals by the slot model (§5.3);
   renew duplicate `UniqueID`s.
10. **Arcs**: normalise angles (`StartAngle=360` = 0; absent start + end 360 = full circle).
11. **Defaults that are not 0**: `BorderOn` absent = border **off**; `TitleBlockOn` absent = off;
    `ReferenceZonesOn` absent = zones **shown**, `T` = hidden; `ShowNetName` absent = shown;
    `PartIDLocked` absent = F; `CurrentPartId` absent (1);
    `DisplayModeCount` absent (1); `LibraryPath`/`SourceLibraryName`/`SheetPartFileName`/`TargetFileName` absent
    (`*`); `OwnerPartId` absent on a top-level object (−1); text-frame `TextMargin`/`_Frac` absent (5 raw units); note `TextMargin` absent (5, i.e. 50 mil); `AllPinCount` absent (computed, §6.1); E0 sheet
    entries without `ArrowKind`/`TextStyle` (`Block & Triangle`/`Full`); E0 No-ERCs without
    `Symbol`/`IsActive`/`SuppressAll` (`Thin Cross`, T, T; §4.4); `SwapIDPart` absent (no swap data).
12. **Unknown records/keys**: keep them; never fail on an unknown `RECORD` id.
13. **ASCII files** (optional): §2.6; continuation lines `|>`. ASCII files produced by third-party tools are not
    authoritative for the binary format.
14. **Tolerances for geometry**: compare raw (×100000) integer coordinates exactly; for connectivity on metric sheets
    apply the 0.2-unit Chebyshev tolerance of §8.2 rule 5, and for automatic junctions the stricter rule of
    §8.3.

---

## 11. Unresolved aspects

The following aspects are not determined by this specification.

| Topic | What is undetermined | Section |
|---|---|---|
| Non-ANSI text entered interactively | Byte sequence written for characters outside the ANSI code page when they are entered in Altium Designer, on single-byte code pages and on double-byte code pages (for example GBK); whether the `8E 8E` escape for `Ž` is written in every such case (it is read as `Ž` on load) | §4.5, §4.6, §4.7 |
| Rotated embedded images | Content of the `Storage` entry named `…\|Orientation=N Degrees` written for a rotated image, and when it is written | §2.5, §6.30 |
| Minimum sheet content | Whether a sheet without the 27 sheet parameter records loads unchanged; whether pins without a `PinUniqueId` parameter are accepted; how a file without a `Storage` stream is loaded | §9.1, §6.41.2, §6.41.3 |
| Auto-positioned text | The rule that chooses the text layout when pins are on several sides; the layout for multi-part, mirrored and non-default-justified parts | §7.5 |
| Older formats and ASCII | Exact correspondence between Altium Designer releases and `MinorVersion` (the markers in the files are in §1.4); the content of files saved in older binary formats or as ASCII, and whether the current release reads an ASCII SchDoc | §1.4, §2.6 |
| Line widths | Drawn width, in mils, of each `TSize` value; not needed for reading or writing files | §6.0, Appendix A.2 |
| Font table order | Whether fonts of documents reopened at start-up or taken from the preferences enter the session-wide font list | §6.31.2 |
| Harness data with code symbols | Mechanism by which harness entries are lost on load in files that also contain code-symbol records 220–223 | §6.220–6.223, §9.4 |
| Value clamps on load | Clamps applied on load to keys other than `HotSpotGridSize`; the general handling of `HotSpotGridSize` values above 10 and below 0.4 | §6.31, §9.4 |
| Sheet frames | Placement of title-block values (Title, Number, Revision, Drawn By); the ANSI title block on sizes other than those specified | §6.31.3, §6.31.6 |
| Port drawing | Arrow shape of ports with both ends connected, with only non-wire connections, with the "Port Direction" preferences off, and with `Alignment=2` on vertical ports; why some connected Output or Input ports are drawn plain; drawing of ports and signal harnesses with harness colours and hatching | §6.18.1 |
| Connection tolerance | Tolerance on metric sheets for buses, bus entries, signal harnesses and harness entries; port end to port end, and sheet entry to port, off-grid | §8.2 |
| Harness connectivity | Bundle names across sheets and with several labels or ports on one bundle; how harness entries attach to wires | §8.7 |
| Net-naming priority: off-sheet connector | Position of the off-sheet connector in the net-naming priority order | §8.4 |
| Net-naming priority: entry versus port | Which of a sheet entry and a port names a net when both are allowed to name nets | §8.4 |
| Net naming across the hierarchy | General rule for the name of a flattened net when net labels name both sides of a sheet-entry/port connection | §8.4 |
| Unnamed nets | Which pin of a component is used when several pins of the lowest-sorting designator are on one unnamed net | §8.4 |
| Net identifier scope | Behaviour under the Hierarchical and Global scopes, including off-sheet connectors | §8.4, §8.5 |
| Bus ranges | Descending bus ranges; a net label outside the bus range on a bus-entry wire | §8.6 |
| Collapsed compile mask | Why a compile mask with `Collapsed=T` excludes nothing that the same mask uncollapsed excludes, and whether collapsing always disables exclusion | §6.211, §8.8 |
| Records 129 and 138 | Meaning of records 129 and 138 (Altium Designer does not write them back but reacts to them on load; NOTE: probably the object kinds `eObjectDefinition` and `eReuseBlockImplementationInfo`, §6.x) | §6.x |
| `UseMBCS` | Meaning of the key and its effect on reading double-byte code pages | §4.5 |
| Library `UniqueID`s on placement | Whether interactive placement, copy-paste between sheets, Update From Libraries and placement from a server or a database library keep the `UniqueID`s of the library symbol, as placement through the scripting interface does | §5.6, §7.6, `SCHLIB-FORMAT.md` §13 |

## Appendix A. Enumerations

Names are the enumeration names of Altium Designer's scripting interface; the stored value is the ordinal unless
noted.

**A.1 Record ids (`RECORD=`)** — stream F = FileHeader, A = Additional. The object name is the `TObjectId` name
(the in-memory enumeration, **not** the record number; see A.17).

| RECORD | Object (TObjectId) | Stream | § | RECORD | Object | Stream | § |
|---|---|---|---|---|---|---|---|
| (none) | header | F/A/Storage | 3.3 | 31 | Sheet (eSheet) | F | 6.31 |
| 1 | Component (eSchComponent) | F | 6.1 | 32 | Sheet name (eSheetName) | F | 6.32 |
| 2 | Pin (ePin) | F | 6.2 | 33 | Sheet file name (eSheetFileName) | F | 6.33 |
| 3 | IEEE symbol (eSymbol) | F | 6.3 | 34 | Designator (eDesignator) | F | 6.34 |
| 4 | Label (eLabel) | F | 6.4 | 37 | Bus entry (eBusEntry) | F | 6.37 |
| 5 | Bezier (eBezier) | F | 6.5 | 39 | Template (eTemplate) | F | 6.39 |
| 6 | Polyline (ePolyline) | F | 6.6 | 41 | Parameter (eParameter) | F | 6.41 |
| 7 | Polygon (ePolygon) | F | 6.7 | 43 | Parameter set (eParameterSet) | F | 6.43 |
| 8 | Ellipse (eEllipse) | F | 6.8 | 44 | Implementation list (eImplementationsList) | F | 6.44 |
| 9 | Pie (ePie) | F | 6.9 | 45 | Implementation (eImplementation) | F | 6.45 |
| 10 | Round rectangle (eRoundRectangle) | F | 6.10 | 46 | Map-definer list (eImplementationMap) | F | 6.46 |
| 11 | Elliptical arc (eEllipticalArc) | F | 6.11 | 47 | Map definer (eMapDefiner) | F | 6.47 |
| 12 | Arc (eArc) | F | 6.12 | 48 | Implementation parameters (eParameterList) | F | 6.48 |
| 13 | Line (eLine) | F | 6.13 | 209 | Note (eNote) | F | 6.209 |
| 14 | Rectangle (eRectangle) | F | 6.14 | 210 | Probe (eProbe) | F | 6.210 |
| 15 | Sheet symbol (eSheetSymbol) | F | 6.15 | 211 | Compile mask (eCompileMask) | F | 6.211 |
| 16 | Sheet entry (eSheetEntry) | F | 6.16 | 215 | Harness connector (eHarnessConnector) | A | 6.215 |
| 17 | Power object / cross-sheet connector (ePowerObject / eCrossSheetConnector) | F | 6.17 | 216 | Harness entry (eHarnessEntry) | A | 6.216 |
| 18 | Port (ePort) | F | 6.18 | 217 | Harness type (eHarnessConnectorType) | A | 6.217 |
| 22 | No-ERC (eNoERC) | F | 6.22 | 218 | Signal harness (eSignalHarness) | A | 6.218 |
| 23 | Error marker (eErrorMarker) | F | 6.23 | 220–223 | Code symbol, entry, name, file name | A | 6.220–6.223 |
| 25 | Net label (eNetLabel) | F | 6.25 | 225 | Blanket (eBlanket) | A | 6.225 |
| 26 | Bus (eBus) | F | 6.26 | 226 | Hyperlink (eHyperlink) | F | 6.226 |
| 27 | Wire (eWire) | F | 6.27 | | | | |
| 28 | Text frame (eTextFrame) | F | 6.28 | | | | |
| 29 | Junction (eJunction) | F | 6.29 | | | | |
| 30 | Image (eImage) | F | 6.30 | | | | |

**A.2 TSize** (`LineWidth`, `LineShapeSize`, `SymBol_LineWidth`, `BorderWidth`, junction `Size`): 0 eZeroSize
(Smallest), 1 eSmall, 2 eMedium, 3 eLarge.

**A.3 TRotationBy90** (`Orientation`, pin direction): 0 0°, 1 90°, 2 180°, 3 270° counter-clockwise.

**A.4 TTextJustification** (`Justification`): 0 BottomLeft, 1 BottomCenter, 2 BottomRight, 3 CenterLeft, 4 Center,
5 CenterRight, 6 TopLeft, 7 TopCenter, 8 TopRight.

**A.5 THorizontalAlign** (`Alignment` 18, 28, 209): 0 Centre, 1 Left, 2 Right.

**A.6 TIeeeSymbol** (`Symbol` of 3; pin `SymBol_*`): 0 NoSymbol, 1 Dot, 2 RightLeftSignalFlow, 3 Clock,
4 ActiveLowInput, 5 AnalogSignalIn, 6 NotLogicConnection, 7 ShiftRight, 8 PostPonedOutput, 9 OpenCollector, 10 HiZ,
11 HighCurrent, 12 Pulse, 13 Schmitt, 14 Delay, 15 GroupLine, 16 GroupBin, 17 ActiveLowOutput, 18 Pi, 19 GreaterEqual,
20 LessEqual, 21 Sigma, 22 OpenCollectorPullUp, 23 OpenEmitter, 24 OpenEmitterPullUp, 25 DigitalSignalIn, 26 And,
27 Invertor, 28 Or, 29 Xor, 30 ShiftLeft, 31 InputOutput, 32 OpenCircuitOutput, 33 LeftRightSignalFlow,
34 BidirectionalSignalFlow; 35 InternalPullUp, 36 InternalPullDown (E3 era, Altium Designer 21 and later). Pin
decorations (`SymBol_*`) use the same ordinals (§6.2), so one enumeration serves both.

**A.7 TPinElectrical** (`Electrical`): 0 Input, 1 IO, 2 Output, 3 OpenCollector, 4 Passive, 5 HiZ, 6 OpenEmitter,
7 Power.

**A.8 TPowerObjectStyle** (`Style` 17; names ePowerCircle … ePowerGndEarth, eGOSTPowerArrow,
eGOSTPowerGndPower, eGOSTPowerGndEarth, eGOSTPowerBar): 0 Circle, 1 Arrow, 2 Bar, 3 Wave, 4 GndPower, 5 GndSignal,
6 GndEarth, 7 GOST Arrow, 8 GOST Power Ground, 9 GOST Earth, 10 GOST Bar. With `IsCrossSheetConnector=T`:
TCrossSheetConnectorStyle 0 Left, 1 Right.

**A.9 TPortArrowStyle** (`Style` 18, 16): 0 None, 1 Left, 2 Right, 3 LeftRight, 4 NoneVertical, 5 Top, 6 Bottom,
7 TopBottom. **TPortIO** (`IOType`): 0 Unspecified, 1 Output, 2 Input, 3 Bidirectional. **TPortConnectedEnd** (not
stored): 0 None, 1 Origin, 2 Extremity, 3 Both.

**A.10 TLeftRightSide** (`Side` 16/216/221, `HarnessConnectorSide` 215): 0 Left, 1 Right, 2 Top, 3 Bottom. (Not to be
confused with TSide = Left, Bottom, Right, Top, which is not used in files.)

**A.11 Line style / shape**: TLineStyle (`LineStyle`) 0 Solid, 1 Dashed, 2 Dotted; `LineStyleExt` adds 3 DashDotted.
TLineShape (`StartLineShape`, `EndLineShape`) 0 None, 1 Arrow, 2 SolidArrow, 3 Tail, 4 SolidTail, 5 Circle, 6 Square.

**A.12 Sheet**: TSheetStyle §6.31.3; TSheetOrientation 0 Landscape, 1 Portrait; TSheetDocumentBorderStyle 0 Standard,
1 ANSI; TUnit 0 mil, 1 mm, 2 in, 3 cm, 4 DXP, 5 m, 6 AutoImperial, 7 AutoMetric (enumeration of the scripting
interface; Altium Designer writes the file's `Display_Unit` as 0 imperial / 1 metric only); `ReferenceZonesOn=T` means zones **hidden**,
`BorderOn`/`TitleBlockOn` absent = off; TSheetReferenceZoneStyle (`ReferenceZoneStyle`) 0 Default, 1 ASME;
VisibleGridStyle (not stored in a SchDoc) 0 Dot, 1 Line (TVisibleGrid).

**A.13 Parameter**: TParameter_ReadOnlyState 0 None, 1 Name, 2 Value, 3 NameAndValue; TParameterType 0 String,
1 Boolean, 2 Integer, 3 Float; TTextHorzAnchor 0 None, 1 Both, 2 Left, 3 Right; TTextVertAnchor 0 None, 1 Both, 2 Top,
3 Bottom; TStdLogicState (`FormalType`) 0 Uninitialized, 1 ForcingUnknown, … (files hold 1, or 0 by omission, §6.2).

**A.14 Text-valued enums**: No-ERC `Symbol`: `Thin Cross`, `Thick Cross`, `Small Cross`, `Checkbox`, `Triangle`;
`ArrowKind`: `Block & Triangle`, `Triangle`, `Arrow`, `Arrow Tail`; `TextStyle`: `Full`, `Prefix`; `SymbolType`:
`Normal`, `Device Sheet`, `Design Item`.

**A.15 Others**: TParameterSetStyle (43 `Style`) 0 Large, 1 Tiny; TComponentKind §6.1; PinConglomerate bits §6.2;
`PinName_/PinDesignator_PositionConglomerate` bits §6.2.

**A.16 Default colours (COLORREF decimal)**:

| Object | Colour | Fill |
|---|---|---|
| Component body | 128 (#800000) | 11599871 (#FFFFB0) |
| Wire, bus, bus entry | 8388608 (#000080) | — |
| Junction, power port, net label, port/sheet-entry border and text | 128 | port/entry 8454143 (#FFFF80) |
| Parameter, designator, label, sheet name/file name | 8388608 | — |
| Library graphics (typical) | 16711680 (#0000FF) | 11599871 |
| No-ERC, parameter set, blanket, error marker, probe | 255 (#FF0000) | blanket 16777215 |
| Sheet symbol | 128 | 8454016 (#80FF80) |
| Harness connector / entry / signal harness | 13213327 / 7354880 / 15187117 | 16511725 / 8454143 |
| Compile mask | 128 | 16448250 |
| Note | 0 | 9895935 (#FFFF96) |
| Text frame | 0 | 16777215 |
| Sheet area | — | 16317695 (#FFFCF8); 16777215 in older files |

### A.17 Object kinds and the records they are stored as

The `TObjectId` values are in-memory object kinds; they are **not** record numbers and differ from them. The table
gives, for each object kind, the record(s) Altium Designer writes for a new object of that kind. Object names are
the `TObjectId` names of the scripting interface; ids from 115 upwards have no name (115 is the end marker
`eLastObjectId` of the named list), and their meaning is not specified (§6.x).

| TObjectId | Name | Record(s) written |
|---|---|---|
| 2 | eNote | 209 |
| 3 | eProbe | 210 |
| 4 | eRectangle | 14 |
| 5 | eLine | 13 |
| 7 | eBusEntry | 37 |
| 8 | eArc | 12 |
| 9 | eEllipticalArc | 11 |
| 10 | eRoundRectangle | 10 |
| 11 | eImage | 30 |
| 12 | ePie | 9 |
| 13 | eTextFrame | 28 |
| 15 | eEllipse | 8 |
| 16 | eJunction | 29 |
| 17 | ePolygon | 7 |
| 18 | ePolyline | 6 |
| 19 | eWire | 27 |
| 20 | eBus | 26 |
| 21 | eBezier | 5 |
| 22 | eLabel | 4 |
| 23 | eHyperlink | 226 |
| 24 | eNetLabel | 25 |
| 25 | eDesignator | 34 |
| 26 | eSchComponent | 1, with its children 2, 6, 34, 44–48 and parameters 41 |
| 28 | eParameterSet | 43 |
| 29 | eParameterList | 48 |
| 30 | eSheetName | 32 |
| 31 | eSheetFileName | 33 |
| 32 | eSheet | 31 |
| 33 | eSchLib | 200 |
| 34 | eSymbol | 3 |
| 35 | eNoERC | 22 |
| 36 | eErrorMarker | 23 (`Color=255`, no location) |
| 37 | ePin | 2 |
| 38 | ePort | 18 |
| 39 | ePowerObject | 17 |
| 40 | eSheetEntry | 16 |
| 41 | eSheetSymbol | 15, with 32 and 33 |
| 42 | eTemplate | 39 |
| 43 | eTaskHolder | 40 |
| 44 | eMapDefiner | 47 |
| 45 | eImplementationMap | 46 |
| 46 | eImplementation | 45, with 46 and 48 owned by the 45 |
| 47 | eImplementationsList | 44 |
| 48 | eCrossSheetConnector | 17 (`IsCrossSheetConnector=T`) |
| 49 | eCompileMask | 211 |
| 79 | eHarnessWiringDiagram | 104 |
| 80 | eHarnessLayoutDrawing | 105 |
| 81 | eHarnessComponent | 106, with 34 and 44 |
| 82 | eHarnessWire | 107 |
| 83 | eHarnessSplice | 108 |
| 84 | eHarnessLayoutLabel | 109 |
| 85 | eHarnessLayoutConnectionPoint | 110 |
| 86 | eHarnessBundle | 111 |
| 87 | eHarnessLogicalSignal | 112 |
| 88 | eHarnessPin | 113 |
| 89 | eHarnessWireLabel | 114 |
| 90 | eHarnessWireData | 115 |
| 91 | eHarnessSpliceData | 116 |
| 92 | eHarnessShield | 117 |
| 93 | eHarnessTwist | 118 |
| 94 | eHarnessNoConnect | 119 |
| 95 | eHarnessNoConnectData | 120 |
| 96 | eHarnessShieldData | 121 |
| 97 | eHarnessTwistData | 122 |
| 98 | eHarnessCable | 123 |
| 99 | eHarnessCableData | 124 |
| 102 | eHarnessLibrary | 127 |
| 103 | eLineView | 126 |
| 104 | eHarnessCovering | 128 |
| 106 | eHarnessWireBreak | 130 |
| 108 | eElectronicsSystemDesignDocument | 132 |
| 109 | eFunctionalBlock | 133 |
| 110 | eFunctionalConnectionLine | 134 |
| 111 | eFunctionalTextFrame | 135 |
| 112 | eSchematicBlock | 136 |
| 113 | eReuseSheetSymbol | 137 |
| 115 | — | 139 |
| 116 | — | 140 |
| 117 | — | 141 |
| 118 | — | 142 |
| 119 | — | 143 |
| 120 | — | 144 |
| 121 | — | 145 |
| 122 | — | 146 |
| 123 | — | 147 |
| 125 | — | 149 |
| 126 | — | 150 |
| 127 | — | 151 |
| 128 | — | 152 |

Object kinds for which Altium Designer writes no record when an object of that kind is created on its own: 1, 6, 14,
27, 50–78, 100, 101, 105, 107, 114, 124 and 129–140. Objects of some of these kinds are nevertheless stored when they
arise otherwise: parameters (27) as records 41 under their owner, and harness connectors, entries, type labels, signal
harnesses and blankets (named in Appendix A.1) as records 215–218 and 225. Kinds above 140 create no object. Records 129, 138, 240 and 241 correspond to no creatable object kind (§6.x).

---

## Appendix B. Glossary

| Term | Meaning |
|---|---|
| DXP unit | 10 mil = 0.254 mm; the integer unit of coordinates |
| raw unit | 1/100 000 DXP unit (`_Frac` unit) |
| era (E0–E3) | writer generation E0–E3, identified by the header `MinorVersion` and the key-case style (§1.4) |
| stream index | position of a record in its stream, counted from the header (= 0) (§3.3) |
| object index | index of a FileHeader record after the header; sheet = 0 (§3.3) |
| owner | the record a child record belongs to (`OwnerIndex`, §5.2) |
| top-level object | object owned by the sheet (no `OwnerIndex`), in either stream |
| slot | position of a child among its owner's children; `IndexInSheet` holds the slot number (§5.3) |
| `−1` marker | `IndexInSheet=-1`, written instead of a slot number on certain records (§5.3) |
| continuation record | record with `IgnoreOnLoad=T` that carries further vertices of a > 50-vertex point list (§4.3) |
| part / unit | one section of a multi-part component (`CurrentPartId`, `OwnerPartId`) |
| display mode | alternate graphic of a symbol (`DisplayMode`, `OwnerPartDisplayMode`) |
| hot spot | point where an object makes electrical contact (connection point, §8.1) |
| automatic junction | junction Altium Designer generates by the junction rule (§8.3); written last, with `IndexInSheet=-1` and no `UniqueID`, and regenerated on load |
| manual junction | user-placed junction; kept on load only with `Locked=T` (§6.29) |
| twin | `%UTF8%Key` + `Key` pair (§4.6) |
| Mixed / UPPER | the two key-case styles: Mixed (`Location.X`, E2/E3) and UPPER (`LOCATION.X`, E0/E1) (§4.10) |
| active child | component child drawn and, for pins, connected under the visibility rule (§5.5) |
| object kind | in-memory `TObjectId` value of an object; not a record number (A.17) |
| stand-in | byte 0x8E (`¦` in the twin) written in place of `\|` inside a value (§4.7) |
| Altium-written | saved by Altium Designer, as opposed to produced by another tool |

---

## Licence

MIT License

Copyright (c) 2026 the SCHDOC-FORMAT contributors

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
