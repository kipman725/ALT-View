# Altium Designer `.SchLib` File Format Specification (unofficial)

Version 0.7 (draft)

**Origin of the information.** This specification is based on publicly available information and on analysis of
schematic library files saved by Altium Designer. No Altium program code was decompiled or examined.

**Status.** Unofficial draft. Not produced, endorsed or reviewed by Altium. Altium, Altium Designer, CircuitMaker and
Protel are trademarks of Altium LLC and its affiliates, used here only to identify the file format. Provided as is, without
warranty: it may be incomplete or wrong, and later versions of Altium Designer may change the format.

**Licence.** MIT License, Copyright (c) 2026 the SCHLIB-FORMAT contributors; full text in the Licence section at the end.

**Companion document.** A `.SchLib` stores the same objects as a `.SchDoc` sheet, in the same record syntax. This
document therefore specifies only what is particular to the library file and refers to `SCHDOC-FORMAT.md` for everything
shared: record framing, value encoding, the field tables of the shared records, enumerations.

## Contents

1. Introduction
2. Container
3. Framing and encoding
4. Library header (`FileHeader`)
5. Component storage (`Data` stream)
6. Component record (`RECORD=1`) in a library
7. Pin (binary record)
8. Pin auxiliary streams
9. Parts and display modes
10. Parameters, designator, comment
11. Model links (footprints, simulation, 3D)
12. Aliases
13. Library to sheet (placement)
14. Writer checklist
15. Reader checklist
16. Unresolved aspects

Appendix A. Stream and record inventory · Appendix B. Glossary · Licence

---

## 1. Introduction

### 1.0 Scope

This document specifies the `.SchLib` schematic library file of Altium Designer: its container, the library header,
the per-component storages, the encoding of the one binary record (the pin) and of the pin auxiliary streams, and the
rules that link the pieces together (storage names, `SectionKeys`, aliases, part and display-mode ownership). Its purpose
is interoperability: to allow independently developed software to read schematic libraries saved by Altium Designer and
to write libraries that Altium Designer opens. It describes the data in the files only, not the Altium Designer program.

The objects inside a component (graphics, parameters, designator, model links) are the objects of `SCHDOC-FORMAT.md` §6; their
fields are not repeated here. Section 13 states how a library symbol becomes a placed component (`SCHDOC-FORMAT.md` §7).

`.SchLib` is not the integrated library (`.IntLib`, specified in `INTLIB-FORMAT.md`), the database library (`.DbLib`)
or the library package (`.LibPkg`, specified in `LIBPKG-FORMAT.md`); those are separate formats and out of scope of this
document.

### 1.1 Overview

A `.SchLib` file holds a list of **components** (symbols; an Altium Designer *component* may have several *parts*
(units) and several display modes, §9). It is an OLE2 / Compound File Binary file (§2) with this structure:

```
FileHeader                       library header: one text record (§4), lists every component
Storage                          embedded images, same format as `SCHDOC-FORMAT.md` §2.5
SectionKeys                      only when a component name is longer than 31 characters (§2.3)
<component storage 1>/Data       the component's records (§5): text records and binary pin records
<component storage 1>/Pin…       pin auxiliary streams (§8), only when needed
<component storage 2>/Data
…
```

Each component is a **storage** (a directory in the compound file) named after the component, holding one `Data`
stream with the same kind of records as a sheet's `FileHeader` stream (`|KEY=VALUE|…` text records, with `RECORD=1` the
component), except that pins are **binary** records (§7), and some per-pin data lives in side streams (§8).

### 1.2 Conventions

**Requirement keywords.** The key words MUST, MUST NOT, REQUIRED, SHALL, SHALL NOT, SHOULD, SHOULD NOT,
RECOMMENDED, MAY and OPTIONAL are to be interpreted as described in RFC 2119.

**Informative notes.** Paragraphs and table cells beginning "NOTE:" are informative, as is any statement qualified by
"probably"; they describe a probable interpretation that is not part of the specification.

**Altium-written files.** Statements about what Altium Designer writes apply to files saved by Altium Designer. Files
written by other tools may differ. Typical signs of another writer: a header `UniqueID` that is not 8 letters A–Z
(e.g. `ABCD1234`), a binary pin record whose first four bytes are not `02 00 00 00`, keys in an order that Altium
Designer never writes, and files that carry no `Storage` stream.

**Numbers and units.** Coordinates are in DXP units (1 unit = 10 mil = 0.254 mm) unless stated otherwise (`SCHDOC-FORMAT.md` §4.2);
binary pin coordinates are whole units, their fractions are in the `PinFrac` stream (§8.2). Byte values are hexadecimal
with a `0x` prefix or in `XX XX` form. "cp1252" is the Windows ANSI code page 1252. All multi-byte integers in binary
structures are little-endian.

**Indices.** The **record index** of a `Data` stream counts its records from 0; record 0 is the component record
(`RECORD=1`). `OwnerIndex` values in a `Data` stream are record indices (§5.2). The **pin index** counts only the pin
records of one `Data` stream, from 0 (§8).

**Notation.** `<n>` in a key name stands for a decimal number without leading zeros, starting at 0 (`LibRef<n>` =
`LibRef0`, `LibRef1`, …) unless stated otherwise.

**Normative references.** RFC 2119; the compound file format ([MS-CFB]); zlib (RFC 1950) and deflate (RFC 1951);
UTF-16LE and UTF-8 (Unicode); Windows ANSI code pages; `SCHDOC-FORMAT.md`.

**Citations.** Other specifications of this set are cited by file name, e.g. `SCHDOC-FORMAT.md` §6.1.

### 1.3 Conformance

* A **conforming reader** MUST read every binary library file of every era in §1.4 without loss and MUST follow §15.
* A **conforming writer** MUST produce files that Altium Designer 26 opens without complaint, with every component and
  every pin present and unchanged; the minimum is defined in §14.1. A writer SHOULD also reproduce Altium Designer's own
  byte layout (key spelling, key order, §14.3) so that its files compare cleanly with files re-saved by Altium Designer.
* Writers SHOULD target the **MinorVersion 9** dialect (§1.4), which Altium Designer 26 writes.

### 1.4 Versions and eras

The library header carries the same two markers as a sheet header (`SCHDOC-FORMAT.md` §1.4): `MinorVersion` and the
**key-case style** (upper-case keys versus mixed case). Library files use the era labels of `SCHDOC-FORMAT.md` §1.4,
with the same boundaries:

| Era | Header keys | `MinorVersion` | Header `UniqueID` | Root CLSID | Altium Designer releases (approximate) |
|---|---|---|---|---|---|
| E0 | `HEADER`, `WEIGHT` (UPPER) | absent or 1 | no | zero | DXP 2004 … Altium Designer 10/13 |
| E1 | UPPER | 2 | yes | zero | Altium Designer 13 … 18 |
| E2 | `Weight`, `UniqueID` (mixed) | 2 | yes | random GUID | Altium Designer 19 … 21 |
| E3 | mixed | 3, 4, 6, 7, 8, 9 | yes | random GUID (zero in some third-party files, §2.2) | Altium Designer 21 … 26 |

* `MinorVersion=1` is known only in library headers, not in sheets; such files belong to E0. Unlike E0 files without
  `MinorVersion`, their records carry `IndexInSheet` (§5.4, §6).
* Altium Designer 26 writes `MinorVersion=9` into a `.SchLib`; this differs from the `.SchDoc`, which it writes with
  `MinorVersion=13` (`SCHDOC-FORMAT.md` §1.4). A library's `MinorVersion` and the `MinorVersion` of the records it contains are not
  tied to each other: the records inside a `Data` stream follow the key-case of the header.
* Key case does not mix inside one file's header and `Data` streams in Altium-written files.
* A reader detects the era from the header: no `MinorVersion` or `MinorVersion=1` → E0; `MinorVersion=2` with
  `WEIGHT` → E1, with `Weight` → E2; `MinorVersion ≥ 3` → E3. It MUST accept all eras.
* Differences that matter to readers: E0 and E1 write all keys in upper case (`LIBREFERENCE`, `OWNERPARTID`,
  `LOCATION.X`); E1 and later write a `%UTF8%` twin for every value with a character above `~` (U+007E)
  (`SCHDOC-FORMAT.md` §4.6), while E0 files hold such text as bare ANSI; the pin auxiliary streams `PinSymbolLineWidth`
  and `PinPackageLength` are written for **every** pin in many files of `MinorVersion` 1 and 2 (E0 to E2); E3 files
  hold entries only for pins with a non-default value (§8.3, §8.4).

---

## 2. Container

### 2.1 Compound file header

Every Altium-written library is a compound file (OLE2/CFB) with the header of `SCHDOC-FORMAT.md` §2.1: signature
`D0 CF 11 E0 A1 B1 1A E1`, header CLSID zero, version 3 (512-byte sectors), mini-sector size 64, mini-stream cutoff 4096.
Streams smaller than 4096 bytes live in the mini stream. Readers MUST follow the DIFAT and FAT chains; the on-disk
sector layout carries no meaning.

### 2.2 Directory and stream inventory

Root entry, then streams and storages. All entries are direct children of the root, except the per-component streams,
which are children of the component's storage. No deeper nesting occurs.

| Entry | Kind | Present | Content |
|---|---|---|---|
| `FileHeader` | stream | always | library header (§4) |
| `Storage` | stream | normally; missing in some old files | embedded images (§2.4); 25 bytes when empty (`|HEADER=Icon storage` + NUL) |
| `SectionKeys` | stream | when needed | name map for components with names of 31 characters or more (§2.3) |
| `<name>` | storage | one per component | the component (§2.3, §5) |
| `<name>/Data` | stream | every component storage | component records (§5) |
| `<name>/PinFrac` | stream | when needed | pin coordinate fractions (§8.2) |
| `<name>/PinSymbolLineWidth` | stream | when needed | pin symbol line width (§8.3) |
| `<name>/PinPackageLength` | stream | when needed | pin package length (§8.4) |
| `<name>/PinTextData` | stream | when needed | custom pin text position and font (§8.5) |
| `<name>/PinWideText` | stream | when needed | full Unicode pin text (§8.6) |
| `<name>/PinFunctionData` | stream | when needed | alternate pin functions (§8.7) |
| `<name>/PinMiscData`, `<name>/PinVerticalMarginData` | stream | MinorVersion 9 files | pair swap id; vertical text margins (§8.8, §8.9) |
| `<alias>/Redirection` | storage + stream | when the library has aliases | alias entry of a component (§12) |
| `\x01Sh33tJ5` | stream | third-party files only | 4 bytes `37 32 36 32` (ASCII `7262`). **Not written by Altium Designer**: it is a placeholder stream that a third-party compound-file library adds to every container it creates, so a file that holds it was written by another tool. Readers MUST ignore it; Altium Designer drops it on save (§14.2) |

* The stream order inside the file is the order in which the writer created the directory entries: Altium Designer
  writes `FileHeader`, then for each component in header order its storage with `Data` and the side streams, then
  `SectionKeys` (when present), then `Storage`. Directory order carries no meaning (§15).
* **Root CLSID**: E2 and E3 files carry a random GUID per file; E0 and E1 files have zero. Altium Designer 26
  writes a random CLSID. It carries no meaning.
* No stream written by Altium Designer is 0 bytes.

### 2.3 Component storage names and `SectionKeys`

A compound-file entry name is at most 31 UTF-16 code units. A component name (`LibReference`) can be longer (the
Altium Designer user interface allows hundreds of characters), and it may contain characters a compound-file name
cannot hold. The **storage name** of a component is therefore derived from its name:

1. Replace every `/` by `_` (e.g. `PART/A` → `PART_A`). Other replacements: §2.3.1.
2. If the result is 31 characters or longer, truncate it to its first 31 characters, and list the component in
   `SectionKeys` (names of exactly 31 characters are listed too).
3. Names are compared case-insensitively when a storage is looked up (compound files compare names case-insensitively).

`SectionKeys` is one text record (flags 0, NUL-terminated) of the form

```
|KeyCount=2|LibRef0=<full component name>|SectionKey0=<storage name>|LibRef1=…|SectionKey1=…
```

with mixed-case keys. `LibRef<n>` is the component's `LibReference` as in the header; `SectionKey<n>` is the storage
name actually used. The stream exists only when at least one component needs it. A reader finds the storage of header
entry `LibRef<n>` by: `SectionKeys` entry with that `LibRef`, else the name with `/` replaced by `_`, truncated to 31
characters. Components whose name is shorter than 31 characters have no `SectionKeys` entry in Altium-written files; a
`SectionKeys` entry whose key equals the name occurs in files written by other tools and MUST be accepted.

#### 2.3.1 Characters replaced in storage names, collisions

When Altium Designer saves a library:

* In the storage name, `/ \ : ? * " < > !` and `|` are replaced by `_`. Kept as they are: space inside the name, `.`,
  `[`, `]`, `~`, digits, letters, non-ASCII letters (the file's ANSI code page). A trailing space of the component name
  is removed (`Tail ` is stored as `Tail` in both the header and the storage).
* The header `LibRef<n>` and `RECORD=1` `LibReference` keep the original characters (`x\y`, `"quo"`, `a<b>c`, `G!H`),
  except that the pipe `|` (which would break the key=value text) is stored with the pipe stand-ins of
  `SCHDOC-FORMAT.md` §4.7 in both places: byte 0x8E in the ANSI value and the broken bar `¦` (U+00A6) in its
  `%UTF8%` twin (`a|b` → `%UTF8%LibRef<n>=a¦b`, `LibRef<n>=a` 0x8E `b`).
* **Collisions lose data.** `x/y` and `x\y` both map to the storage `x_y`; `a:b` and `a|b` both map to `a_b`. Altium
  Designer writes one storage for each such group, holding the component added last, while the header still lists
  every component. A writer MUST NOT rely on Altium Designer to detect this: make the storage names distinct. When
  Altium Designer loads such a library it shows no message and loads one component per storage (the one whose
  `RECORD=1` the storage holds); the header entries without a storage of their own are dropped, and a save writes one
  header entry per storage.
* Names that differ only in case: Altium Designer makes a library reference unique (case-insensitively) with a `_<n>`
  suffix on the **earlier** component (adding `DUPcase` and then `dupcase` gives `DUPcase_1` and `dupcase`).
* Names of 31 characters or more get a `SectionKeys` entry, including the 31-character ones. Long names (255, 256, 300,
  1 000 characters) are kept whole in the header `LibRef<n>`, in the `SectionKeys` `LibRef<n>` and in `LibReference`;
  the storage name and `SectionKey<n>` are the first 31 characters. There is no length limit below 1 000 characters.
* Non-ASCII names: a name with a character outside the ANSI code page (e.g. U+0087 on cp1252) is written with `?` in
  the ANSI header `LibRef<n>` and `LibReference`, each with its `%UTF8%` twin (`%UTF8%LibRef<n>` in the header and in
  `SectionKeys`, `%UTF8%LibReference`); the storage name holds the character itself (the compound-file directory is
  UTF-16). Names with cp1252 letters (`©`, `±`, `¼`) are twinned the same way and stored in the storage name as they
  are. A long name with such letters gets a `SectionKeys` entry like any name of 31 or more characters.
* Storage names that collide only after truncation to 31 characters are made unique by Altium Designer: the later
  components get the first 30 characters followed by the counter `1`, `2` … (`E×31+"1"` → `E×31`, `E×31+"2"` →
  `E×30+"1"`, and `E×31` → `E×30+"2"`). The `SectionKey<n>` of each entry names the storage actually used.
* In `SectionKeys` the key keeps the original characters while the storage has the replacement: for the name
  `F×30!` the key is `F×30!` but the storage is `F×30_`. A reader MUST apply the replacement of step 1 to a
  `SectionKey` value before looking the storage up, or match storages after replacement.
* The order of the components in a saved library follows the rule of §14.2, not the order in which they were added.

### 2.4 `Storage` stream: embedded images

The `Storage` stream of a library has exactly the layout of `SCHDOC-FORMAT.md` §2.5: header `|HEADER=Icon storage` (+ `|Weight=N`
when N > 0) and N image records (flags 1, tag `0xD0`, name, zlib stream, BMP data). Images are referenced by the
`FileName` of `RECORD=30` records in component `Data` streams; an image name may be an absolute path. The stream is
empty (25 bytes) in most libraries; a file without a `Storage` stream MUST be treated as "no images".

### 2.5 Files named `.SchLib` that are not binary libraries

Not every file named `.SchLib` is a compound file. A reader MUST check the first 8 bytes:

| Content | How to recognise |
|---|---|
| Local-history backups (`<name>.~(<n>).SchLib`) | ZIP archives, start `PK 03 04` |
| ASCII form | starts `|HEADER=Protel for Windows - Schematic Library Editor Ascii File Version 5.0`; one text record per line, **pins as text records** (`RECORD=2` with `PINCONGLOMERATE`, `LOCATION.X`); no `UniqueID`, no `Storage`; keys UPPER. Whether Altium Designer reads such a file is not specified (§16) |
| Protel 99 SE-era binary library | starts `Protel for Windows - Schematic Library Editor Binary File Version 1.2 - 2.0` with a length byte (`4B`); not an OLE file. Out of scope |

A reader MUST report an error for a `FileHeader` stream that does not start with `|HEADER=`.

---

## 3. Framing and encoding

### 3.1 Record framing

Every stream uses the framing of `SCHDOC-FORMAT.md` §3.1, `Storage` included (its image records are binary records,
below):

```
record := [u24 payload_length][u8 flags][payload]
stream := record*
```

* **flags = 0**: text record. The payload is `|KEY=VALUE|KEY=VALUE…` and ends with exactly one NUL byte that is
  counted in `payload_length` (`SCHDOC-FORMAT.md` §3.2). The component's `Data` stream, `FileHeader`, `SectionKeys` and the header
  record of every auxiliary stream use text records.
* **flags = 1**: binary record. In `Data` streams only the **pin** (§7) is binary (§7.2 covers damaged first bytes). In
  the auxiliary streams (§8) every record after the header is binary with flags 1. `Storage` records are binary with
  flags 1 as in `SCHDOC-FORMAT.md` §2.5.
* A `FileHeader` with flags other than 0 does not occur in Altium-written files.
* The length is a genuine 24-bit value (`SCHDOC-FORMAT.md` §3.1).

### 3.2 Text payload and values

The payload syntax, the value types, the coordinate-with-`_Frac` encoding, the `%UTF8%` twin keys, the pipe stand-ins
and the `~` escapes are those of `SCHDOC-FORMAT.md` §3.2 and §4. In particular:

* keys of E0 and E1 files are upper case, those of later files mixed case (§1.4);
* a value with a character above `~` (U+007E) has a `%UTF8%<Key>` twin followed by an ANSI `<Key>` (E1 and later);
* a coordinate is `<Key>` (whole units) + `<Key>_Frac` (1/100 000 unit) for `Location.X`, `Corner.X`, `X<n>`, …

### 3.3 Binary strings

Binary structures use **Pascal strings**: `u8 length` followed by `length` bytes in the ANSI code page of the writing
machine (cp1252 on Western systems; others such as GBK occur). The text is not NUL-terminated. Altium Designer writes at
most 254 characters (§7.3); the complete text is then in `PinWideText` (§8.6).

### 3.4 Auxiliary stream framing

Every auxiliary stream of §8 has this form:

```
header record  (flags 0):  |HEADER=<StreamName>|Weight=<N>      N omitted when 0 (§8.1)
entry records  (flags 1):  u8  0xD0                          tag (the ASCII form calls it BINARY=208)
                           u8  name_len
                           name_len bytes   decimal pin index, ASCII, no leading zeros
                           u32 zlen         compressed length (== remaining payload length)
                           zlen bytes       zlib stream (RFC 1950), usually 78 9C
```

The entry's **name is the 0-based pin index** (§1.2) of the pin it describes (e.g. names `5` and `16` for the pins that
are 6th and 17th among the pins of the `Data` stream). Altium Designer writes the entries in ascending index order, each
index at most once. The decompressed payload is a *managed text* value (§3.5) or a fixed binary layout (`PinFrac`,
`PinTextData`), per stream.

Tolerance of Altium Designer on load; in every case the library loads without a message and a save writes the
canonical form:

* Entries in descending index order, or one index twice: the pins load unchanged; the save writes ascending order, one
  entry per index.
* An entry whose index names no pin: ignored, dropped on save.
* A damaged zlib stream (incomplete deflate data whose Adler-32 does not match): no error. The pin takes the bytes the
  inflater produces, so a field that runs into the damage comes out as garbage (§8.2). Altium Designer does not check
  the stream's checksum; a reader SHOULD report such an entry rather than trust it.
* Payloads shorter or longer than the layout: §8.2, §8.5.

### 3.5 Managed text values

`PinSymbolLineWidth`, `PinPackageLength`, `PinWideText`, `PinFunctionData`, `PinMiscData` and `PinVerticalMarginData`
entries decompress to

```
i32 byte_length          length of the text that follows, in bytes
byte_length bytes        UTF-16LE text, no terminator, of the form |KEY=VALUE|KEY=VALUE…
```

The keys are upper case in every era (§8).

---

## 4. Library header (`FileHeader`)

The stream holds **one** text record, the library header; there are no other records. It plays the role of the sheet
record of a `.SchDoc` for the document-level settings, and it carries the component directory.

### 4.1 Key order (E3)

`HEADER, Weight, MinorVersion, UniqueID, FontIdCount, {Size<k>, [Rotation<k>], [Underline<k>], [Italic<k>], [Bold<k>],
[StrikeOut<k>], [%UTF8%FontName<k>], FontName<k>}…, UseMBCS, IsBOC, SheetStyle, BorderOn, SheetNumberSpaceSize, AreaColor, SnapGridOn,
SnapGridSize, [SnapGridSize_Frac], VisibleGridOn, VisibleGridSize, [VisibleGridSize_Frac], CustomX, [CustomX_Frac],
CustomY, [CustomY_Frac], UseCustomSheet, ReferenceZonesOn, Display_Unit, CompCount, {LibRef<n>, [CompDescr<n>],
PartCount<n>, [AliasCount<n>, Comp<n>Alias<m>…]}…, [AlwaysShowCD]`. The font table is the font table of a sheet, with
the per-font key order of `SCHDOC-FORMAT.md` §6.31.2 (`Size, Rotation, Underline, Italic, Bold, StrikeOut, FontName`,
each flag written only when set); libraries of every era use that order. Readers MUST read the table by
key name and number, in any order. Keys in E0 and E1 are upper case, with the same order.

### 4.2 Keys

| Key | Type | Meaning |
|---|---|---|
| `HEADER` | str | `Protel for Windows - Schematic Library Editor Binary File Version 5.0` (the ASCII form says `Ascii`) |
| `Weight` | int | **1 + total number of records in all component `Data` streams**. Not a count of header records. Files of other writers may hold other values; see §14.2 for what Altium Designer does with a wrong value |
| `MinorVersion` | int | §1.4; absent in E0 |
| `UniqueID` | 8 letters | library id (A–Z); absent in E0 |
| `FontIdCount` | int | number of fonts in the font table; `Size<k>`, `FontName<k>` … follow for k = 1… (1-based) |
| `Size<k>`, `FontName<k>`, `Italic<k>`, `Bold<k>`, `Underline<k>`, `StrikeOut<k>`, `Rotation<k>` | | font table of the library: the fonts `FontID` of the records of all components refer to (`SCHDOC-FORMAT.md` §6.31.2). `FontID` refers to the **library's** table |
| `UseMBCS` | bool | `T` |
| `IsBOC` | bool | normally `T` (`SCHDOC-FORMAT.md` §4.2) |
| `SheetStyle` | enum | normally 9; 4 and 6 occur (`SCHDOC-FORMAT.md` §6.31.3) |
| `BorderOn`, `SnapGridOn`, `VisibleGridOn`, `UseCustomSheet`, `ReferenceZonesOn` | bool | `T` |
| `SheetNumberSpaceSize` | int | 12 or 4 |
| `AreaColor` | colour | normally `16317695`; `16777215` occurs |
| `SnapGridSize`, `VisibleGridSize` | coord | grid in DXP units (e.g. 10 = 100 mil), optional `_Frac` |
| `CustomX`, `CustomY` | coord | custom sheet size (typically 18 000) |
| `Display_Unit` | enum | 0, 1, 2, 3 or 4 (`SCHDOC-FORMAT.md` §6.31, unit system) |
| `CompCount` | int | **number of components**: equals the number of component storages (exceptions and Altium Designer's handling: §14.2) |
| `LibRef<n>` | str | name of component n (0-based, the `LibReference` of its `RECORD=1`) |
| `CompDescr<n>` | str | component description; present only when the component has one. `%UTF8%CompDescr<n>` twin |
| `PartCount<n>` | int | `PartCount` of the component record (= number of parts + 1, §9) |
| `AliasCount<n>`, `Comp<n>Alias<m>` | int/str | aliases of component n (§12) |
| `AlwaysShowCD` | bool | optional; its meaning is not specified (§16) |
| `DocumentBorderStyle` | int | optional; value 1 |
| `ShowHiddenPins`, `ReleaseVaultGUID` | | optional, rare |

The header carries no component positions in a drawing, no sheet size beyond `CustomX/Y` and none of the sheet
options a `.SchDoc` header has (`HotSpotGrid…`, `TitleBlockOn`, …): the library has one fixed editor sheet.

Example (Altium Designer 26): `|HEADER=Protel for Windows - Schematic Library Editor Binary File Version
5.0|Weight=169|MinorVersion=9|UniqueID=ABCDEFGH|FontIdCount=4|Size1=10|FontName1=Times New Roman|…|CompCount=3|
LibRef0=SYMBOL_A|CompDescr0=…|PartCount0=2|LibRef1=SYMBOL_B|…`.

---

## 5. Component storage (`Data` stream)

### 5.1 Records

The `Data` stream is a list of records with **no header record** (the first record is the component, §6). Text records
are as in a sheet. The record ids that occur in a library:

| `RECORD` | Object | Specified in |
|---|---|---|
| 1 | Component (first record of each stream) | §6, `SCHDOC-FORMAT.md` §6.1 |
| 2 | Pin, **binary** | §7 (the text form, `SCHDOC-FORMAT.md` §6.2, occurs only in the ASCII form, §2.5, and as writer input, §14.1) |
| 3 | IEEE symbol | `SCHDOC-FORMAT.md` §6.3 |
| 4 | Label | `SCHDOC-FORMAT.md` §6.4 |
| 5 | Bezier | `SCHDOC-FORMAT.md` §6.5 |
| 6 | Polyline | `SCHDOC-FORMAT.md` §6.6 |
| 7 | Polygon | `SCHDOC-FORMAT.md` §6.7 |
| 8 | Ellipse | `SCHDOC-FORMAT.md` §6.8 |
| 9 | Pie | `SCHDOC-FORMAT.md` §6.9 |
| 10 | Rounded rectangle | `SCHDOC-FORMAT.md` §6.10 |
| 11 | Elliptical arc | `SCHDOC-FORMAT.md` §6.11 |
| 12 | Arc | `SCHDOC-FORMAT.md` §6.12 |
| 13 | Line | `SCHDOC-FORMAT.md` §6.13 |
| 14 | Rectangle | `SCHDOC-FORMAT.md` §6.14 |
| 28 | Text frame | §5.1, `SCHDOC-FORMAT.md` §6.28 |
| 30 | Image | `SCHDOC-FORMAT.md` §6.30 |
| 34 | Designator | §10, `SCHDOC-FORMAT.md` §6.34 |
| 41 | Parameter (incl. Comment) | §10, `SCHDOC-FORMAT.md` §6.41 |
| 44 | Implementation list | §11, `SCHDOC-FORMAT.md` §6.44 |
| 45 | Implementation (model link) | §11, `SCHDOC-FORMAT.md` §6.45 |
| 46 | Map-definer list | §11, `SCHDOC-FORMAT.md` §6.46 |
| 47 | Map definer | §11, `SCHDOC-FORMAT.md` §6.47 |
| 48 | Implementation parameters | §11, `SCHDOC-FORMAT.md` §6.48 |

No other record id is known in an Altium-written library. The sheet-only records (wires, ports, power ports, net
labels, junctions, sheet symbols, notes, hyperlinks) do not occur in a library; a reader MAY treat them as unknown records
and preserve them. A component MAY own text frames (`RECORD=28`): Altium Designer 26 writes each as a text record of
the component's `Data` stream with the keys and key order of a sheet text frame (`SCHDOC-FORMAT.md` §6.28), owned
implicitly like the other graphics (§5.2), with `IsNotAccesible=T`, `IndexInSheet`, `OwnerPartId` and
`OwnerPartDisplayMode` as for a rectangle, and a `UniqueID`; its `FontID` refers to the library's font table (§4.1).
Placing the component copies each text frame as a child of the placed part (§13). Text records of unknown id MUST be preserved by a pass-through writer (§14.5).

### 5.2 Ownership: `OwnerIndex` and the implicit owner

* The component (record 0) owns its graphics, pins, designator, comment and parameters **implicitly**: these records
  carry **no `OwnerIndex`**.
* A record that belongs to another record carries `OwnerIndex=<record index of the owner>` with the index counted in the
  `Data` stream, unlike a sheet where `OwnerIndex` counts objects after the header (`SCHDOC-FORMAT.md` §5.2):

| Record | `OwnerIndex` refers to |
|---|---|
| `41` parameter of a pin (`Name=HiddenNetName`, …) | the pin record (binary pin counted as one record) |
| `41` parameter of an implementation | the `48` record |
| `45` implementation | the `44` record |
| `46`, `48` | the `45` record |
| `47` map definer | the `46` record |
| `44` | the component, `OwnerIndex=0` — usually absent |

* An owner always precedes its children.
* Because pins are binary records, the **pin has no `OwnerIndex`**; pin children (`41`) point at it by record index
  (e.g. `RECORD=41|OwnerIndex=8` where record 8 is the pin).

### 5.3 Record order

In Altium-written files, children appear in the order in which the objects were created in the library editor. There
is no fixed ordering of graphics, pins and parameters. What is constant:

* record 0 is the component;
* the implementation list `44` comes **after** all graphics, pins, parameters, the designator and the comment, and is
  followed by its tree (`45`, `46`, `47`, `48`, `41` children), depth-first in creation order (the sequence of the
  first implementation is `44, 45, 46, 48`, then possibly `47`s between `46` and `48`);
* the designator (`RECORD=34`) and the comment (`RECORD=41`, `Name=Comment`) are written after the graphics and pins
  and before `44`; other parameters may stand between them (e.g. parameters first, then pins and graphics, then
  designator and comment);
* a pin's own children (`41`) follow the pin immediately.

A new, empty library component has exactly the records `1`, `34`, `41` (`Name=Comment`), `44` (Altium Designer 21
writes header `PartCount=1`; Altium Designer 26 writes `PartCount=2` and the other keys of §9).

### 5.4 `IndexInSheet`

`IndexInSheet` is written on graphics and parameters as in a sheet (`SCHDOC-FORMAT.md` §5.3): the position of the object among the
component's children counted in creation order, **with pins occupying a slot but never writing the key**; designator and
comment write `IndexInSheet=-1` and `OwnerPartId=-1`. Readers SHOULD NOT depend on the value; whether Altium Designer
renumbers it on save is not specified (§16).

### 5.5 `UniqueID`

The component record and its parameters carry a `UniqueID` (`SCHDOC-FORMAT.md` §5.6) in every era; the designator
carries one in E1 and later, and graphics carry one in E3 and in some older files. Most ids are 8 letters; GUIDs occur.
Placing a part through the scripting interface of Altium Designer 26 keeps these ids on the placed component and its
children; pins, which have no id in a library, get new ids (§13; other ways of placing: §16). The `UniqueID` of a library component is **not** the library's `UniqueID`.

---

## 6. Component record (`RECORD=1`) in a library

The first record of every `Data` stream. Its keys are the keys of `SCHDOC-FORMAT.md` §6.1, restricted to what a library can know;
the field meanings are those of `SCHDOC-FORMAT.md` §6.1. What differs (upper-case and mixed-case spellings alike):

* No placement keys: `Orientation`, `IsMirrored`, `UnionIndex` never occur; `Location.X/Y` and `DisplayMode` occur only
  in old files and are 0. A library component has no position.
* `IndexInSheet=-1` and `OwnerPartId=-1` where written (`IndexInSheet` is absent in E0 files without `MinorVersion`).
* `LibraryPath=*`, `SourceLibraryName=*`, `SheetPartFileName=*`, `TargetFileName=*`: value `*` in every component that
  was created in the library editor. A component that was copied from a vault, a database or another library keeps its
  source: `SourceLibraryName` of the source (e.g. a workspace name), `DesignItemId`, `VaultGUID`, `ItemGUID`,
  `RevisionGUID`, `SymbolVaultGUID`, `SymbolItemGUID`, `SymbolRevisionGUID`; Altium Designer keeps them on save.
* `UniqueID`, `AreaColor=11599871`, `Color=128` (the defaults of `SCHDOC-FORMAT.md` §6.1), `PartIDLocked` (`T` or `F`).
* `CurrentPartId` is normally 1; other values (2 … 10) are the part that was selected in the editor when the library
  was saved. The value does not affect which parts exist (§9).
* `DisplayModeCount` = 1 or 2 (§9.3). `PartCount` = number of parts + 1 (§9.1).
* `AllPinCount`: number of **distinct pin designators** among the pins of display mode 0 (`SCHDOC-FORMAT.md` §6.1); absent in the
  oldest files and for pinless components.
* `ComponentDescription` (with `%UTF8%` twin; present only when non-empty), `DesignItemId` (optional; equal to
  `LibReference` in Altium-written libraries), `DatabaseTableName`, `NotUseDBTableName`, `ComponentKind`,
  `ComponentKindVersion2`, `ShowHiddenPins`, `PinsMoveable`, `DesignatorLocked`, `AliasList` (E0 and E1) as in `SCHDOC-FORMAT.md` §6.1.
* The header repeats three of the component's values: `CompDescr<n>` = `ComponentDescription`, `PartCount<n>` =
  `PartCount`, `LibRef<n>` = `LibReference`. Some third-party writers omit `CompDescr<n>`. When they disagree: §14.2.

Key order (E2 and E3; optional keys in brackets): `RECORD, LibReference, [ComponentDescription], PartCount,
DisplayModeCount, IndexInSheet, OwnerPartId, CurrentPartId, [LibraryPath], SourceLibraryName, [DatabaseTableName],
[SheetPartFileName], TargetFileName, UniqueID, AreaColor, Color, PartIDLocked, [DesignItemId], [VaultGUID, ItemGUID,
RevisionGUID, SymbolVaultGUID, SymbolItemGUID, SymbolRevisionGUID], [AllPinCount], [ComponentKind…]`. The positions of
`OverideColors`, `PinColor`, `DesignatorLocked`, `PinsMoveable`, `NotUseDBTableName`, `AliasList` follow `SCHDOC-FORMAT.md` §6.1.
E0 and E1 files use the same order in upper case, in some files without `IndexInSheet`. Altium Designer 26 writes
`LibraryPath=*`, `SourceLibraryName=*`, `SheetPartFileName=*`, `TargetFileName=*` for a new component.

---

## 7. Pin (binary record, `RECORD=2` in a library)

### 7.1 Layout

A pin in a `Data` stream is a record with flags 1 and this payload (offsets from the start of the payload; the frame of
§3.1 precedes it):

| Offset | Size | Field | Meaning |
|---|---|---|---|
| 0 | 4 | `RecordType` | i32 = 2 (§7.2 for other values) |
| 4 | 1 | reserved | 0 |
| 5 | 2 | `OwnerPartId` | i16: part 1… (§9); −1 and 0 occur |
| 7 | 1 | `OwnerPartDisplayMode` | 0 normal, 1 alternate (§9.3) |
| 8 | 1 | `SymBol_InnerEdge` | IEEE decoration, `SCHDOC-FORMAT.md` §6.2 |
| 9 | 1 | `SymBol_OuterEdge` | idem |
| 10 | 1 | `SymBol_Inner` | idem |
| 11 | 1 | `SymBol_Outer` | idem |
| 12 | 1+n | `Description` | Pascal string |
| … | 1 | `FormalType` | `TStdLogicState` (`SCHDOC-FORMAT.md` Appendix A.13): normally 1. The value 0 (Uninitialized) occurs only in mixed-case files (E2 and later), usually on every pin of a component; such components typically come from Altium's content server. Placed on a sheet, 0 is stored by omitting the key (`SCHDOC-FORMAT.md` §6.2) |
| … | 1 | `Electrical` | TPinElectrical (`SCHDOC-FORMAT.md` §6.2): 0 Input, 1 I/O, 2 Output, 3 Open Collector, 4 Passive, 5 HiZ, 6 Open Emitter, 7 Power |
| … | 1 | `PinConglomerate` | bit field of `SCHDOC-FORMAT.md` §6.2 (bits 0–1 direction, 0x04 hidden, 0x08 show name, 0x10 show designator, 0x20 not accessible, 0x40 graphically locked) |
| … | 2 | `PinLength` | i16, whole DXP units |
| … | 2 | `Location.X` | i16, whole DXP units (the **body end** of the pin) |
| … | 2 | `Location.Y` | i16 |
| … | 4 | `Color` | i32 colour of the pin line, COLORREF (`0x00BBGGRR`, low byte red; `SCHDOC-FORMAT.md` §4.1); 0 = black, the default. A non-zero value is a user-set pin colour; it usually repeats the colour of the component's own graphics (e.g. pins and lines both 16711680, blue) |
| … | 1+n | `Name` | Pascal string |
| … | 1+n | `Designator` | Pascal string (the pin number) |
| … | 1+n | `SwapIdPin` | Pascal string |
| … | 1+n | `SwapIDPart` | Pascal string: `<partSwapGroup>|&|<partPinSequence>` with a literal `|`, e.g. `A|&|1`; empty or `|&|` when unset; written bare `0` in old files |
| … | 1+n | `DefaultValue` | Pascal string; empty |

`PinConglomerate`: direction (bits 0–1) 0 right, 1 up, 2 left, 3 down as in `SCHDOC-FORMAT.md` §6.2; bit 0x40 is set
while the pin is graphically locked (`GraphicallyLocked`) and combines with the other bits; bit 0x80 is never set. The
IEEE decoration bytes hold only values of the legal sets of `SCHDOC-FORMAT.md` §6.2.

The record ends after `DefaultValue`: there are no trailing bytes. The minimum length is 31 bytes (all strings empty).
Example (Altium Designer 26, pin `IN_A`), 40 bytes:
`02000000 00 0100 00 00 01 03 00 00 01 00 3A 1400 0000 F6FF 00000000 04 "IN_A" 01 "1" 00 03 "|&|" 00` = type 2,
reserved 0, part 1, mode 0, symbols (inner edge 0, outer edge 1, inner 3, outer 0), description empty, FormalType 1,
Electrical 0, conglomerate 0x3A, length 20, X 0, Y −10, colour 0, name `IN_A`, designator `1`, swap group empty, swap
part `|&|`, default empty.

The values of the fields have the same meaning as the like-named keys of a pin on a sheet (`SCHDOC-FORMAT.md` §6.2). The
differences:

* coordinates and the length are **whole units**: the fractions are in `PinFrac` (§8.2);
* `Name`, `Designator`, `Description`, `SwapIdPin`, `SwapIDPart` are limited to 254 characters in this record (§7.3);
* the pin's custom name/designator position, font and colour are **not** here but in `PinTextData` (§8.5), the pin's
  symbol line width in `PinSymbolLineWidth` (§8.3), its package length in `PinPackageLength` (§8.4), its pair swap id in
  `PinMiscData` (§8.8), alternate functions in `PinFunctionData` (§8.7);
* a hidden pin's net name (`HiddenNetName`) and other pin parameters are `41` records that follow the pin (§5.2);
* `PinPropagationDelay`, `UniqueID` and the `PinUniqueId` parameter of a sheet pin are **not stored** in the library;
  Altium Designer adds them when the part is placed (`SCHDOC-FORMAT.md` §6.2). No library pin has a `UniqueID`.

### 7.2 Damaged and foreign pin records

* Some third-party writers (whose headers carry a digit in `UniqueID`) write pin records whose first four bytes are
  `02` followed by three non-zero bytes (e.g. `02 30 14 00`); the rest of the record is a normal pin. A reader SHOULD
  use only the first byte as the record type.
* A pin record shorter than 31 bytes, or whose strings overrun the record, is damaged and a reader MUST stop reading
  that stream and report it.

### 7.3 String length and wide text

A Pascal string is at most 255 bytes. Altium Designer writes at most **254** characters and truncates longer values (e.g.
`Name`); the untruncated Unicode text is then in `PinWideText` (§8.6). For example, a pin name of 25 092 characters is
stored as its first 254 characters in the record and in full in `PinWideText`. When a pin's text is not representable
in the writer's ANSI code page, `PinWideText` also holds it (e.g. `NAME=中文`; §8.6). A reader that wants the correct
text uses `PinWideText` where present, else decodes the Pascal string in the file's ANSI code page (§3.3).

### 7.4 Pin ordering and index

The pin index is the position of the pin among the binary records of its `Data` stream, counting from 0. It is the key
of all auxiliary streams (§3.4). Pins of every part and display mode are in the same list.

---

## 8. Pin auxiliary streams

Per-pin data that the binary record has no room for is in side streams in the component's storage. All have the framing
of §3.4. A stream exists only when at least one pin of the component has non-default data for it (except in files of `MinorVersion`
1 and 2, §8.3, §8.4), and has entries only for those pins. A reader MUST treat a missing stream, or a missing entry, as "all defaults".
A pass-through writer MUST keep streams it does not understand.

### 8.1 Header `Weight`

`|HEADER=<name>|Weight=<N>` with N = number of entries (mixed-case `Weight` in E2 and E3, `WEIGHT` in E0 and E1, as in the
file's key case). N is omitted when 0 in files written by Altium Designer; third-party files may write `Weight=0`.

### 8.2 `PinFrac` — fractional position and length

Entry payload (after inflation): exactly **12 bytes**:

| Offset | Size | Field | Meaning |
|---|---|---|---|
| 0 | 4 | `X_Frac` | i32: `Location.X` fraction in 1/100 000 unit |
| 4 | 4 | `Y_Frac` | i32: `Location.Y` fraction |
| 8 | 4 | `Length_Frac` | i32: `PinLength` fraction |

True value = whole part (from the pin record) + fraction / 100 000, same sign for both parts (`SCHDOC-FORMAT.md` §4.2). Example:
pin record `x=19, y=3, length=11`, `PinFrac` `990B0100 056E0100 CE3C0100` → x = 19.68505 (5.0 mm), y = 3.93701,
length 11.81102. An entry exists for a pin when any of the three fractions is non-zero; all three fields are written,
zeros included.

On load, Altium Designer reads an 8-byte payload with `Length_Frac` = 0 (the missing field reads as 0; the save
writes 12 bytes with a zero third field), and a 16-byte payload as its first 12 bytes (the extra bytes are dropped). A
fraction of 100 000 or more is carried into the whole part: a `Length_Frac` of 520 094 017 on a pin of whole length 20
gives `PinLength` 5220 with `Length_Frac` 94 017 (20 + 5 200.94017).

### 8.3 `PinSymbolLineWidth` — line width of the IEEE decorations

Managed text (§3.5): `|SYMBOL_LINEWIDTH=<n>` with n of enum TSize (0 smallest, 1 small, 2 medium, 3 large; `SCHDOC-FORMAT.md`
§6.2 `SymBol_LineWidth`).

* MinorVersion 1 and 2 files: an entry is written for **every** pin, whatever its value.
* MinorVersion ≥ 3 files: Altium Designer writes an entry **only for pins whose line width is not 0** (entry name = the
  pin's index, e.g. `|SYMBOL_LINEWIDTH=2`). Files of other writers may hold an entry for every pin.

Re-saving an old-era library (MinorVersion 1 or 2) in which every width is 0 deletes the stream. A writer SHOULD write
only the non-zero entries.

### 8.4 `PinPackageLength` — package length

Managed text (§3.5): `|PINPACKAGELENGTH=<n>` with n a decimal integer in units of 1/10 000 mil (100 mil is
`1000000`, 10 mm is `3937008`). This is the sheet value scaled by 100 000: a placed pin carries it as the key
`PinPackageLength` = n div 100 000 with `PinPackageLength_Frac` = n mod 100 000 (`SCHDOC-FORMAT.md` §6.2), and a
part copied from a sheet into a library stores the sheet value the same way.

* MinorVersion 1 and 2 files: an entry is often written for **every** pin, with the value 0.
* MinorVersion ≥ 3 files: Altium Designer writes an entry **only for pins whose package length is not 0**; the stream is
  absent when no pin has one. A writer SHOULD write only the non-zero entries.

### 8.5 `PinTextData` — custom name/designator position, font and colour

Binary entry payload: two blocks, **name block** then **designator block**, each

```
u8  Conglomerate            bit 0x01 custom position;  bit 0x02 rotation anchored to component;
                            bits 0x0C quarter turns (0..3 << 2);  bit 0x10 custom font and colour
[i32 Margin]                present if bit 0x01: distance in 1/100 000 DXP unit (500000 = 5 units = 50 mil)
[u16 FontID, i32 Color]     present if bit 0x10: font id (library font table, §4.2) and colour (COLORREF)
```

The value of `Conglomerate` is the value of `PinName_PositionConglomerate` / `PinDesignator_PositionConglomerate` of a
pin on a sheet (`SCHDOC-FORMAT.md` §6.2), and `Margin`/`FontID`/`Color` are `Name_CustomPosition_Margin`, `Name_CustomFontID`,
`Name_CustomColor` (and the `Designator_` twins). Known `Conglomerate` values include 0, 1, 5, 16, 17, 21 and 23 = 0x17
(position + anchor + 90° + font). Block sizes: 1, 5, 7 or 11 bytes; entry lengths 6 to 22 bytes. An entry is written
for a pin when at least one of the two blocks is non-zero. Example: `17 20A10700 0400 FF000000 | 01 E0930400` → name:
position+anchor+rotation+font, margin 5 units, font 4, colour 0x0000FF; designator: custom position only, margin 3
units.

A payload 2 bytes short of its layout loads in Altium Designer without a message; the missing bytes of the last field
read as 0 (the designator margin `E0 93 04 00`, 3 units, becomes `E0 93` = 37 856 = 0.37856 units), and the save writes
the full block.

### 8.6 `PinWideText` — full text of pin strings

Managed text with the keys `NAME`, `DESIG` (the designator), `DESCRIPTION`, `SWAPIDPART`…: the Unicode text of the
strings that the binary record cannot hold faithfully (longer than 254 characters or not in the ANSI code page).
Altium Designer writes an entry whenever a name or designator has 254 or more characters (the record then holds the
first 254) and when the name has characters outside the ANSI page (the record then holds the page's substitute
character). Examples: `|NAME=` + a 25 092-character name; `|NAME=中文`. A value may hold the pipe stand-in of older
releases (`SCHDOC-FORMAT.md` §4.7): `|SWAPIDPART=Ž&Ž` for a pin whose binary field holds `8E 26 8E` (bytes `8E` in cp1252 = `Ž`).

### 8.7 `PinFunctionData` — alternate pin functions

Managed text: `|PINDEFINEDFUNCTIONSCOUNT=<k>|PINDEFINEDFUNCTION1=<text>|…|PINDEFINEDFUNCTION<k>=<text>`; these
correspond to `PinDefinedFunctionsCount` / `PinDefinedFunction<n>` of `SCHDOC-FORMAT.md` §6.2. One entry per pin that has functions;
pins without functions have no entry. Example: a pin named `FN1/FN2/FN3` whose functions were taken from its
name has `PINDEFINEDFUNCTIONSCOUNT=3`, `PINDEFINEDFUNCTION1=FN1`, `…2=FN2`, `…3=FN3`; the pin name itself
stays the whole string. Whether and where a library stores the selected functions (`PinSelectedFunction<n>`) and
`HidePinNameAsFunction` is not specified (§16).

### 8.8 `PinMiscData` — pair swap id

Managed text: `|PAIRSWAPID=<text>` (the `SwapIdPair` of `SCHDOC-FORMAT.md` §6.2), e.g. `PAIRSWAPID=PR1`. Written by Altium
Designer 26; files with MinorVersion < 9 carry no `PinMiscData`.

### 8.9 `PinVerticalMarginData` — vertical text margins

Managed text: `|PINDESIGNATORVERTICALMARGIN=<n>|PINNAMEVERTICALMARGIN=<n>` (the `…_CustomPosition_VerticalMargin` of
`SCHDOC-FORMAT.md` §6.2). Written by Altium Designer 26 (values 0) for the pins that have an entry in `PinTextData`.

---

## 9. Parts and display modes

### 9.1 Parts

* `PartCount` in `RECORD=1` and in the header (`PartCount<n>`) is the **number of parts + 1** (single part → 2). Other
  values occur: `PartCount=1` with children `OwnerPartId=1`, `PartCount=2` in empty components, and `PartCount` larger
  than the parts in use.
* A child belongs to part `OwnerPartId` (1…PartCount−1); `OwnerPartId=-1` (or 0) means all parts: designator, comment and
  parameters (`41`) normally have `OwnerPartId=-1` (some components carry a part id, usually 1, on the comment and
  parameters; placement keeps it, `SCHDOC-FORMAT.md` §5.4); pins and graphics have a part id ≥ 1 (−1 occurs on pins).
* `CurrentPartId` is the part last shown in the editor (§6).
* No part-name field is specified; the user interface names the parts `Part A`, `Part B`…
* The parts are not ordered in any special way in the `Data` stream: all pins and graphics of all parts are mixed in
  creation order (e.g. the graphics and pins of part 2 interleaved with those of part 1).

### 9.2 Pin sharing across parts

A pin that is the same electrically in every part (power) is written once per part with the same designator, or once
with `OwnerPartId=0`. `AllPinCount` counts distinct designators (§6).

### 9.3 Display modes

`DisplayModeCount` = number of modes (normal + alternates). Children carry `OwnerPartDisplayMode` (text records: key
`OwnerPartDisplayMode`; pins: byte at offset 7); absent = 0. Alternate-mode children (mode ≥ 1) are present in the
stream for all parts (each part has a mode-0 and a mode-1 set of pins and body). A component with
`DisplayModeCount=1` can contain mode-1 children (`SCHDOC-FORMAT.md` §7.3). The designator, comment and parameters have no display
mode (they are shared).

---

## 10. Parameters, designator and comment

In a library component these records are the ones of `SCHDOC-FORMAT.md` §6.34 and §6.41, with these library specifics:

* `RECORD=34` Designator: `Text=U?` style prefix (e.g. `R?`, `U?`) — in a new component of older releases `Text=*`
  (the `*` means "not yet set"), `Name=Designator`, `ReadOnlyState=1`, `OwnerPartId=-1`, `IndexInSheet=-1`, `UniqueID`
  (E1 and later). `Location` is relative to the symbol origin (library coordinates). `Justification`, `Orientation`,
  `OverrideNotAutoPosition` as on a sheet (`SCHDOC-FORMAT.md` §6.34).
* `RECORD=41` Comment: `Name=Comment`, `Text=<comment text>` (default `*`; the component name for Altium-written
  components), also `OwnerPartId=-1` (normally, §9.1), `IndexInSheet=-1`.
* Other parameters (`Name=Manufacturer`, `Value`, …): `RECORD=41` with `OwnerPartId=-1` (normally, §9.1), `IsHidden=T` when hidden,
  `ParamType`, `ReadOnlyState`, `NotAutoPosition` …; user parameters appear before the designator (§5.3).
  The library parameters are copied to the placed component by Altium Designer (§13).
* Pin parameters (`41` after a pin): `HiddenNetName` and other names (`SCHDOC-FORMAT.md` §6.2, §6.41.2); a library has no
  `PinUniqueId` parameters (§7.1).
* `Text` may contain the placeholders `=Name`, `*`, `=Comment` (e.g. a comment `Text==<parameter name>` that refers to
  a parameter of the component); evaluation is a sheet matter (`SCHDOC-FORMAT.md` §6.41).
* Parameters carry a `UniqueID` (§5.5); placement gives the placed parameter a new one (§13).

---

## 11. Model links (footprints, simulation, 3D)

Model links are `RECORD=45` children of the `RECORD=44` implementation list (`SCHDOC-FORMAT.md` §6.44–6.48): `ModelName`,
`ModelType` (`PCBLIB`, `SI`, `SIM`, `PCB3DLib`), `Description`, `IsCurrent=T` on the default, `DatafileCount`,
`ModelDatafile<n>` (path or empty), `ModelDatafileEntity<n>`, `ModelDatafileKind<n>` (`PCBLib`, `PCBLIB`, `PCB3DLib`, `mdl`, …; compared case-insensitively),
`IntegratedModel`, `DatabaseModel`, vault keys (`ModelVaultGUID`, `ModelItemGUID`, `ModelRevisionGUID`),
`UseComponentLibrary`, `DatalinksLocked`, `DatabaseDatalinksLocked`, `UniqueID`; their children `46` (map-definer list)
and `48` (parameters of the implementation) follow, then the `47` pin-to-pad mappings under `46`.

* A component has one `44` and any number of `45` (including none).
* The first implementation is normally the footprint with `IsCurrent=T`; the list can mix `PCBLIB`, `SIM`, `SI`,
  `PCB3DLib` links in any order (e.g. footprint, footprint with map, footprint by name, simulation model).
* `ModelDatafile<n>` stores the library file path **as typed or chosen** (absolute, e.g.
  `<library path>`, or relative, or empty for "any library"). For a link by name only the datafile keys
  are absent (`DatafileCount` absent or 0).
* `RECORD=47` map definers (`DesIntf=<n>|DesImpCount=<k>|DesImp<m>=<pad>`) give an explicit pin ↔ pad mapping
  (`SCHDOC-FORMAT.md` §6.47). The designator of the pin is `DesIntf`, the pad designator `DesImp0`.
* The `44` record usually carries no `OwnerIndex`; `OwnerIndex=0` occurs (§5.2).

---

## 12. Aliases

A library component may have **aliases**: other names under which the same component can be found and placed.

* In the header: `AliasCount<n>=<k>` and `Comp<n>Alias<m>=<name>` for m = 0 … k−1, after `PartCount<n>` of component n
  (upper-case keys `ALIASCOUNT0`, `COMP0ALIAS0` in E0 and E1 files).
* In the compound file, each alias has its **own storage** named like the alias, holding one stream `Redirection` with
  the text record `|SECTIONNAME=<storage name of the component>` (e.g. `ALIAS1/Redirection` = `|SECTIONNAME=PART1`).
  The payload is a normal text record (flags 0, NUL-terminated).
* In `RECORD=1`, the older eras write `AliasList=<names>` (E0 and E1).
* `CompCount` and `LibRef<n>` do **not** include aliases.
* A reader that lists the storages and expects a `Data` stream in each MUST skip storages whose only child is
  `Redirection`.
* Altium Designer 26 loads such a library and keeps the alias when it saves it (header keys, `Redirection` storage and
  `RECORD=1` `AliasList`). It treats the alias as a property of its component (parameter `ALIASLIST`), not as a separate
  component. What a placed alias stores on a sheet is not specified (§16).

---

## 13. Library to sheet (placement)

Placing a library component on a sheet is described in `SCHDOC-FORMAT.md` §7: the component's records are copied into the sheet's
`FileHeader` stream as the sheet records of the placed part, coordinates transformed (`SCHDOC-FORMAT.md` §7.1), `OwnerIndex`
renumbered, the `UniqueID`s of the component and its children kept and new ones given to the pins (`SCHDOC-FORMAT.md` §7.6;
Altium Designer 26 does so when it places from a library or an integrated library through its scripting interface), `PinUniqueId`/`PinPropagationDelay`
added to every pin, and the unused alternate parts kept (`SCHDOC-FORMAT.md` §7.2). What the library supplies:

| Library | Sheet |
|---|---|
| component name (`LibReference`) | `LibReference`; `DesignItemId` = name when absent |
| component description (`ComponentDescription`) | `ComponentDescription` |
| designator text (e.g. `U?`) | the designator before annotation |
| parameters `41` | component parameters (same names, hidden state, positions) |
| pins (§7, §8) | `RECORD=2` text pins with the pin auxiliary data folded in as keys (`Name_CustomPosition_Margin`, `SymBol_LineWidth`, `PinPackageLength`, `PinDefinedFunction<n>`, …) |
| implementation list `44` … `48` | same records |
| the library's file name and path | `SourceLibraryName`, `LibraryPath` on the placed part |
| font ids | remapped into the sheet font table (`SCHDOC-FORMAT.md` §7.1) |

Fractional pin coordinates (§8.2) become `Location.X_Frac` etc. The pin's `Color`, when non-zero, becomes the pin
`Color` key. The part's `AreaColor`/`Color` become the placed component's. `OverideColors` is not set by placement.

---

## 14. Writer checklist

### 14.1 Minimum library

Altium Designer 26 loads and re-saves a library that consists of:

1. a compound file (§2.1) with `FileHeader` and one component storage with a `Data` stream; the `Storage` stream may be
   missing (Altium Designer creates it on save), the root CLSID may be zero;
2. the header record (§4) with at least `HEADER`, `Weight`, `MinorVersion`, `CompCount`, `LibRef<n>`, `PartCount<n>`; the
   other keys (`FontIdCount`, the font table, `UseMBCS`, `IsBOC`, `SheetNumberSpaceSize`, `CustomX/Y`, `Display_Unit`) may
   be missing, Altium Designer writes its defaults (`Times New Roman` size 10, `IsBOC=T`, `UseMBCS=T`, `Display_Unit=0`,
   `CustomX/Y=18000`);
3. in the `Data` stream: `RECORD=1` and pins only. Altium Designer adds the missing `RECORD=34` Designator (`R?`-style
   text from the library settings), `RECORD=41` Comment and `RECORD=44` on save (records 3 → 6 for two pins).

A pin may be written as a text record (`|RECORD=2|OwnerPartId=1|Location.X=…|PinConglomerate=58|Name=A|Designator=1|Electrical=4`)
instead of the binary record: Altium Designer reads it and writes the binary form. `OwnerPartId=0` on a pin is kept.
Libraries that Altium Designer has saved always carry `UniqueID` (8 letters), `MinorVersion=9` and a random root CLSID.

### 14.2 Counts and tolerances

Altium Designer ignores the header counts when it loads a library and recomputes them on save:

| Defect in the input | What the saved library shows |
|---|---|
| `Weight` too high or too low | rewritten as 1 + total records |
| `CompCount` too low (a component storage is not listed in the header) | the component is loaded; `CompCount` and the `LibRef` list are rebuilt |
| `CompCount` too high (header lists a component with no storage) | the ghost entry is dropped |
| header `LibRef<n>` differs from the storage's `RECORD=1` `LibReference` | the name in `RECORD=1` wins |
| `RECORD=1` `PartCount` too low (1 for a single-part component) | recomputed from the content (2) |
| `RECORD=1` `PartCount` too high | kept |
| no `RECORD=44` | added |
| no `Storage` stream | created (25 bytes) |
| trailing bytes after the last record | accepted, dropped |
| a pin record whose type field holds garbage | accepted |
| a name of 31 or more characters without a `SectionKeys` stream | `SectionKeys` is created |
| unknown stream at the top level, unknown stream in a component storage | both dropped on save |
| component storage name different from the `LibReference` | storage renamed to the `LibReference` |

Component **order**. When Altium Designer loads a library it sorts the components by their storage names (§2.3):
**longer names first, names of equal length in descending order, compared case-insensitively**, and it saves them in
that order (header `LibRef<n>` and storages alike). For example, `AAA, BBBB, CCCCCCC, DDD` becomes `CCCCCCC, BBBB, DDD,
AAA`; long names are sorted by their 31-character storage names. Components
created in the session are appended in the order they were created, a renamed component keeps its place, and the next
load sorts again. Libraries saved by Altium Designer may therefore be out of this order by the components added after
the last load. Components are renamed by changing `LibReference`: the storage is renamed (with a `SectionKeys` entry
when it needs one) and the old storage disappears; deleting a component removes its storage, its side streams and its
header entries, and `Weight` and `CompCount` follow.

Re-saving upgrades the library: `MinorVersion` becomes 9 for libraries of every era, upper-case keys become mixed-case,
the font table is rewritten (unused fonts are dropped), `UniqueID` is added, a `\x01Sh33tJ5` stream (a third-party
placeholder, §2.2) is dropped, `PinPackageLength` and zero-valued `PinSymbolLineWidth` streams are dropped, the pin
`PinConglomerate` gets 0x20 (not accessible), and `RECORD=34` is written before `RECORD=41` with `ReadOnlyState=1` on
the designator. Alias entries (header keys and the `Redirection` storage) survive. Coordinates are 32-bit internal
units of 1/100 000 of a 10-mil unit: a pin written at X = 30000 whole units comes back at −12949 with a `PinFrac` entry
(32-bit overflow); a writer MUST keep coordinates within ±21474 units.

### 14.3 Byte layout for comparison with Altium Designer

Header keys in §4.1 order; one component storage per component in header order; `SectionKeys` after the last component;
`Storage` last; mixed-case keys; E3 key order of §6; pins binary (§7); side streams only when needed (§8), indices
ascending; zlib level default (`78 9C`); `Weight` = 1 + total records.

### 14.4 Strings

Write ANSI + `%UTF8%` twin for text records (`SCHDOC-FORMAT.md` §4.6); Pascal strings in the pin record in the ANSI code page, at
most 254 characters, with the full Unicode in `PinWideText` where the text exceeds 254 characters or the ANSI page
cannot represent it.

### 14.5 Editing an existing library (pass-through writer)

Keep every stream and entry you do not understand, including unknown side streams in component storages and unknown
top-level streams (Altium Designer itself drops them on re-save, §14.2; a pass-through writer keeps them); renumber pin indices of side streams when you insert or delete pins; keep
`SectionKeys` consistent with the header; update `Weight`, `CompCount`, `LibRef<n>` and `PartCount<n>` consistently.

---

## 15. Reader checklist

1. Check the signature (§2.5). Open the compound file; read `FileHeader`; require `|HEADER=` (§4).
2. Parse the header with case-insensitive keys; detect the era (§1.4). Read `CompCount`, `LibRef<n>`, `CompDescr<n>`,
   `PartCount<n>`, aliases. Do not trust `Weight`.
3. For each component find its storage: `SectionKeys` entry, else the name with `/` → `_`, truncated to 31 characters,
   compared case-insensitively (§2.3). Do not rely on directory order. Ignore storages that are alias redirections
   (§12) and unknown entries.
4. Read the `Data` stream as records (§3.1). Text records: UTF-8 twin first, else ANSI in the file's code page (§3.2).
   Binary records with flags 1: pins (§7). Stop and report at a truncated record.
5. For each pin read the side streams' entries by pin index (§8), applying defaults when absent.
6. Honour `OwnerIndex` as a record index (§5.2); children `OwnerPartId` / `OwnerPartDisplayMode` select the part and
   mode (§9).
7. Preserve unknown records, keys and streams.

---

## 16. Unresolved aspects

The following aspects are not determined by this specification.

| Topic | What is undetermined | Section |
|---|---|---|
| Non-ASCII component names | Storage and header handling of characters beyond U+00FF, and of libraries written on systems with other ANSI code pages | §2.3.1 |
| ASCII and Protel 99 forms | The ASCII form (`Ascii File Version 5.0`) and the Protel 99 binary form are not specified; whether Altium Designer reads the ASCII form | §2.5 |
| `AlwaysShowCD` | Meaning of the header key | §4.2 |
| `IndexInSheet` | Whether Altium Designer renumbers `IndexInSheet` on save | §5.4 |
| Pin `Color` | Whether Altium Designer draws the pin `Color` and how it combines with a placed component's local colours | §7.1 |
| Selected pin functions | Whether and where a library stores `PinSelectedFunction<n>` and `HidePinNameAsFunction` | §8.7 |
| Aliases | How an alias is created in the editor and what placing an alias stores on a sheet | §12 |
| Component order | Whether the order rule of §14.2 applies to every way of saving a library | §14.2 |
| `UniqueID`s on placement | Whether interactive placement, copy-paste between sheets and Update From Libraries keep the library's `UniqueID`s, as placement through the scripting interface does (`SCHDOC-FORMAT.md` §7.6) | §5.5, §13 |

---

## Appendix A. Stream and record inventory

See §2.2 (streams) and §5.1 (records). Enumerations are those of `SCHDOC-FORMAT.md` Appendix A (`TPinElectrical`, `TIeeeSymbol`,
`TSize`, record ids); the library adds none.

## Appendix B. Glossary

| Term | Meaning |
|---|---|
| component | one library symbol, with its parts and display modes; stored as one storage |
| part (unit) | one drawn unit of a multi-part component; ids 1… |
| display mode | normal or alternate drawing of the same pins and parts |
| storage | a directory entry of the compound file |
| pin index | 0-based position among the binary pin records of a `Data` stream; the key of side streams |
| managed text | `i32 length + UTF-16LE |KEY=VALUE…` payload (§3.5) |
| era | E0 … E3 classification of §1.4 |

## Licence

MIT License

Copyright (c) 2026 the SCHLIB-FORMAT contributors

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated
documentation files (the "Software"), to deal in the Software without restriction, including without limitation the
rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit
persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the
Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE
WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR
COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR
OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
