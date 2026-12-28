# Altium Designer `.Cam` (CAMtastic document) File Format Specification (unofficial)

Version 0.7 (draft)

**Origin of the information.** This specification is based on publicly available information and on analysis of CAM
files saved by Altium Designer. No Altium program code was decompiled or examined.

**Status.** Unofficial draft. Not produced, endorsed or reviewed by Altium. Altium, Altium Designer, CircuitMaker and
Protel are trademarks of Altium LLC and its affiliates, used here only to identify the file format. Provided as is,
without warranty: it may be incomplete or wrong, and later versions of Altium Designer may change the format.

**Licence.** MIT License, Copyright (c) 2026 the CAM-FORMAT contributors; full text in the Licence section at the end.

## Contents

1. Introduction
2. Container and primitive types
3. File layout (overview)
4. Header
5. Layer table
6. Aperture table
7. Object records
8. Remaining regions
9. Document model (what a viewer shows)
10. Writer checklist
11. Reader checklist
12. Unresolved aspects

Appendix A. Enumerations · Appendix B. Glossary · Licence

---

## 1. Introduction

### 1.0 Scope

This document describes the `.Cam` document of Altium Designer's CAM Editor (CAMtastic): a binary file that holds the
manufacturing data of a board as imported from Gerber, ODB++, NC drill and IPC-D-356 netlist files, or built in the
editor. It describes the file's byte layout as far as it is established, and the document model (layers, apertures,
objects, steps) it stores. Its purpose is interoperability: to let independent software recognise a `.Cam` file, list its
layers and their source files, and read its geometry. It does not describe the CAM Editor program, and it is **not yet**
sufficient to write a `.Cam` file that Altium Designer opens (§10). The file is a binary format with no published
description, and this specification is incomplete: read §12 before relying on anything here.

The Gerber, Excellon and IPC-D-356 files that a `.Cam` is built from are public standards and are not described here.

### 1.1 Overview

A `.Cam` file is a single little-endian binary stream. It has no magic number, no compression and no internal
directory (§2). Its contents are, in order (§3): a fixed header with the extent of all data, a table of layers (one
record per layer, each with the name, type, colour, path, times and size of the file the layer was imported from), a
table of apertures (D-codes; sizes in units of 0.1 mil), the NC drill tool table, a table of 501 per-layer extents, a
mostly empty step block with the step name `cam_work`, the layer stack text, the object count, the object records of all
layers (flashes, draws, regions; coordinates as 64-bit floating-point numbers in units of 1/1000 mil), 400 zero bytes and
a short trailer with the layer order.

The Altium Designer menu command that creates the document is `File » New » CAM Document`; a new document is named
`CAMtastic1.Cam` until it is saved. The editor is the server `CAMTASTIC` and the document kind is `CAMTASTIC`. The
editor's file type has the extension `Cam`, the description "CAMtastic! Document", and two save filters:
"CAMtastic! files (*.cam)" (the native format described here) and "Export CAMtastic! 2000 DE Binary File (*.cam)".

The "2000 DE" export is a different layout: a 24-bit Windows bitmap (`BM`, a blank image) followed by another binary
layout that starts with the `u32` 217 (the native file starts with 334, §4), then 0, 3, 5 and a header like the native
one; its layer table carries the layer types as strings (`Top`, `Bottom`, `Drill Top`) and its aperture table the shape
names (`Round`, `Thermal`, …). Exporting it does not rename the open document. That layout is not described further
here (§12).

### 1.2 Conventions

**Requirement keywords.** The key words MUST, MUST NOT, REQUIRED, SHALL, SHALL NOT, SHOULD, SHOULD NOT, RECOMMENDED,
MAY and OPTIONAL are to be interpreted as described in RFC 2119.

**Informative notes.** Paragraphs and table cells beginning "NOTE:" are informative, as is any statement qualified by
"probably"; they describe a probable interpretation that is not part of the specification.

**Normative references.** RFC 2119; IEEE 754 binary64; Gerber format (RS-274X), including aperture macros; Excellon NC
drill format; Windows code pages.

**Citations.** Other specifications of this set are cited by file name, e.g. `` `SCHDOC-FORMAT.md` §6.1 ``.

**Offsets.** `+n` is a byte offset inside a record, `0xNNNN` an absolute file offset.

### 1.3 Conformance

A **conforming reader** MUST follow §11. A conforming writer cannot yet be defined (§10).

### 1.4 Versions

The file has no known explicit version field (§4). Files written by Altium Designer 21 and Altium Designer 26 share the
layout described here. They differ in the header `pstr` at 0x10 (empty in Altium Designer 21, one space in Altium
Designer 26, §4) and in the trailer, which files of Altium Designer 21 do not have (§8.6). Files with several steps,
ODB++ imports, panels or netlists are not covered by this specification.

---

## 2. Container and primitive types

**Container.** One flat stream; not an OLE compound file, not a ZIP archive: the file starts with `4E 01 00 00`, not
with `D0CF11E0` or `PK`. Files of Altium Designer 21 end in a run of zero bytes; files of Altium Designer 26 end with the
trailer of §8.6.

**Primitive types**:

| Name | Encoding |
|---|---|
| `u8`, `u16`, `u32`, `i32` | little-endian, no alignment padding |
| `f64` | IEEE 754 binary64, little-endian, at any byte offset (records are packed, doubles are not aligned) |
| `pstr` | one length byte `n` (0-255) followed by `n` single-byte characters, no terminator. Non-ASCII characters are single bytes of the writer's ANSI code page (§5.2); the encoding on double-byte (DBCS) systems is not specified (§12). |
| `bbox` | four `i32`: left, bottom, right, top, in **mils** (1/1000 inch) |
| `time32` | `u32` Unix time in seconds (UTC), followed by a `u32` zero |
| `rgb` | 4 bytes: red, green, blue, 0 (a Windows COLORREF (`0x00BBGGRR`, low byte red), stored little-endian). Example: `ff 00 00 00` red for top copper, `00 00 ff 00` blue for bottom copper, `ff ff 00 00` yellow for the top overlay, `ff 00 ff 00` magenta for a drill layer. |

**Units.** Object coordinates are `f64` in units of **1/1000 mil** (25.4 nm): 10 mm is stored as 393 700.787. This is
not the internal unit of a PCB document (1/10 000 mil, `PCBDOC-FORMAT.md` §4.2): one CAM unit is 10 PCB internal units.
Bounding boxes (`bbox`) are integer **mils**, rounded outwards, and include the aperture width (a 60 x 30 mm outline
drawn with a 0.1 mm aperture has the box -2, -2, 2364, 1183). Aperture and drill sizes are `f64` in units of **0.1 mil**
(2.54 µm): 0.8 mm is stored as 314.96.

---

## 3. File layout (overview)

Regions in order:

| # | Content | Section |
|---|---|---|
| 1 | header: words, a `pstr`, the extent `bbox`, flags | §4 |
| 2 | layer table: layer count, a constant `f64`, the installation folder, the layer records | §5 |
| 3 | aperture table | §6 |
| 4 | NC drill tool table, a short settings block, the aperture-macro texts | §8.1 |
| 5 | `u32 501`, the extent `bbox`, 501 per-layer extents | §8.2 |
| 6 | step block with the step name `cam_work` (mostly zeros) | §8.3 |
| 7 | layer stack text (`L3: gtl`, ...) | §8.4 |
| 8 | `u32` object count, then the object records | §7 |
| 9 | 400 zero bytes, then the trailer (layer order) | §8.6 |

The regions follow each other without gaps except where stated. Their sizes depend on the content; a reader MUST locate
them by parsing in order (§11), not by fixed offsets.

---

## 4. Header

| Offset | Type | Meaning |
|---|---|---|
| 0x00 | `u32` | 334 (0x14E), constant. Its meaning is not specified (the "2000 DE" export layout of §1.1 has 217 here). |
| 0x04 | `u32` | 1 after Gerber imports only; **0 once an NC drill file has been imported** |
| 0x08 | `u32` | the integer digits of the number format of the last **Gerber** import (format 2.5 → 2, 3.5 → 3, 4.6 → 4; an NC drill import leaves it unchanged). The zero suppression (*Leading*/*Trailing*) is not stored in the header. |
| 0x0C | `u32` | the decimal digits of that format (see 0x08) |
| 0x10 | `pstr` | text of unspecified meaning: one space in files of Altium Designer 26, empty in files of Altium Designer 21. Every following offset shifts by its length. |
| after | `bbox` | extent of the data of all layers, in mils, including aperture widths and clear-polarity objects |
| after | 68 bytes | flags, see below |

The 68 flag bytes are zero except:

| Relative offset | Type | Meaning |
|---|---|---|
| +4 | `u8` | unit of the Gerber import: 1 metric, 0 English |
| +12 | `u8` | 1 after an NC drill import |
| +44 | `u8` | 1 in all known files; meaning not specified |
| +52 | `u8` | 1 in all known files; meaning not specified |
| +56 | `u8` | 2 after a dimension was placed in the editor (equal to the number of pseudo-apertures it added, §6.1); meaning not specified |
| +64 | `u8` | the index of the aperture added last in *Edit Apertures* (12 after D11–D22 were added, §6.1); meaning not specified |

The header ends where the layer table's count begins (0x66 when the `pstr` at 0x10 holds one character, 0x65 when it is
empty).

---

## 5. Layer table

### 5.1 Table header

| Type | Value | Meaning |
|---|---|---|
| `u32` | | number of layer records |
| `f64` | 0.069813170079773 (`39 9D 52 A2 46 DF B1 3F`) | constant; it equals 4° in radians, the segment angle of flattened arcs (§7.3). Its use is not specified. |
| `pstr` | `<installation folder>\System\` | the `System` folder of the Altium Designer that wrote the file. It identifies the writing version and shows the user's path layout: a writer SHOULD NOT copy it from another file. |
| `u32` | 0 | zero |
| `u16` | | equals the layer count |

### 5.2 Layer record

The records follow the table header directly. Sizes vary with the two strings.

| Field | Type | Meaning |
|---|---|---|
| number | `u16` | layer number 1, 2, ... in file order. Gerber files imported together are numbered in alphabetical order of their names (`<name>.gbl` 1, `<name>.gko` 2, `<name>.gtl` 3, `<name>.gto` 4); later imports are appended (a drill file imported next becomes layer 5). These numbers are the document's own; they are not the layer numbers of a PCB document (`PCBDOC-FORMAT.md` §5.7). |
| name | `pstr` | layer name: the imported file name in lower case, e.g. `<name>.gtl`. Non-ASCII characters are stored as single bytes of the ANSI code page (on a Windows-1252 system `é` = `E9`, in the name and in the source path) |
| visibility | 8 bytes | zero, except byte **+4 = 1 when the layer is switched *Off*** in the *Layers Table* |
| colour | `rgb` | the layer's **Draw** colour in the editor (e.g. top copper red, bottom copper blue, top overlay yellow, keep-out `68 18 4D`, drill magenta) |
| colour 2 | `rgb` | the layer's **Flash** colour in the editor (the *Layers Table* has a *Draw* and a *Flash* colour per layer); by default equal to colour |
| flags | `u32` | 0, or 2 on a layer that holds clear-polarity objects (§7.1). The meaning of other bits is not specified. |
| reserved | `u32` | 0 |
| order key | `u16` | 500, 499, 498, 497 for the Gerber layers `.gto .gtl .gbl .gko` of one import (higher for layers nearer the top of the stack), 500 for the only layer of a one-layer document, the layer number for a drill layer; in files of Altium Designer 21 the layer number on every layer. Neither *Layers Order* nor the lock changes it. Its meaning is not specified. |
| lock | `u8` | 1 when the layer is *Locked* in the *Layers Table*, else 0 |
| reserved | `u8` | 0 |
| reserved | `u16` | 0 |
| layer type | `u8` | Appendix A.1 (the drill layer, 0x05, is shown as *Drill Top*) |
| source path | `pstr` | full path of the file the layer was imported from. Writers SHOULD write the path of the import or an empty string. |
| loaded | `u8` | 1 in all known files; meaning not specified |
| reserved | `u32` | 0 |
| time 1 | `time32` | a time at or shortly after the import, equal to the source file's last-access time; meaning not specified |
| time 2, time 3 | 2 x `time32` | the source file's creation and modification times, in an order that is not specified |
| size | `u32` | size in bytes of the source file |
| reserved | `u32` | 0 |
| end marker | `u8` | 0x20 |
| source class | `u8` | 1 = Gerber import, 2 = NC drill import |

The aperture table (§6) follows the last record directly.

---

## 6. Aperture table

`u32` count, then *count* entries. The first entry is written as `shape, body`; every later entry as
`u16 index, shape, body`. An entry's **index** is the aperture's number in the document; **the D-code of an aperture is
index + 10** (objects reference D-codes, §7.1). Imported apertures are renumbered across all layers in import order
(with four Gerber files imported together, the bottom-copper aperture gets index 0 / D10, the keep-out's index 1 / D11,
the three top-copper ones 2-4, the overlay's 5).

| Shape code | Body | Meaning |
|---|---|---|
| 7 | `f64 X, f64 Y` (16 bytes) | round: the size X:Y, both the diameter (Gerber `C,0.5` gives 196.85, 196.85) |
| 9 | `f64 X, f64 Y, f64 W, f64 H, f64 R` (40 bytes) | rectangle (`R,1.0X0.6` gives 393.7, 236.22, 393.7, 236.22, 0) |
| 3 | `f64 X, f64 Y, f64 W, f64 H, f64 R` (40 bytes) | obround (`O,1.2X0.8` gives 472.44, 314.96, 472.44, 314.96, 0) |
| 5 | 16 zero bytes | the region pseudo-aperture, at index **1000** (D1010), used by regions; also used for glyph regions (§6.1) |
| 0 | `f64 w, f64 h, pstr text` | an aperture built from a macro: `w`, `h` are the bounding size in units of **0.01 mil** (3938 for 1.0 mm), and `text` is a macro definition in Gerber aperture-macro syntax with dimensions in **inches**, e.g. `D11*0,1,6,0.0196850394,0,...*` (Gerber `P,1.0X6` becomes one comma list starting `0,1,6,` with the six vertices; `R,1.0X0.6X0.3` becomes an outline of four vertices plus `1,0,0.0118...,0,0`, a circle with exposure 0 for the hole). The exact syntax of the list is not specified. |
| 8 | `f64 X, f64 Y, f64 W, f64 H, f64 CR, u16 C, f64 R` (50 bytes) | known only from files of Altium Designer 21, flashed by class 13: `CR` the corner radius, `C` the rounded corners (15 in all known entries; encoding not specified), `R` the rotation 0, 90, 180 or 270. NOTE: the shape is presumably the rounded rectangle. |
| 4 | `f64 X, f64 Y, f64 W, f64 H, f64 CW, f64 R` (48 bytes) | octagon (§6.1), flashed by class 12: `CW` the corner chamfer (a quarter of the smaller side for Altium Designer's octagonal pad shape), `R` the rotation |

Apertures converted from a metric Gerber file use 1 mm = 39.37 mil exactly (`C,0.254` becomes 99.9998 in 0.1 mil, so its
draws get sub-code 9, not 10, §7.2); sizes typed into *Edit Apertures* are converted exactly (1/0.00254).

NC drill tools are stored as round apertures with indexes from **9490** (D9500, D9501, ...) after the region entry: a
document with six Gerber apertures and two drill tools holds entries 0-5, 1000, 9490, 9491 and the count 9.

### 6.1 Shapes added in *Edit Apertures*

Apertures added in *Tables » Apertures* get the next indexes in the order added. Their codes and bodies are below. Each
body except the donut's starts with the *Size X:Y* pair and ends with the rotation `f64` `R`; the defaults typed by the
dialog are shown in 0.1 mil.

| Code | Shape (dialog name) | Body after `X, Y` | Body bytes |
|---|---|---|---|
| 1 | Diamond | `W`, `H`, `R` | 40 |
| 2 | Donut | none: the whole body is `f64` outer and `f64` inner diameter, no Size pair and no `R` | 16 |
| 4 | Octagon | `W`, `H`, `CW` (49.21), `R` | 48 |
| 11 | Target | diameter, `R` | 32 |
| 12 | Thermal | outer, inner (295.28), angle 45.0, `u32` spokes 4, gap 49.21, `R` | 60 |
| 13 | Triangle | `W`, `H`, `R` | 40 |
| 14 | Rectangle Chamfered | `W`, `H`, chamfer 49.21, `u16` corners 15, `R` | 50 |
| 18 | Butterfly | diameter, `R` | 32 |
| 20 | Bullet | `W`, `H`, `R` | 40 |
| 25 | Thermal Rectangle | `W`, `H`, angle 45.0, `u32` spokes 4, gaps 98.43 and 98.43, `R` | 68 |
| 27 | Ellipse | `W`, `H`, `R` | 40 |
| 28 | Moire | ring thickness 19.685, ring gap 39.37, `u32` rings 4, crosshair thickness 19.685, crosshair length 393.7, `R` (`X`, `Y` = 429.0) | 60 |

With codes 7, 9, 3, 5, 0 and 8 above this gives 18 known codes. The dialog's shape list also names Custom, Poex, Poin,
Rectangle, Square, Thermal Round, Thermal Square, Thermal Square Open, Thermal Square Round, Thermal Rectangle Open,
Donut Square, Donut Rectangle, Donut Rounded Rectangle, Butterfly Square and Undefined, whose codes are not specified.

A dimension placed in the editor adds two pseudo-apertures after the user apertures: one with code 5 (the region body,
16 zero bytes, used by the glyph regions) and one with code **6**, 16 zero bytes, used by class 11 records (§7.4). So
code 5 is not only at index 1000.

**Size and shape parameters.** The fields follow the *Edit Apertures* table of the CAM Editor: every aperture has a
*Size (X:Y)*, which does not always correspond to horizontal and vertical measurements and whose Y equals X for
one-dimensional shapes such as round and square; the shape's own parameters are named by tags (`<W>` width, `<H>`
height, `<CR>` corner radius, `<CW>` corner width, `<C>` corners, `<R>` rotation, …). `X, Y` come first; then the
shape's tags in the order above. For codes 8 and 4, `X, Y` is the extent after the rotation: for `R` = 90 or 270
X ≈ H and Y ≈ W, for 0 or 180 X ≈ W and Y ≈ H, and X, Y may differ from W, H by a rounding of up to 0.003 mm. For the
round shape only `X, Y` are stored. For rectangles and obrounds the meaning of the fifth value (0 in all known files) is
not specified.

---

## 7. Object records

### 7.1 Record header

All objects use one record layout: a 107-byte header followed by `n` vertices of 25 bytes, so a record is
`107 + 25 n` bytes (`107 + L + 25 n` for a text record with an `L`-byte string at +43, §7.4). The records are preceded
by a `u32` with their number (§8.5) and grouped by layer in layer order, each layer's objects in the order of the source
file. Header bytes outside the fields below are zero.

| Offset | Type | Meaning |
|---|---|---|
| +0 | `u8` | sub-code (§7.2) |
| +1 | `u8` | object class (Appendix A.2): 0 region, 1 round flash, 2 rectangular flash, 6 obround flash, 9 macro flash, 3 draw |
| +2 | `u16` | layer number (§5.2) |
| +4 | `bbox` | bounding box in mils, including the aperture |
| +20 | `u16` | vertex count `n`; 0 for flashes |
| +22 | `u16` | D-code of the aperture (index + 10, §6): the flashed aperture, the drawing aperture of a draw, **1010** for a region; for a drill hit the tool's D-code (9500, 9501) |
| +24 | `f64` | flash position x, 1/1000 mil; 0 for draws and regions |
| +32 | `f64` | flash position y |
| +40 | `u8` | 0 |
| +41 | `u8` | polarity: 0 dark, **1 clear** (Gerber `%LPC%`), **2 dark after a clear level**. On a layer that holds clear objects the values run 0 … 0, then 1 and 2 alternating; a dark object after a clear one is 2, never 0. Exactly the layers with values 1 or 2 have layer flag 2 (§5.2). |
| +42 | `u8` | 0; **1 on a text record, 2 on the records that draw its characters** (§7.4) |
| +43 | `pstr` | empty (one zero byte) in all other records; the text definition on a text record (§7.4). **Every later offset shifts by the string's length**, so a record is `107 + len + 25 n` bytes |
| +44 | `u32` | 1 on drill hits, 0 otherwise |
| +48 | `u16` | 0xFFFF |
| +50..+58 | | 0 |
| +59 | `u8` | 1 on drill hits, 0 otherwise |
| +60..+77 | | 0 |
| +78 | `u32` | 0xFFFFFFFF |
| +82..+86 | | 0 |
| +87 | `u32` | 0xFFFFFFFF |
| +91..+106 | | 0 |

The offsets from +44 on are those of a record with an empty `pstr` at +43.

### 7.2 Classes and sub-codes

* **Flash** (class 1, 2, 6, 9, 12 or 13): `n` = 0; the position is in the header; the shape comes from the aperture
  (§6). Sub-code 1. A flash is **not** stored as an outline polygon.
* **Draw** (class 3): a stroked path of `n` ≥ 2 vertices drawn with the aperture in +22. A Gerber draw sequence
  (D02 then D01, D01, ...) becomes one record (a three-point path is one record of `n` = 3). A closed outline keeps
  its first vertex at the end. **The sub-code of a draw is the width of its round aperture in whole mils**, the
  fraction dropped: 0x03 for 0.1 mm (3.94 mil), 0x05 for 0.15 mm, 0x13 = 19 for 0.5 mm (19.69 mil), 0x1F = 31 for a
  0.8 mm aperture. The sub-code of a draw with an aperture of another shape, or with a width of 256 mils or more, is not
  specified.
* **Flashes and regions** have sub-code 1.
* **Region** (class 0): a filled polygon (Gerber G36/G37) with D-code 1010 and sub-code 1; the vertices are its
  boundary, the first repeated at the end.
* **Drill hit**: a round flash (class 1) on the drill layer with the tool's D-code and the markers at +44 and +59.

### 7.3 Vertices and arcs

Vertex (25 bytes): `f64 x`, `f64 y`, `f64 bulge`, `u8 flag`; `x` and `y` in 1/1000 mil.

Straight segments have `bulge` 0 and `flag` 0. **Arcs are stored as a chain of short straight segments**: the arc's
points carry `flag` 1, its last point `flag` 2, and every point of the arc carries the same `bulge` = tan(sweep / 4) of
the whole arc (0.414213562 = tan 22.5° on a 90° arc, 1.0 on a 180° arc). The arc start point is repeated before the arc
points, so it appears three times in a row. The segments are about 4° each (24 points for 90°, 46 for 180°). A reader
that only draws MAY join the points with straight lines; a reader that needs the true arc can rebuild it from the end
points and the bulge, as in DXF polylines.

Round pad outlines stored as regions with `bulge` 1.0 and `flag` 1 are therefore two semicircles each.

**Full circle** (a Gerber G75 G03 360° draw): one draw record of 95 vertices: the start point three times, then two
180° arcs (`bulge` 1.0), 4° steps; the 180° point appears as the first arc's end (`flag` 2), as a plain point (0/0)
and as the second arc's first point; the last point (`flag` 2) is the start again.

**Region with a cut-in** (a G36 contour with a hole joined to the outside by a cut line): stored as it was in the
Gerber file, one region record with a single contour; no separate hole record.

### 7.4 Text and dimensions placed in the editor

*Place » Text* makes one **text record** followed by **stroke records**, all on the current layer, class 3, drawn
with the current aperture:

* the text record has +42 = 1, `n` = 2 (a two-point anchor line at the insertion point) and at +43 the `pstr`
  `Romans.shx;0;0;0;0;0.0787;0.0000;1.0000;5000.0000;0;0;AB`: semicolon-separated fields, the font name first and the
  message last. The meaning of the fields between them is not specified. NOTE: they presumably hold the *Place Text*
  options (mirror, italic, justification, bold, height in inches, rotation, x scale and further settings).
* each stroke of the vectorised characters is a draw record with +42 = 2 (5 records for "AB").

*Place » Dimension » Horizontal* makes an **exploded dimension**: a text record (+42 = 1,
`Arial;0;0;0;1;0.2000;0.0000;1.0000;10000.0000;4;0;15.301`, the measured value as message, TrueType font), the glyph
outlines as regions (class 0, with the code-5 pseudo-aperture of §6.1, +42 = 2), one class **11** record with the code-6
pseudo-aperture (+42 = 2; its meaning is not specified), and the extension, dimension and arrow lines as plain draws
(+42 = 0). A reader that ignores +42 draws the text from the stroke and glyph records.

---

## 8. Remaining regions

### 8.1 Drill tools, settings and macro texts

After the aperture table:

| Type | Meaning |
|---|---|
| `u8` | number of NC drill tools `t` (0 without a drill layer) |
| `t` x 58 bytes | tool record: `u32` tool number (1, 2), 5 zero bytes, `u16` D-code (9500, ...), 10 zero bytes, `f64` size, `f64` 0, `f64` size (0.1 mil), 8 zero bytes, `u32` 1, `u8` 0 |
| `u32`, `u8`, `u32` | 1, 0, 1 (meaning not specified) |
| `u32` | number of macro texts `m` |
| `m` x `pstr` | the macro definitions again, each as in §6 shape 0 |
| `u8` | 0 |

### 8.2 Extent table

`u32` 501, the header's extent `bbox`, then exactly 501 `bbox` slots. Slot *i* holds the extent of layer *i* + 1 in
mils; unused slots are zero; slot 500 is always `(0, 1000, 0, 1)`. Slots 0 to 499 can hold the extents of 500 layers.

### 8.3 Step block

Exactly 3 285 bytes: the `pstr` `cam_work` (9 bytes; the default step name), then 3 276 zero bytes. The layout of a
document with more than one step is not specified (§12).

### 8.4 Layer stack text

`u32` n, `u16` n, then n pairs of `pstr`: a line `L<k>: <name>` and a digit string (e.g. `L3: gtl`, `0`, `L1: gbl`,
`0`). `<k>` is the CAM layer number and the list runs from the top signal layer down. The digit is the physical order
set in *Tables » Layers Order*: `0` while unset, otherwise the layer's position (`1`, `2`, …). The physical layer order
is the actual layer stack-up of the signal and internal plane layers, derived from the layer types.

After the list:

| Type | Meaning |
|---|---|
| 9 bytes | zero |
| `pstr` | a path of a source `.PcbDoc` (format: `PCBDOC-FORMAT.md`), or empty; where the path comes from is not specified |
| 8 bytes | zero |
| 48 bytes | `01 00 00 00 00 00 00 00 02` followed by `00 00 00 00 00 00 00 00 02` three times and `00 00 00 00 03 00 00 00 00 00 00 00` (hex), identical in all known files; meaning not specified |

### 8.5 Object count and objects

A `u32` with the number of object records follows, then the records (§7), grouped by layer in layer order.

### 8.6 Padding and trailer

After the last record: 400 zero bytes, then the trailer: `u32` length of the rest (2 + 4 n), `u16` n (the layer count),
and n `u32` layer numbers (1, 2, 3, 4 for a four-layer document). The meaning of the list is not specified; the CAM
Editor's *View/Change Layers Order* dialog sets the order in which the layers are drawn. Files of Altium Designer 21
have no trailer: a reader MUST accept a file that ends after the 400 zero bytes.

---

## 9. Document model (what a viewer shows)

The CAM Editor shows one *document* with several *layers*. Each imported file becomes a layer named after the file in
lower case, typed from its extension, with a colour. Gerber apertures are renumbered across the document from D10;
regions use the pseudo-aperture D1010; drill tools become apertures D9500 and up. Objects are flashes, draws (stroked
paths, arcs flattened to 4° segments) and regions, each dark or clear. Coordinates are kept in 1/1000 mil whatever the
units of the source file. A document may also have netlist layers (`.ipc_t`, `.ipc_b`, `.ipc_in` for IPC-D-356 imports)
and *steps* (`cam_work` by default; ODB++ imports define more). The CAM Editor requires the names of new layers to be in
lower case.

The import settings determine the stored geometry: an Excellon file with decimal-point coordinates read with a
mismatching number format gives hits at a scaled position. This is an import effect, not a property of the format.

A reader that only needs the list of layers SHOULD read §4 and §5 and stop.

---

## 10. Writer checklist

Not yet defined. A writer can fill every field from the rules of §4 to §8 (the sub-code of §7.2 and the step block of
§8.3 included) except the header fields and flags of §4 whose meaning is not specified, the order key of §5.2 and the
48 constant bytes of §8.4, which it would copy from files written by Altium Designer 26; but it is not established that
Altium Designer opens a file written by another program (§12). Until then, writers SHOULD NOT write `.Cam` files. To
produce a `.Cam` document, use Altium Designer's own import (`File » Import » Gerber...` and `Drill...` in a CAM
document, or the process `CAMTASTIC:FileImportDirectory`), then save.

## 11. Reader checklist

1. Reject files that start with `D0 CF 11 E0` or `PK` or are zero bytes (a zero-byte `.Cam` may exist as a placeholder).
2. Read the header (§4): four `u32`, the `pstr` at 0x10, the extent `bbox`, 68 bytes. Then the layer count (§5.1); reject
   a count above 500.
3. Read the layer records (§5.2) field by field; tolerate unknown `layer type` and `source class` values.
4. Read the aperture table (§6) by count; an unknown shape code stops the walk (its body length is unknown), so stop
   reading geometry and report the layers only.
5. Skip §8.1 by parsing it, check for the `u32 501` that starts §8.2, skip 20 + 501 x 16 bytes.
6. Skip the step block (§8.3: a `pstr` and zeros, 3 285 bytes; scan for the `u32 n`, `u16 n` of the stack text if it
   differs), read the stack text (§8.4), skip 9 bytes, a `pstr`, 8 + 48 bytes; the next `u32` is the object count
   (§8.5). Walk N records by `107 + L + 25 n`, `L` the length byte at +43 (0 except on text records, §7.1); as a check,
   `u16` +48 + `L` of every record is 0xFFFF.
7. Treat every unknown field as opaque; preserve the bytes when copying.

---

## 12. Unresolved aspects

The following aspects are not determined by this specification.

| Topic | What is undetermined | Section |
|---|---|---|
| "2000 DE" export | The layout after the bitmap. | §1.1 |
| Header | The meaning of the word at 0x00, the `pstr` at 0x10 and the flags +44, +52, +56 and +64. | §4 |
| Aperture codes | The codes of the 15 further shape names of *Edit Apertures*; the name of code 8; the fifth value of codes 9 and 3. | §6 |
| Draw sub-code | The sub-code of draws with non-round apertures or apertures of 256 mils or more. | §7.2 |
| Text record | The meaning of the fields of the text definition string; the meaning of class 11. | §7.4 |
| Steps and other data | The layout of several steps and panels, netlist (IPC-D-356) layers and ODB++ imports. | §8.3, §9 |
| Layer types | The values for composite, plane, temporary and mill/rout layers. | Appendix A.1 |
| Compression | Whether the file ever contains compressed or encrypted data. | §2 |
| Code page | The encoding of non-ASCII layer names and paths on double-byte (DBCS) systems. | §2, §5.2 |
| Foreign files | Whether Altium Designer opens a file written by another program, and which fields it checks. | §10 |
| Layer order | The meaning of the order key and of time 1 of the layer record; the effect of *View/Change Layers Order*; the meaning of the trailer list. | §5.2, §8.6 |
| Header fields | The meaning of the `pstr` after the layer stack text and of the 48 constant bytes. | §8.4 |

---

## Appendix A. Enumerations

### A.1 Layer type byte (§5.2)

| Value | Layer file extension | Type |
|---|---|---|
| 0x00 | `.gtl` | Top signal |
| 0x01 | `.gbl` | Bottom signal |
| 0x02 | `.g1`, `.g2` | Internal layer (plane or signal) |
| 0x05 | `.txt` (NC drill import) | Drill |
| 0x08 | `.gto` | Silk top |
| 0x09 | `.gbo` | Silk bottom |
| 0x0A | `.gts` | Mask top |
| 0x0B | `.gbs` | Mask bottom |
| 0x0C | `.gtp` | Paste top |
| 0x0D | `.gbp` | Paste bottom |
| 0x12 | `.gm1 .. .gm16`, `.gpt`, `.gpb`, `.gml` | Other / mechanical |
| 0x13 | `.gko` | Keep-out (board outline) |

The values 0x00, 0x01, 0x05 and 0x08 are established as the types named. For the other values only the extension of the
layers that carry them is known; the type names given are the usual content of such files, and the exact type of each
value is not specified.

### A.2 Object class byte (§7.1, +1)

| Value | Object |
|---|---|
| 0 | region (filled polygon, D1010) |
| 1 | flash of a round aperture (also drill hits) |
| 2 | flash of a rectangular aperture |
| 3 | draw (stroked path) |
| 6 | flash of an obround aperture |
| 9 | flash of a macro aperture (polygon `P`, rectangle with hole) |
| 11 | region drawn with the code-6 pseudo-aperture (part of a placed dimension, §7.4) |
| 12 | flash of an octagon aperture (code 4) |
| 13 | flash of a code-8 aperture |

The flash class follows the aperture's shape code.

### A.3 Default layer colours (`rgb`)

Altium Designer 26: `.gtl` red `FF0000`, `.gbl` blue `0000FF`, `.gto` yellow `FFFF00`, `.gko` `68184D`; a drill layer
magenta `FF00FF` or cyan `00FFFF` (how the drill colour is chosen is not specified). Files of Altium Designer 21 use
purple tints for `.gts` and `.gbs` and grey and brown tints for mechanical layers.

---

## Appendix B. Glossary

* **CAMtastic / CAM Editor**: the manufacturing-data editor of Altium Designer; its documents have the extension `.Cam`.
* **Step**: a named sub-design (a board, a panel) in a CAM document; the default step is `cam_work`.
* **Aperture**: a Gerber drawing shape (round, rectangle, ...) with a size; stored in the table of §6.
* **D-code**: an aperture's number; in a `.Cam` file it is the table index + 10.
* **Flash**: a single placement of an aperture; stored as a position and a D-code (§7.2).
* **Draw**: a path stroked with an aperture.
* **Region**: a filled polygon (Gerber G36/G37).
* **Bulge**: tan(sweep/4) of an arc, as in DXF polylines.
* **Mil**: 1/1000 inch = 25.4 µm. The file's coordinate unit is 1/1000 mil; aperture sizes use 0.1 mil.

## Licence

MIT License

Copyright (c) 2026 the CAM-FORMAT contributors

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
