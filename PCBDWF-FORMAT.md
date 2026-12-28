# Altium Designer `.PCBDwf` File Format Specification (unofficial)

Version 0.6 (draft)

**Origin of the information.** This specification is based on publicly available information and on analysis of PCB
drawing files saved by Altium Designer. No Altium program code was decompiled or examined.

**Status.** Unofficial draft. Not produced, endorsed or reviewed by Altium. Altium, Altium Designer, CircuitMaker and
Protel are trademarks of Altium LLC and its affiliates, used here only to identify the file format. Provided as is,
without warranty: it may be incomplete or wrong, and later versions of Altium Designer may change the format.

**Licence.** MIT License, Copyright (c) 2026 the PCBDWF-FORMAT contributors; full text in the Licence section at the end.

## Contents

1. Introduction
2. Container (chunked LZ4)
3. XML serialization grammar
4. Value encoding and units
5. Document model
6. Reference
   6.1 Identity and version · 6.2 `DocumentOptions` · 6.3 Styles · 6.4 `Parameters` · 6.5 Pages · 6.6 Items (common)
   · 6.7 Drawing primitives · 6.8 Text, notes, tables, callouts · 6.9 Dimensions and anchors · 6.10 Board views
   · 6.11 Table views · 6.12 `ElementItems` · 6.13 Board data snapshots · 6.14 BOM, layer stack and drill logic
   · 6.15 Layer numbers in a drawing · 6.16 `Table` cells
7. Templates
8. Related files and kinds
9. Writer checklist
10. Reader checklist
11. Unresolved aspects

Appendix A. Enumerations · Appendix B. Glossary · Appendix C. Element inventory · Licence

---

## 1. Introduction

### 1.0 Scope

This document specifies the `.PCBDwf` file of Altium Designer: a *Draftsman* document, i.e. a PCB drawing made of
sheets that carry views of a board (assembly, fabrication, drill, layer stack, component, isometric and realistic views),
tables (bill of materials, drill table, layer stack legend, transmission line table, free tables), dimensions, notes,
callouts, plain graphics and text, together with the settings, styles, parameters and board data snapshots they need.
Its purpose is interoperability: to let independently developed software read the drawing content (for example to list
sheets, titles, notes and tables, or to render a sheet) and to write files that Altium Designer opens. It describes the
data in the files only, not the Altium Designer program.

The same container and serialization are used by the Draftsman template files `.DwfDot` (document template) and
`.DwsDot` (sheet template) (§7); they are covered here. The Draftsman document kinds for multi-board and harness
projects (`.MbDwf`, `.HarDwf`, §8) are not specified.

§2 to §4 apply to every reader and writer; §5 and §6 are the reference; §7 templates; §8 related files; §9 and §10 collect
requirements; §11 lists what is not yet determined.

### 1.1 Overview

A `.PCBDwf` file is **not** an OLE compound file, a zip archive or a text file. It is a sequence of LZ4-compressed
chunks which, concatenated and decompressed, give one XML document in the .NET *DataContract* serialization style
(root `Document`, namespace `…/Altium.Designer.PcbDrawing.DataSerialization.V1`). A file saved with Altium Designer
therefore starts with the byte `01` and cannot be read with a text editor, but its decompressed content is plain XML.

```
file  = chunk+
chunk = varint(flags=1) varint(size) varint(csize) lz4_block[csize]      size = 1 048 576 except in the last chunk
xml   = concat(decompress(chunk))                                        <Document xmlns="…PcbDrawing.DataSerialization.V1" …>
```

The XML holds, in this order (§5): document identity and version, the document options, the font/line/fill/arrow
style tables (referenced everywhere by numeric `Id`), the parameters, the pages with their items, and snapshots of
board data (outline, layers geometry, components, holes, bill of materials, layer stack, drill table) that were
taken from the PCB document when the drawing was last updated. The snapshots make the drawing viewable without the
PCB; they are by far the largest part of a file, and the XML of a drawing can reach several hundred megabytes.

### 1.2 Conventions

**Requirement keywords.** The key words MUST, MUST NOT, REQUIRED, SHALL, SHALL NOT, SHOULD, SHOULD NOT, RECOMMENDED,
MAY and OPTIONAL are to be interpreted as described in RFC 2119.

**Informative notes.** Paragraphs and table cells beginning "NOTE:" are informative, as is any statement qualified by
"probably"; they describe a probable interpretation that is not part of the specification.

**Normative references.** RFC 2119; Extensible Markup Language (XML) 1.0 and the XML Schema instance namespace;
RFC 3629 (UTF-8); RFC 4648 (Base64 encoding); the LZ4 block format (raw LZ4 compressed data, without framing);
ISO 8601 (representation of dates and times); the PNG (Portable Network Graphics) image format; `PCBDOC-FORMAT.md`
(layer numbers, §6.15).

**Citations.** Other specifications of this set are cited by file name, e.g. `` `SCHDOC-FORMAT.md` §6.1 ``.

**Notation.** `Name` in code font is an XML element name. `A/B` is element `B` inside `A`. `Item<T>` is an `Item` element
with `i:type="T"`.

### 1.3 Conformance

* A **conforming reader** MUST follow §10 and MUST accept every file of §1.4.
* A **conforming writer** MUST produce files that follow §2 to §4 and §9. A writer SHOULD write every element Altium
  Designer writes for the type, in Altium's order (§3.3), and SHOULD copy the snapshot sections (§6.13, §6.14) it does
  not understand unchanged from a file Altium saved.

### 1.4 Versions

`Document/FormatVersion` is an integer that identifies the revision of the serialization. Known values: `2` (older
releases; the shipped document templates and the default drawing), `20` (the shipped sheet templates), `22` and `24`.
`Document/FormatAppVersion` (absent from `FormatVersion` 2) holds a version as `_Major._Minor` with `_Build` and
`_Revision` `-1`: known values are `20.1`, `22.4` and `24.6`, matching `FormatVersion` in each file. Altium Designer 26
writes `FormatVersion` 24 and `FormatAppVersion` 24.6 (§6.1). Newer versions add elements and `…V2`/`…V3` shadow
elements (§3.5); the .NET serializer ignores unknown elements in the right place (§3.4). A reader MUST NOT depend on the
presence of an element that is not in every `FormatVersion` of §6.1.

`Document/FeatureData/DrawingDocumentFeatureData` lists, for each feature the drawing uses, the Altium Designer release
that introduced it (`VersionString` such as `Release 17.1`, `Release 18.0`, `Release 19.0`, `21.5`, `22.3`) together with a
caption (`ForwardCaption`, e.g. `Board Assembly Information`, `Bill Of Materials Information`, `Layer Stack Information`,
`Board Realistic View`, `Transmission Line Table`, `Embedded Board Array`). NOTE: the list is intended to record which
features make the file unreadable by older releases.

---

## 2. Container (chunked LZ4)

### 2.1 File

The file is a binary stream; the extension is `.PCBDwf` (Altium Designer writes `.PCBDwf`; `.PcbDwf` and `.PcbDwF` also
occur in Altium's texts, so a reader SHOULD compare extensions case-insensitively). Templates use `.DwfDot` and
`.DwsDot` (§7). There is no magic number, header or trailer. A file written by Altium Designer starts with the byte `01`.

### 2.2 Chunks

The stream is a sequence of chunks without padding, up to the end of the file. A chunk is:

| Field | Encoding | Meaning |
|---|---|---|
| `flags` | varint | bit 0: 1 = the chunk is LZ4-compressed, 0 = stored (§2.4). Altium Designer writes `flags` = `1` for every chunk. |
| `size` | varint | uncompressed size of the chunk in bytes |
| `csize` | varint | only if bit 0 of `flags` is 1: size of the compressed data in bytes |
| data | `csize` bytes (compressed) or `size` bytes (stored) | |

A **varint** is an unsigned integer written in groups of 7 bits, least significant group first; bit 7 of each byte is 1
when another byte follows (LEB128; e.g. `F3 6E` = 0x73 + (0x6E << 7) = 14195). A reader SHOULD accept varints of up to
10 bytes.

The compressed data is one LZ4 **block** (the raw block format: sequences of token, literals, 16-bit little-endian offset,
match length; no frame header, no magic number, no size prefix, no end mark). It decompresses to exactly `size` bytes.
Every chunk except the last holds exactly 1 048 576 bytes (1 MiB) of XML; the last holds the rest (1 to 1 048 576
bytes). A document of up to 1 MiB therefore has exactly one chunk.

### 2.3 The XML stream

The concatenation of the decompressed chunks is the XML document, UTF-8 encoded (non-ASCII characters such as U+00A9
occur), without a byte order mark, without an XML declaration, without indentation or line breaks, starting with
`<Document xmlns="http://schemas.datacontract.org/2004/07/Altium.Designer.PcbDrawing.DataSerialization.V1" xmlns:i="http://www.w3.org/2001/XMLSchema-instance">`
and ending with `</Document>`. Chunk boundaries fall anywhere in the XML text, also inside a tag or a multi-byte
character; a reader MUST decompress and concatenate all chunks before parsing.

### 2.4 Raw and stored forms

Altium Designer also opens a file that is the bare XML text (first four bytes `<Doc`) and a file whose chunks have bit 0
of `flags` clear (stored data), without a message, and a file whose chunks were compressed by any conforming LZ4 block
compressor. It always writes the compressed form back. Its re-save of an independently compressed file is identical to
its re-save of the stored form of the same XML, so the XML, not the compression, defines the result. A writer SHOULD
write the form Altium writes: every chunk compressed, `size` 1 MiB except the last. A reader MUST accept all three
forms.

### 2.5 Reading algorithm

```
pos = 0; xml = b""
if file starts with b"<Doc": xml = file; done
while pos < len(file):
    flags, pos = varint(file, pos);  size, pos = varint(file, pos)
    if flags & 1:  csize, pos = varint(file, pos);  xml += lz4_block_decompress(file[pos:pos+csize], size);  pos += csize
    else:          xml += file[pos:pos+size];  pos += size
```

---

## 3. XML serialization grammar

### 3.1 Namespaces

The document is the output of a .NET `DataContractSerializer` (the type names in `i:type` and the `TupleOf…`,
`KeyValuePairOf…` names are those the serializer generates).

| Prefix | Namespace | Where |
|---|---|---|
| (default) | `http://schemas.datacontract.org/2004/07/Altium.Designer.PcbDrawing.DataSerialization.V1` | root `Document` and every element of the drawing model |
| `i` | `http://www.w3.org/2001/XMLSchema-instance` | declared on the root; used for `i:nil` and `i:type` |
| `a` | `http://schemas.datacontract.org/2004/07/System` | redeclared locally on an element that holds `a:_Major`… (versions), `a:TupleOf…` (tuples) |
| `a` | `http://schemas.datacontract.org/2004/07/System.Collections.Generic` | on `…ColumnNames`, `…TableValues` (dictionaries) |
| `a` | `http://schemas.datacontract.org/2004/07/System.Windows.Media` | on WPF colours (§4.3) |
| `a` | `http://schemas.microsoft.com/2003/10/Serialization/Arrays` | on `a:int` / `a:double` arrays |

The prefix `a` is redeclared on the element that needs it, each time for one namespace; a reader MUST resolve prefixes
by declaration, not by name.

### 3.2 Elements, null and polymorphism

* A property is an element named after it. Elements are in a fixed order (§3.3). A property that is null is written as an
  empty element with `i:nil="true"` (for example `<ItemGUID i:nil="true"/>`, `<Variant i:nil="true"/>`); an empty string
  is an empty element without `i:nil` (`<Prefix/>`).
* A property whose declared type is a base class holds the concrete type in `i:type` with the type name unqualified and
  without prefix, because the type lives in the default namespace: `<Item i:type="Text">`, `<ElementItemData
  i:type="BoardComponentElementItemData">`.
* A collection is a wrapper element named after the property whose children are named after the item type
  (`Pages/Page`, `Items/Item`, `FontStyles/FontStyleData`, `Parameters/DrawingDocumentParameterData`). Collections
  of primitive values use `a:int`, `a:double`, `a:string` in the Arrays namespace (`<Grouping><a:int>2</a:int>…`).
  Dictionaries are written as `a:KeyValuePairOf<K><V>` with children `a:key` and `a:value`
  (`a:KeyValuePairOfintstring`). Tuples are `a:TupleOf<…>` with children `a:m_Item1`, `a:m_Item2`, `a:m_Item3`.
  The tuple type name carries a hash suffix (e.g. `TupleOfGoalTypeDataintPatternDataDatarL_PHwrUS`); a reader MUST match
  on the prefix up to the hash or ignore the wrapper name.
* Properties that Altium considers private to a `…Data` record are written like public ones; nothing is an attribute
  except `i:type`, `i:nil` and `xmlns*`.

### 3.3 Element order

Members of one object are written base-class members first, then the members of each derived class in turn, and within
one class in alphabetical (ordinal) order (this is the order of `DataContractSerializer` without `Order` attributes).
Visible in every `Item`: `Id`, `Anchor`, `OriginatedFromTemplate` (the members of the item base class), then
alphabetical members of the next level, and so on; e.g. `Item<Text>`: `Id, Anchor, OriginatedFromTemplate,
ClipToBounds, Color, FillStyleId, FontStyleId, HorizontalAlignment, Rect, Rotation, Rotation2, Text, UseDocumentFont,
Version, VerticalAlignment`; `Item<BoardAssemblyViewData>` has three levels (item, view with `BoardSourceName`…
`UseDocumentFontForTitle`, assembly view with `BoardShapeLineStyleId`, `ComponentDisplaySettings`…). The root `Document`
starts with `Id` and is then alphabetical (§5). A writer MUST keep the order: the `DataContractSerializer` skips
elements it does not find at the expected position.

### 3.4 Unknown and missing elements

A reader MUST ignore elements it does not know and MUST NOT fail on a missing optional element. Altium Designer accepts
a file of `FormatVersion` 2 that lacks every element added since; it opens it without a message and saves it with the
missing elements added: `BoardLayersGeometryInformation`, `BoardProjectionInformation`, `DocumentId` (nil),
`EmbeddedInformation`, `FeatureData`, `FormatAppVersion`, `InvertedMaskCleaned`, `IsPanel`, `LastUpdate`,
`LayoutDrawingData`, `MbaInformationData`, `MeasurementSystemV2`, `ParametersData`, `ViewMode`, `WiringDiagramData`,
`WiringListInformationData`. Its behaviour for an unknown element or an element out of order is not specified (§11).

### 3.5 Shadow elements `…V2`, `…V3`

Many properties that are enumerations written as names have a twin written as an integer: `Rotation` = `Ccw0` and
`RotationV2` = `0`, `ViewSide` = `Top` and `ViewSideV2` = `0`, `Units` = `Metric` and `UnitsV2` = `0` (the pairs are
listed in Appendix A.1). The integer is the stable value. Where both are present they agree except in the cases of A.1;
a reader SHOULD prefer the integer when present and fall back to the name. A writer SHOULD write both.

Altium Designer reads the twins as follows. When name and integer disagree, the integer wins and the name is rewritten
from it (`TextPosition` `Inside` with V2 3 is saved as `OutsideAligned`/3; `ViewSide` `Top` with V2 1 as `Bottom`/1). A
name without its integer is read and the integer is added (`OutsideAligned` → 3, `Left` → 2). An integer without its
name is read and the name is added. An integer outside the enumeration is replaced by 0 and its name
(`TextPositionV2` 4 → `Outside`/0, `ArrowPositionV2` 2 → `Inside`/0), without a message.

Two cases are not plain mirrors: `BoardComponent` `Side` can be `Other` where `SideV2` is empty and `SideV3` is `Top`,
and `LayerPairsData` `HightLayerV3`, `LowLayerV3` repeat `HightLayer`, `LowLayer` (sic, both spelled `Hight`).

---

## 4. Value encoding and units

### 4.1 Scalars

| Type | Encoding |
|---|---|
| boolean | `true`, `false` (lower case) |
| integer | decimal, optional `-`; `-1` is used for "automatic" in precision elements (`ValuePrecision`, `DualValuePrecision`) |
| double | invariant culture, `.` separator, round-trip precision (up to 17 significant digits, e.g. `18.897637795275593`; `-1.4032955127785321E-14` with an `E` exponent for small values) |
| string | XML-escaped text; backslashes in file names are plain (`<folder>\<name>.PcbDoc`); an empty string is `<X/>` |
| date-time | ISO 8601 UTC with 7 fractional digits and `Z`: `2025-01-02T03:04:05.1234567Z`; null is `i:nil` |
| GUID | not used in the model; item and note identifiers are 32 lower-case hex digits without hyphens (`NoteElement/Id`); the `…GUID` elements (`ItemGUID`, `RevisionGUID`, `VaultGUID`) are `i:nil` |
| enumeration | the member name (`Top Left`, `Ccw90`) or, in `…V2` twins, its integer (§3.5, Appendix A) |
| image | `Picture/Bitmap`: base64 of a PNG file (the text starts `iVBORw0KGgo`); `Bitmap2` is `i:nil` or absent |

### 4.2 Units and coordinate system

All lengths in the drawing are in **drawing units of 1/96 inch** (CSS pixels): 1 unit = 0.264583 mm, 1 mm = 3.7795275590551
units: an A3 sheet is `Width` 1587.4015748031497 × `Height` 1122.5196850393702 (420 × 297 mm), A4
is 1122.5196850393702 × 793.7007874015749, ANSI B is 1632 × 1056 (17 × 11 in); the grid `GridSize` 18.897637795275593 is
5 mm; `SnappingDistance` 11.338582677165356 is 3 mm; the line thickness 0.7559055118110237 is 0.2 mm; the default margin
9.9998740157480324 is about 10 units. NOTE: font sizes (`FontStyleData/Size` 12, 10, 8…) are probably in points. Board
geometry in the snapshots (§6.13) is in the same units, but in a board coordinate system with its origin offset (e.g. the
outline of a board 30 mm wide can start at `X` 377.95, which is 100 mm), so a view's scale and `Location` map it onto the
sheet. Rotation angles are in degrees, counter-clockwise (`ManualRotation` `-90.000000000000014`), written as doubles
with rounding noise.

The sheet origin is at the lower-left corner and `Y` grows upward (a sheet number text in a title block lies at `Y`
19.3 on a 1122.5 high sheet, i.e. at the bottom). The exact meaning of `Rect/Y` for each `Anchor` is not specified
(§11).

### 4.3 Colours

Two forms:

* `{A,B,G,R}` — four elements of 0 to 255, in alphabetical order, in the default namespace: `<Color><A>255</A><B>0</B><G>0</G><R>0</R></Color>`
  (all colours of the drawing items, styles and `DocumentOptions/GridColor`).
* WPF colour: the same with eight elements, `a:A a:B a:G a:R a:ScA a:ScB a:ScG a:ScR` in the System.Windows.Media
  namespace, where `Sc*` are the linear (scRGB) values 0 to 1 (`ScR` 0.215860531 for `R` 128): `BorderColor`, `SheetColor`,
  `SilkScreenColor`, the colours inside `ViewComponentDisplaySettingsData`, `DefaultComponentDisplaySettings`.

A reader SHOULD use `A,R,G,B`; a writer writing the WPF form MUST write consistent `Sc*` values. NOTE: the `Sc*` values
appear to follow the sRGB transfer function.

### 4.4 Points, rectangles, sizes

`<Location><X/><Y/></Location>`, `StartPoint`, `EndPoint`, `Center`, `ManualOffset`, `ExtensionsDirection` (a unit
vector) are `{X, Y}`. `Rect` is `{Height, Width, X, Y}`; `Size` is `{Height, Width}`; `Margin` is `{Bottom, Left, Right, Top}`
(all alphabetical). `Scale` is `{Denominator, Numenator}` (sic: `Numenator`), e.g. 3/2 for 1.5:1.

### 4.5 Text substitutions

A string value in a text item, title or table cell that begins with `=` names a parameter and is replaced by its value
when the sheet is shown: `=DocumentName`, `=SheetNumber`, `=ItemRevision`, `View from =ViewSide side (Scale =ViewScale)`.
In the middle of a string the `=Name` token is replaced as well (title `=ViewLayerName (Scale =ViewScale)`). The
parameter names are those of §6.4 (Draftsman "special strings").

### 4.6 Embedded XAML

`Item<Table>/Payload` holds an XML-escaped WPF flow-document fragment (`&lt;Table CellSpacing="0" …
xmlns="http://schemas.microsoft.com/winfx/2006/xaml/presentation"&gt;&lt;Table.Columns&gt;&lt;TableColumn Width="67.2" /&gt;…`)
with the cell text, fonts and widths (§6.8). It is a second copy of the table contents next to `Rows` (§6.16).

---

## 5. Document model

The root element `Document` has these children in this order; an element present only from some `FormatVersion` is
marked.

| # | Element | Content | Since |
|---|---|---|---|
| 1 | `Id` | always `0` | 2 |
| 2 | `ArrowStyles` | `ArrowStyleData` list (§6.3) | 2 |
| 3 | `BillOfMaterialsInformation` | BOM snapshot or nil (§6.13) | 2 |
| 4 | `BillOfMaterialsLogic` | BOM column settings (§6.14) | 2 |
| 5 | `BoardAssemblyInformation` | assembly snapshot or nil | 2 |
| 6 | `BoardFabricationInformation` | fabrication snapshot or nil | 2 |
| 7 | `BoardLayersGeometryInformation` | layers geometry snapshot | 20 |
| 8 | `BoardProjectionInformation` | projection snapshot (often nil) | 22 |
| 9 | `DocumentId` | 8 upper-case letters (e.g. `ABCDEFGH`), one per document | 20 |
| 10 | `DocumentOptions` | §6.2 | 2 |
| 11 | `DrillTableInformation` | drill snapshot or nil | 2 |
| 12 | `DrillTableLogic` | drill table settings (§6.14) | 2 |
| 13 | `EmbeddedInformation` | empty or nil | 22 |
| 14 | `FeatureData` | §1.4 | 22 |
| 15 | `FillStyles` | §6.3 | 2 |
| 16 | `FontStyles` | §6.3 | 2 |
| 17 | `FormatAppVersion` | §1.4 | 20 |
| 18 | `FormatVersion` | §1.4 | 2 |
| 19 | `InvertedMaskCleaned` | `true` | 20 |
| 20 | `IsPanel` | `true` when the source is a panel document, else `false` | 20 |
| 21 | `ItemGUID` | nil | 2 |
| 22 | `LastUpdate` | date-time of the last update from the board, or nil | 20 |
| 23 | `LayerStackInformation` | layer stack snapshot or nil | 2 |
| 24 | `LayerStackLogic` | layer stack table settings (§6.14) | 2 |
| 25 | `LayoutDrawingData` | nil | 24 |
| 26 | `LineStyles` | §6.3 | 2 |
| 27 | `MbaInformationData` | nil | 24 |
| 28 | `MeasurementSystem`, `MeasurementSystemV2` | `Metric`/`0` or `Imperial`/`1` | 2 / 20 |
| 29 | `Pages` | §6.5 | 2 |
| 30 | `Parameters` | §6.4 | 2 |
| 31 | `ParametersData` | PCB and project parameter snapshots | 22 |
| 32 | `RevisionGUID` | nil | 2 |
| 33 | `SourceDocumentName` | full path of the PCB document the drawing is bound to, as it was when saved | 2 |
| 34 | `VaultGUID` | nil | 2 |
| 35 | `ViewMode` | `Continuous` | 20 |
| 36 | `WiringDiagramData`, `WiringListInformationData` | nil | 24 |

The order is the ordinal order of the element names after `Id`. `SourceDocumentName` is the only link to the PCB: the
views also carry `BoardSourceName` (§6.10). Both are absolute paths on the machine that last saved the file
(`<folder>\<name>.PcbDoc`) and are re-resolved by *Import Changes From Board* (§8).

---

## 6. Reference

### 6.1 Identity and version

See §5 and §1.4. **Re-save behaviour.** Altium Designer 26 re-saving any older file (`FormatVersion` 2, 20 or 22)
writes `FormatVersion` 24 and `FormatAppVersion` 24.6 (`_Build`, `_Revision` -1). A re-save upgrades the file
silently: it adds the elements of §3.4, keeps `SourceDocumentName`, `LastUpdate` and `DocumentId` as they were (nil
stays nil, except that a nil `LastUpdate` of a template opened as a drawing becomes `0001-01-01T00:00:00`), and keeps
item ids, page ids and template paths. It writes the file at the same path without a backup copy. `DocumentId` is a
random 8-letter identifier, kept on save. In the shipped templates `SourceDocumentName` holds a path that has no
meaning for the user.

### 6.2 `DocumentOptions`

Document-wide display and data settings (elements in alphabetical order; `…V2` twins per §3.5). The meanings given
below are derived from the element names and values and are informative.

| Element | Meaning / values |
|---|---|
| `AssemblyVariant`, `AssemblyVariantV2` | assembly variant shown: a variant name, `[All Variants]` / `[No Variations]` (the V2 text differs for "all variants") |
| `BomDataSource`, `BomDataSourceV2` | `Plate` (0) or `Project` (1): where BOM data come from |
| `BomGroupPattern` | list of `BomColumn` (`BomColumnType`, `SchematicParameter`) that group BOM lines; default one column `Comment` |
| `BorderColor`, `SheetColor`, `GridColor` | colours (§4.3); default border black, sheet white, grid 216/216/216 |
| `BottomAssemblyLayerId`, `TopAssemblyLayerId` | drawing layer numbers of the assembly layers (§6.15), nil by default |
| `DecimalSeparator` | nil (= use locale) |
| `DualUnits`, `DualUnitsV2`, `DualNominalPrecision`, `DualTolerancePrecision`, `PrimaryNominalPrecision`, `PrimaryTolerancePrecision` | dimension formatting: dual-unit system (`Metric`/`Imperial`, 0/1) and precisions |
| `FontStyleId` | id of the document font in `FontStyles` (§6.3) |
| `GridMultiplier`, `GridSize`, `GridVisible` | grid, 18.8976 units = 5 mm, multiplier 10 |
| `IterateZonesAcrossSheets`, `ZoneLetterPosition` (`Columns`), `ZoneOrigin` (`TopLeft`) | sheet zone labelling |
| `LayerColors`, `LayerColorsV2` | `a:` dictionary of layer colours, normally empty |
| `LineStyleSettings` | `DashPatternPresets` of `LineDashPatternPresetData` (`DashPattern`, `Id`, `IsSystem`, `Name`): the system presets `Solid` (0, nil pattern), `Dashed` (1: 2.5,1.25), `Phantom` (2), `Chain` (3), `Center` (4) with `a:double` pattern lengths, and any user presets |
| `NonFittedComponentDisplayMode` (`Hide`, `MeshBox`; V2 0/1), `NonFittedFontMaxSize`, `NonFittedFontMinSize`, `NonFittedFontStyleId`, `NonFittedHatchingPatternStyleId`, `NonFittedText`, `NonFittedTextColor` | how not-fitted components are drawn |
| `NotesOrder`, `ProjectionHoleDisplayMode`, `RemoveLeadingZeros` | later additions (`FormatVersion` 22/24) |
| `Scale` | document scale `{Denominator, Numenator}` (1/1 by default) |
| `SnapEnabled`, `SnapToCircleCenters`, `SnapToComponentReferences`, `SnapToGrid`, `SnapToLineCenters`, `SnapToPrimitiveBoundaries`, `SnapToVertices`, `SnapToVisible`, `SnappingDistance`, `SnappingDistanceMultiplier` | snap settings |

### 6.3 Styles

Style tables are referenced by `Id` from items (`FontStyleId`, `LineStyleId`, `StyleId`, `FillStyleId`, `ArrowStyleId`).
The ids are small integers, unique within their table, starting at 1; a table may be empty (`<LineStyles/>`).

* `FontStyleData`: `Id`, `Decorations` (`None`, `Bold`, `Italic`, `Underline`), `DecorationsV2` (0, 2, 1, 4: a flag set;
  combinations are not specified), `FamilyName` (`Arial`, `Century Gothic`, `Arial Narrow`, `Times New Roman`, …),
  `Size` (12, 10, 8, also non-integers such as 5.5873).
* `LineStyleData`: `Id`, `Color`, `DashPattern` (nil = solid, or `a:double` lengths), `DashPatternPresetId`
  (nil, 0 solid, 1 dashed… ids of `LineStyleSettings`), `Thickness` in units (0.3779527559055118 = 0.1 mm,
  0.7559055118110237 = 0.2 mm, 1.8897637795275593 = 0.5 mm), `ThicknessPresetId` (nil, 1, 2, 4).
* `FillStyle`: `Id`, `Color`, `HatchBackColor`, `HatchLineThickness`, `HatchSpacingScale`, `Pattern`/`PatternV2`
  (`Solid` 0, `Ansi31` 1, `Ansi37` 2), `Rotation`.
* `ArrowStyleData`: `Id`, `FullLength`, `HeadStyle`/`HeadStyleV2` (`None` 0, `FilledArrow` 1, `FilledCircle` 2), `Length`
  (12.47244094488189 ≈ 3.3 mm), `Width`.

The behaviour for a reference to an `Id` that is not in the table is not specified (§11).

### 6.4 `Parameters`

`Parameters/DrawingDocumentParameterData`: `Name`, `Value` (nil in templates and in an empty drawing; text in user
drawings), and from the newer versions `Version`. The names are the special strings a sheet can use (§4.5).
All files have: `CurrentDate`, `CurrentTime`, `Date`, `Time`, `DocumentFullPathAndName`, `DocumentName`, `DocumentScale`,
`DocumentUnits`, `ModifiedDate`, `VersionControl_RevNumber`, `ProjectName`, `Revision`, `SheetNumber`, `SheetTotal`, `ViewLayerName`,
`ViewSide`, `ViewScale`, `ViewLabel`, `ViewVariantName`; later files add `BOMPageNumber`, `BOMTotalPages`, `VersionControl_PrjFolderRevNumber`,
`VersionControl_PCBDocumentRevNumber` (with `…Short` variants), `SheetNumber_OneSheet`, `FootprintName`, `ComponentName`,
`Application_BuildNumber`, `HoleName`. A template can add user parameters (such as `Title`, `Organization`, `Engineer`,
`DrawnBy`, `DocumentNumber`, `CompanyName`, `CheckedBy`, `Author`, `ApprovedBy`, `QA`, `ApprovedByManufacturer`).
`Document/ParametersData` holds `PCBParameters`, `PCBParametersV2`, `ProjectParameters` snapshots of the PCB document's
and the project's parameters. Whether they are used in `=Name` substitutions is not specified.

### 6.5 Pages

`Pages/Page`, one or more per document. Children in order:

| Element | Meaning |
|---|---|
| `Id` | page id, from the same counter as item ids (e.g. 1, 76, 142, 1871 in one file, i.e. not 1, 2, 3) |
| `HorizontalZoneCount`, `VerticalZoneCount` | number of zones along each axis (e.g. 4–24 and 2–16) |
| `Items` | the items of the sheet (§6.6), usually in ascending `Id`; a reader MUST NOT rely on the order |
| `Margin` | `{Bottom, Left, Right, Top}` in units (10, 19.2, 48, …) |
| `SheetSizingMode` | `StandardSize` or `FromTemplate` |
| `ShowZones` | `true` |
| `Size` | `{Height, Width}` of the sheet in units |
| `StandardSizeName` | `A0`…`A4`, `ANSI B`…`ANSI D` or nil. The name is not reliable: a page with `FromTemplate` and `A0` can have the A3 size; the size is authoritative |
| `TemplateFileName` | absolute path of the sheet template (`<folder>\<name>.DwsDot`, or `<folder>\<name>.SchDot`), nil or empty when the sheet is a standard size |

Sheet contents that come from a template (frame, title block) are ordinary items with `OriginatedFromTemplate` = `true`;
items the user placed have `false`.

### 6.6 Items (common)

`Items/Item` with `i:type` = the item type. Known types: `Text`, `Line`, `Rectangle`, `Picture`, `BoardAssemblyViewData`,
`LinearDimension`, `Circle`, `BoardFabricationViewData`, `Callout`, `BillOfMaterialsView`, `ComponentViewData`,
`DrillTableBoardView`, `LayerStackLegendView`, `BoardRealisticViewData`, `Note`, `DrillViewView`,
`TransmissionLineTableData`, `Table`, `BoardProjectionViewData`, `OrdinateDimensionsItem`. Altium Designer has further
item kinds that are not specified here (arc, center mark, comments thread, datum feature, feature control frame,
surface finish, region, section view, counter hole view, board detail view, wiring diagram view, layout drawing view,
connection table). Writers and readers MUST be prepared for `i:type` values not listed here (§10).

Base members of every item:

| Element | Meaning |
|---|---|
| `Id` | integer, unique within the document (ids are drawn from one counter for pages and items) |
| `Anchor` | `Top Left` or `None`. Its exact meaning is not specified (§11). NOTE: it probably names the corner of the item box that `Location` / `Rect` refers to |
| `OriginatedFromTemplate` | whether the item came from a sheet/document template (§7); such items are not editable by the user |

`Location` (`{X,Y}`) places a view or table whose size is computed; `Rect` places a text, picture, rectangle or table
with a fixed box; lines use `StartPoint`/`EndPoint`. `Rotation`: see below.

**Rotation.** Items rotate in steps of 90°: `Rotation` is `Ccw0`, `Ccw90`, `Ccw180`, `Ccw270`, accompanied by
`Rotation2` = 0, 90, 180, 270 in the newer versions. `Rectangle/Rotation` and `Table/Rotation` are plain numbers (`0`)
without the `Ccw` enum; views have `Rotation` `Ccw0` and `RotationV2` 0.

### 6.7 Drawing primitives

* **`Line`**: `StartPoint`, `EndPoint`, `StyleId` (a `LineStyles` id). No `Version`.
* **`Rectangle`**: `Rect`, `LineStyleId`, `FillStyleId`, optional `Rotation` (number) and `Version` = 1.
* **`Circle`**: `Center`, `Radius`, `LineStyleId`, `FillStyleId`, `Version` = 1.
* **`Picture`**: `Rect`, `Bitmap` (base64 PNG), `Bitmap2` (nil), `MaintainAspectRatio`, `Rotation`, `Rotation2`.
* `Arc`, `Polyline` and `Region` items are not specified.

### 6.8 Text, notes, tables, callouts

* **`Text`**: `Text` (string, may start with `=`, §4.5; may end in a blank), `Rect` (a fixed box; the text is
  clipped or scaled by `ClipToBounds`), `FontStyleId` (used when `UseDocumentFont` = `false`; with `true` the document font
  `DocumentOptions/FontStyleId` applies), `Color`, `FillStyleId` (a background fill; absent in older files),
  `HorizontalAlignment` (`Left`, `Center`), `VerticalAlignment` (`Top`, `Center`, `Bottom`), `Rotation`/`Rotation2`, `Version` = 1.
* **`Note`**: a numbered list placed at `StartPoint`: `Title`, `TitleVisible`, `TitleFontStyleId`, `TitleTextColor`, `TitleFont`
  (nil), `ElementFontStyleId`, `ElementFont` (nil), `ElementTextColor`, `UseDocumentFontForTitle`, `UseDocumentFontForElements`,
  `HorizontalSpacing`, `VerticalSpacing`, `Width` and `Elements/NoteElement` with `Id` (32 hex digits), `Text`, `BorderStyle` (`None` 0,
  `Square` 1, `Circle`, a numeric `BorderStyleV2`).
* **`Table`** (free table; cell record in §6.16): `Rect`, `Rows/ArrayOfTableCell` (rows, each with its cells),
  `ColumnWidth`, `RowHeight`, `CellPaddingHorizontal/Vertical`, `CellBackgroundColor`, `TextColor`, `TextFontId`,
  `HorizontalTextAlignment`, `VerticalTextAlignment`, `LineStyleId`, `InnerLineStyleId`, `FillStyleId`, `Title`, `IsShowTitle`,
  `TitleFontStyleId`, `TitleTextColor`, `UseDocumentFont`, `UseDocumentFontForTitle`, `HorizontalAlignment`, `VerticalAlignment`,
  `Version` = 1, `Payload` (§4.6) and `ElementItems` (the title as a `LinkedTextDrawingItemData`). `HorizontalAlignment`/
  `VerticalAlignment` take the values 0 and 2 on views and tables; their meaning is not specified (§11).
* **`Callout`**: `Leader`, `Sources`, `TargetAnchor`/`TargetAnchors` (snaps, §6.9), `Prefix`, `Symbol` (0), `SymbolContour`,
  `SymbolReference` (0.5), `ArrowStyleId`, `BorderAutoSize`, `BorderWidth`/`BorderHeight` (37.795275590551178 = 10 mm), `BorderLineStyleId`,
  `ElbowLength`, `ElbowPosition` (`Left`, `Right`, V2 1, 0), `ElbowStyle` (`ElbowBeforeTag`, V2 1), `FontStyleId`,
  `ForegroundTextColor`, `BackgroundColor`, `LineStyleId`, `UseDocumentFont` (full member list in C.1).

### 6.9 Dimensions and anchors

* **`LinearDimension`**: `StartAnchor`, `EndAnchor`, `DimensionReferencePoint` (a point that fixes the offset of the
  dimension line), `ExtensionsDirection` (unit vector), `ExtensionLinesGap`/`ExtensionLinesOffset`, `ArrowStyleId`,
  `DimensionLineStyleId`, `ExtensionLineStyleId`, `ArrowPosition` (`Inside`, V2 0), `TextPosition` (`InsideAligned`, V2 2;
  A.1), `TextPrefix`, `TextSuffix`, `AdditionalText`, `ShowAdditionalText`,
  `IsValueOverridden`/`OverriddenValue`, `ValuePrecision`, `Units`/`UnitsV2`, `DualUnits`/`DualUnitsV2`, `ShowDualUnits`,
  `UseDocumentUnits`, `UseDocumentDualUnits`, `ShowUnitNames`, `ToleranceType`/`ToleranceTypeV2` (`None` 0), `PositiveTolerance`,
  `NegativeTolerance`, `TolerancePrecision`, `ToleranceFontStyleId`, `ToleranceTextColor`, `ToleranceUseDocumentFont`,
  `FontStyleId`, `UseDocumentFont`, `TextColor`, `HasBrokenSnaps`.
* **Anchor record** (`StartAnchor`, `EndAnchor`, callout targets): `AnchorType`/`AnchorType2`/`AnchorTypeV3` (`Snap` = 2,
  A.1), `PointOnPage` and `ContentPoint` (`{X,Y}`; equal when the anchor is a snap), `Snap`, `SnapPointOffset`,
  `SnapTargetItemId` (the `Id` of the board view whose geometry is snapped to), `SnapId`/`SnapIdV2` (a text key that finds
  the snapped geometry, e.g. `GI|Board Outline|Line: 100.0, 200.0, 100.0, 300.0` or
  `GI|Board OutlineSectorPoint31|Point: 150.0, 250.0`: group `GI`, geometry name, kind, coordinates in board units),
  `SnapDesignationData`/`SnapDesignationDataV2` (`Outline` 5, `Cutout` 7).
  `Snap` = `{Arc (nil), GroupId (`GI`), ItemId (`Board Outline`), Points (2 points), SnapDesignation, SnapType (2)}`.
  NOTE: `HasBrokenSnaps` probably marks a dimension whose snap keys no longer match the board after an update.
* **`OrdinateDimensionsItem`**: `BaseLineDirection`, `BaseLineOffset`, `DimensionAnchors`, `DimensionAnchorInfos`, `ArrowStyle`,
  `ExtentionLineTextTransition` (sic), and the shared dimension settings (C.1).

### 6.10 Board views

Every board view is an item with a `Location`, a `Scale` and the name of the PCB it shows. Common view members (in the
member order of §3.3): `BoardSourceName` (absolute path of the PCB), `CustomScale` and `UseCustomScale` (a custom scale; when
`false` the scale comes from `Scale`/the sheet fit), `Scale` (`{Denominator, Numenator}`), `Title` (e.g. `View from =ViewSide side
(Scale =ViewScale)`), `ShowTitle`, `TitleColor`, `TitleFontStyleId`, `UseDocumentFontForTitle`, `Rotation`,
`RotationV2`, `Location`, `ElementItems` (§6.12), `ProjectionInformation` (nil), `HorizontalAlignment`/`VerticalAlignment`, `Size`.

* **`BoardAssemblyViewData`**: `ViewSide` (`Top` 0, `Bottom` 1, `Left` 2, `Right` 3, `Front` 4, `Back` 5),
  `BoardShapeLineStyleId`, `ComponentLineStyleId`, `ComponentDisplaySettings` (one per component, §6.12),
  `DefaultComponentDisplaySettings`, `HoleDisplayMode` (`MinimumDiameter`, `ShowAll`), `MinimumHoleDiameter`,
  `ShowSilkScreen`, `SilkScreenColor`, `SilkScreenDisplayMode` (`None`, `WithComponents`), `ShowNoBom`, `ShowedLayers` (list of
  `BoardLayerDisplayData` {`Color`, `V7LayerId`, `Visible`}), `UseProjection`, `ViewComponentDisplaySettingsData` (colours and flags
  for pads, mask, paste, topology), `BondWiresDisplayMode`, `DesignatorFontStyleId`.
* **`BoardFabricationViewData`**: `LayerV6Id`, `LayerV7Id` (the PCB layer shown: 1 top layer, 32 bottom, 33…38 overlay/paste/mask,
  67108894 …, numbered as in §6.15; `LayerV6Id` is 1 whatever `LayerV7Id` says, so only `LayerV7Id` names the layer),
  `DrawingMode` (`Full`, V2 0), `PolygonFillMode` (`Filled`), `FullDrawingColor`, `DefaultLayerColor`,
  `UseDefaultLayerColor`, `ShowOutOfBoardCopper`, `SimplifiedDrawingLineStyleId`, `BoardShapeLineStyleId`, `ViewSide` (`Top` V2 1, `Bottom` V2 2).
* **`BoardProjectionViewData`** (isometric): `ViewSide` (`ISOTop`, `ISOBottom`), `Variant` (`Document`), `ShowNoBom`.
* **`BoardRealisticViewData`**: `Width`, `Height`, `MaintainAspectRatio`, `Settings` (render settings blob), `HorizontalAlignment`,
  `VerticalAlignment`; the rendered picture is in the `BoardProjectionInformation`/`RealisticBitmaps` snapshot (§6.13).
* **`ComponentViewData`** (single-component detail): `ComponentDesignator`, `DistanceToBoard`, `ViewSide` (`Front` 4, `Right` 3),
  `UseProjection`, `ShowSmdPads`, `ShowThroughHolePads`, `SmdPadsColor`, `ThroughHolePadsColor`, `Variant`.
* **`DrillViewView`**: `LayerPair`, `LayerPairV2` (nil), `ViewSide`, `BoardLineStyleId`, `TextColor`, `Version`.

### 6.11 Table views

Computed tables (their rows are produced from the board snapshots on each update): `BillOfMaterialsView` (`DataSourceKind`
`Project`/`Plate`, `DataSource` (−1, or a view `Id`), `ShowedColumns` (`BomColumnInfo` list), `ShowNotFitted`, `CurrentVariation`
{`SelectionType`/V2 (`AllVariants` 0, `ByVariant` 1), `Variant`}, `EvenRowColor`, `NonEvenRowColor`, `LimitPageHeight`, `MaxPageHeight`
200, `PageGroupId`, `CurrentPage`, `ShowEmptyLines`, `IsTableHeaderBottom`, `ViewMode` `Base`/`Consolidated`, `ViewSide` `All`),
`DrillTableBoardView` (`ColumnNames`, `ColumnQueue`, `ColumnWidths`, `Columns`, `OrderRule`, `PadsVias`/V2 (`All` 3),
`PlatedNonPlatedVisibility`/V2, `LayerPair`, `TopLayer`, `BottomLayer`, `IsShowFooter`, `ShowUnits`, `MetricPrecision`,
`ImperialPrecision`, `EvenLineColor`, `NonEvenLineColor`, `Version` 2/3), `LayerStackLegendView` (`SourceStack`, `SourceStackId`,
`ViewWidth`, `ViewLayerHeight`, `MinLayerHeight`, `MaxLayerHeight`, `CoreViewLayerHeight`, `PrepregViewLayerHeight`,
`BetweenLayersSpace`, `RelationWidth`, `HatchedLineStyleId`, `HatchSpace`, `ShowTrueWidth`, `DrawBreakLine`, `IsShowDrillPairs`, per-kind font and
colour of signal, dielectric and other layers, `Version` 1) and `TransmissionLineTableData` (`Columns`, `VisibleLines`,
`RowsFontStyle`, `CaptionFontStyle`, `OddRowColor`, `EvenRowColor`). They all share `Title`, `IsShowTitle`, `Units`/`UnitsV2`,
`DualUnits`, `UseDocumentUnits`, `UseDocumentDualUnits`, `ShowDualUnits`, `ShowUnitNames`, `ValuePrecision`, `DualValuePrecision`
(−1 automatic), `LineStyleId`, `TextColor`, `UseDocumentFont`, `LabelFontStyleId`, `TitleFontStyleId`, `TitleTextColor`.

### 6.12 `ElementItems`

`ElementItems/ElementItemData` are per-element display overrides inside a view or table, with `i:type`:

* **`LinkedTextDrawingItemData`**: the title (or other linked caption) of the owner: `Name` (`Title`), `Title` (text with `=` tokens),
  `Color`, `FontStyleId`, `UseDocumentFont`, `HorizontalAlignment` (+V2), `VerticalAlignment` (+V2), `IsShow`, `ManualPositioning`,
  `ManualOffset` `{X,Y}`, `Scaled`.
* **`BoardComponentElementItemData`** (in board views): one per board component: `Name` = the component's designator
  (e.g. `R1`), `ComponentName` (footprint/component name), `Designator`, `DisplayDesignator` (nil), `Color`,
  `DesignatorData` (11 children: `Location`/`LocationV2` `Center` 0, `CenterFit` 1, `Manual` 12, `TextOrientation`
  `AlongTheComponent`, colour, font, offsets), `GeometrySource`/`V2` (`Default` 0, `BodyProjection` 1, `BodyProjectionSimple` 2),
  `HatchingPattern`, `IsShow`, `Matrix` (6 values: a 2×3 transform of the component to the sheet), `ReferenceMarkerDisplayMode`/V2
  (`None` 0, `InsideContour` 1).
* `BoardAssemblyViewData/ComponentDisplaySettings/ComponentDisplaySettings`: older per-component record of the same
  information (`ComponentDesignator`, `ManualRotation` in degrees, `ManualOffset`, `ManualScale`, `ShowComponent`, `ShowDesignator`,
  `DesignatorLocation`, `TextOrientation`, `ComponentGeometrySource`, colours). Both lists coexist in files of `FormatVersion` 22 and 24.

### 6.13 Board data snapshots

These sections are copies of PCB data made when the drawing was created or updated from the board (*Import Changes From
Board*). Views draw from them; the drawing does not read the PCB when it is displayed. All use the same units as the sheet,
in board coordinates (§4.2). Structure (the element lists are in C.3):

* **`BoardAssemblyInformation`**: `BoardOutline` (a `Segments` list of `Segment` {`Kind`/`KindV2` `Line` 0, `Arc` 1, `Point`, `Center`, `Angle1`, `Angle2`, `Radius`};
  one segment is a vertex of the polyline, an arc segment carries centre, radius and angles), `BoardOutlineBounds`, `BoardBounds{Top,Back,Right}`, `BoardThickness`,
  `Cutouts`, `Holes` (`Hole`: `CenterPoint`, `Designator`, `Description`, `HoleSize`, `HoleType` `Pad` 0/`Via` 1, `BottomLayer`/`TopLayer`
  (+`…Name`, +`…Shape`), `Geometry/PrimitiveItem` with `Arcs`, `Polygons`, `Unis`), `ComponentTypes` (`ComponentType` {`Id`, `AssemblyDrawing`,
  `Bodies/Body` {`AssemblyDrawingTop`/`Bottom` with `Contours/Contour/Segments`, `BodyType`/V2, `BoardSide`/V2}}), `LayersGeometry`
  (`BoardLayerPrimitivesGeometry` {`Layer` {`Name`, `Color`, `Thickness`, `IsElectrical`, `IsMechanical`, `IsOverlay`, `IsPasteMask`,
  `IsSolderMask`, `MaskInverted`, `V6LayerId`, `V7LayerId`}, `Primitives` (nil or `Primitive` {`PrimitiveType`/V2: `Arc` 0, `Fill` 1, `Pad` 2, `Poly` 3,
  `Region` 4, `Text` 5, `Track` 6, `Via` 7})}), `Variants`, `DefaultUiFilter`/V2 (`BomItems` 3), `RouteToolPathLayerId`, `WireBonding`.
* **`BoardFabricationInformation`**: `BoardOutline`, `Cutouts`, `LayersGeometry` (as above), `OriginalBoardOutline`, `OriginalCutouts`.
* **`BoardLayersGeometryInformation`**: `LayersGeometry` only (+`Id`, `LastUpdate`).
* **`BoardProjectionInformation`** (`FormatVersion` 22+; often nil): `BoardOrigin`, `ComponentProjections`, `MbaProjections`, `ProjectionData`,
  `RealisticBitmaps` (the rendered picture of the realistic view).
* **`ParametersData`**, **`LayerStackInformation`** (a snapshot of the board's layer stack, whose source data are
  specified in `STACKUP-FORMAT.md` §8 and `PCBDOC-FORMAT.md` §6.1.6; `BoardLayerStackData/BoardLayerStack` {`Id` `{GUID}`, `IsFlex`, `Name`, `Regions`, layers
  with `StackLayerBoardLayerData` {`GoalType`/`GoalTypeV2`: `Dielectric` 0, `Signal` 1, `PasteMask` 3, `SolderMask` 5, `Legend` 7, `Other` 15},
  `LayerPairs`, `HolesDatas`, `LayerPairsData`, `TransmissionLineStructure`, `Version`), **`DrillTableInformation`** (`Holes`, `HolesV2`, `CounterHoles`, `Version`),
  **`BillOfMaterialsInformation`** (see §6.14).

Each snapshot has its own `Id` (0) and `LastUpdate` (UTC time of the snapshot, or nil). Snapshots are nil
(`<BoardAssemblyInformation i:nil="true"/>`) in templates and in a drawing that is not bound to a board. NOTE: a nil
snapshot probably also marks a drawing whose update from the board has not been done.

### 6.14 BOM, layer stack and drill logic

* `BillOfMaterialsLogic`: `ColumnNames` (`a:` dictionary), `DataSource` (`Plate`, `Project`), `GroupPattern` (`BomColumn` list), `TableValues` (dictionary).
  `BillOfMaterialsInformation`: `BoardComponents` (the board's components as `BomGroup` → `Components/BoardComponent` {`Comment`, `ComponentKind`/V2 (`Standard` 0),
  `Description`, `DesignItemId`, `Designator`, `Flipped`, `FootprintConfiguration`, `FpgaDisplayMode`, `GroupNum`, `Height`, `Id` (8 letters), `IsBga`,
  `IsConfigurableFootPrint`, `ItemGuid`, `Side`/`SideV2`/`SideV3` (`Top` 0, `Bottom` 1), …}), `ProjectComponents`, `ActiveBomComponents`, `SchematicComponents`, `BomData`/`BomData2`
  (tuples with `m_Item1` {`BomColumnType`/V2: `Index` 0, `Pattern` 1, `Designator` 2, `Quantity` 3, `Comment` 4, `Description` 5, … `Parameters` 31, `ParameterSource`/V2: `psSCH` 0,
  `psPCB` 1, `psVault` 3, `psBOM` 7}), `Variants`.
* `LayerStackLogic`: `ColumnNames` (dictionary: 0 `Layer`, 1 `Material`, 2 `Thickness`, 3 `Dielectric Material`, 4 `Type`, 5 `Gerber`, −3 `Visible`, −2 `Pattern`),
  `ShowedColumns` (`a:int` list, e.g. 1 0 2 3 4 5), `HidedLayers`, `Patterns` (`TupleOf…` of {`GoalType` name, an int, a `FillStyle`} per layer kind: `PasteMask`, `Legend`, `SolderMask`, `Signal`,
  `InternalPlane`, `Dielectric`), `PatternsV2`, `TableLayerValues`, `TotalName` (`Total thickness`), `TotalValue`.
* `DrillTableLogic`: `AssignedSymbols`, `DefaultSymbolSize`, `DefaultSymbolViewSize`, `Grouping` (`a:int`: 2 10 3), `SymbolFontStyle`, `SymbolLineStyle` (a `LineStyleData`-like
  record with `Color`, `Thickness` 0.4), `SymbolSizeUnlocked`, `SyncSymbolsWithPcb`.

### 6.15 Layer numbers in a drawing (`V7LayerId`, `LayerV7Id`, `…LayerId`)

A drawing does **not** store the PCB document's V7 layer ids (`PCBDOC-FORMAT.md` §5.7.2). Its `V7LayerId` is the layer's
**V6 layer number** wherever the layer has one (1 Top, 2–31 mid layers, 32 Bottom, 33–38 overlay, paste, solder, 57–72
Mechanical 1–16, …), and **0x04000000 + n** (67 108 864 + n) for a mechanical layer above 16, whose V6 number is the
shared value 72. Layers whose `V6LayerId` is below 72 have `V7LayerId` = `V6LayerId`; layers with `V6LayerId` 72 have
`V7LayerId` 72 (Mechanical 16) or a value 0x04000011 and above. The form 0x04000000 + n is not a V7 id of
`PCBDOC-FORMAT.md` §5.7.2 (which writes Mechanical *n* as 0x01020000 + *n*); it is the form that the PCB document's
`LayerKindMapping` uses for mechanical layers above 16 (`PCBDOC-FORMAT.md` §6.37). Here too *n* is the mechanical layer
number: 0x04000011 is Mechanical 17, 0x0400001E Mechanical 30 and 0x04000020 Mechanical 32, the layer whose name and
kind the board stores under `LAYERV7_<n − 17>` (`PCBDOC-FORMAT.md` §6.1.6.7). The same numbering is used by `LayerV7Id` of fabrication views,
`ShowedLayers/BoardLayerDisplayData/V7LayerId`, `TopAssemblyLayerId`/`BottomAssemblyLayerId` (e.g. 61, 65, 66) and
`RouteToolPathLayerId` (e.g. 67108896). A reader converts a V6 number to a PCB V7 id with the V6 → V7 mapping of
`PCBDOC-FORMAT.md` §5.7.2.

### 6.16 `Table` cells

`Table/Rows` is a list of `ArrayOfTableCell`, one per row, top row first; each holds one `TableCell` per column. A
`TableCell` has these children, always all of them, in this (alphabetical) order:

| Element | Values | Meaning |
|---|---|---|
| `CellBackgroundColor` | `A`, `B`, `G`, `R` = 255 | cell fill (white) |
| `CellPaddingHorizontal`, `CellPaddingVertical` | e.g. 3; 3 or 3.84 | padding in page units (1/96 inch, §4.2); in the payload as `Padding="h,v,h,v"` |
| `ColumnSpan`, `RowSpan` | 1, or more for a merged cell | merged cells. A merged cell keeps the cells it covers in `Rows` (every row still holds one cell per column), while the payload omits the covered cells |
| `ColumnWidth` | e.g. 67.2, 163.2 | the column's width, repeated in every cell of the column; equals `TableColumn Width` of the payload; the sum of the column widths is `Rect/Width` |
| `HorizontalTextAlignment`, `VerticalTextAlignment` | 1 | 1 corresponds to `TextAlignment="Center"` in the payload; other values are not specified |
| `RowHeight` | 0 | NOTE: 0 probably means automatic |
| `Text` | text, or `i:nil` for an empty cell | cell text; a cell may hold a line break (`&#xD;` + LF) |
| `TextColor` | ARGB 255, 0, 0, 0 | text colour |
| `TextFontId` | e.g. 2 (header row), 3 (other rows) | a `FontStyles` id (§6.3) |

`Table/Payload` (§4.6) holds the same table as a WPF `FlowDocument` table: `Table.Columns/TableColumn Width`, then
`TableRowGroup/TableRow/TableCell` with `ColumnSpan`, `RowSpan`, `Padding`, `Foreground`, `Background`, and a `Paragraph`
with the text and the font (`FontFamily`, `FontWeight`, `FontSize`, `TextAlignment`). The payload and the cell records
agree cell for cell (text, padding, widths, spans). Altium Designer reads `Rows` and rebuilds `Payload` from it on save:
a text changed only in `Rows` appears in both after the save; a text changed only in `Payload` is lost. A writer MUST
write `Rows` correctly and SHOULD write a matching payload for other readers.

---

## 7. Templates

`.DwsDot` (sheet template) and `.DwfDot` (document template) use exactly the container and XML of §2 to §6. A sheet
template is a document with one page that holds the frame, zones, title block and logos as ordinary items (texts, lines,
pictures, circles, rectangles). A document template is a complete drawing without a board, with views and tables
already placed (e.g. a fabrication drawing template with several pages, or an assembly drawing template with assembly
views, a `Note`, rectangles and texts). Altium Designer also ships an empty drawing (one page, `Items` empty, no board
data) among its templates.

Page `TemplateFileName` names the `.DwsDot` or `.SchDot` the sheet was made from: a schematic template (`.SchDot`) can
be used as the sheet template. Saving a drawing "as a template" makes a `.DwfDot`/`.DwsDot` with the same content.
Altium Designer ships `.DwsDot` sheet templates (ISO A2 and A3, ANSI B and C), a default fabrication drawing template
and assembly drawing templates (`.DwfDot`).

---

## 8. Related files and kinds

* **PCB project.** A `.PCBDwf` is listed in the `.PrjPcb` as `[Document<n>] DocumentPath=…PCBDwf`
  (`PRJPCB-FORMAT.md` §6.3) and shown in the Projects panel under *Source Documents* (`PRJPCB-FORMAT.md` §9.1). The source
  PCB is linked only by the absolute `SourceDocumentName` / `BoardSourceName` strings (§5, §6.10); there is no
  project-relative path in the drawing. *Tools » Import Changes From Board* re-reads the PCB and rewrites the snapshots
  (§6.13). The document kind is `PcbDrawing`.
* **Other Draftsman kinds** `.MbDwf` (multi-board project) and `.HarDwf` (harness project) exist; `LayoutDrawingData`,
  `MbaInformationData`, `WiringDiagramData`, `WiringListInformationData` in `FormatVersion` 24 are the matching data
  slots, nil in PCB drawings. These kinds are not specified here.
* **Outputs.** *Export To PDF* and *Export To DXF* produce `.pdf`/`.dxf`; they are not part of the file. Import from DXF
  is also offered.

---

## 9. Writer checklist

1. Produce the XML of §3 (UTF-8, no BOM, no declaration, no indentation), root `Document` with both `xmlns` declarations and `Id` 0 first.
2. Write members in Altium's order (§3.3): inheritance level by level, alphabetical within a level (ordinal sort).
3. Write both members of every enumeration twin (§3.5) and `Rotation2`-style integer shadows; copy the `FormatVersion`/`FormatAppVersion` of the
   release you imitate; write `FeatureData` for every feature you use (§1.4).
4. Give every style a unique `Id`, every item a document-unique `Id`, and reference only existing style ids (§6.3).
5. Write nil properties as `<X i:nil="true"/>`; never omit a non-optional element (§11).
6. Put a minimal valid drawing in `Pages` with `Size`, `Margin`, `HorizontalZoneCount`/`VerticalZoneCount`, `SheetSizingMode` and `Items`; the
   empty drawing shipped with Altium Designer is such a document (§7). Leave the snapshot sections nil if there is no board.
7. Compress: cut the XML into chunks of exactly 1 MiB (the last shorter), compress each as an LZ4 block, write `varint(1) varint(size) varint(csize) data`
   (§2.2). Do not write a frame header.
8. Do not alter board snapshots you do not understand; copy them.
9. Write `Table/Rows` correctly; write a `Payload` that matches it (§6.16).

## 10. Reader checklist

1. Read chunks until the end of the file; accept `flags` with bit 0 clear (stored) and a file that starts with `<Doc` (raw XML) (§2.4).
2. Parse the XML with namespace-aware parsing; ignore unknown elements and unknown `i:type` items (keep their `Id`, `Location` if present).
3. Use `Page/Size` for the sheet size; do not trust `StandardSizeName` (§6.5). Units are 1/96 inch, sheet origin lower left (§4.2).
4. Resolve fonts, lines, fills and arrows through the style tables; fall back to the document font when `UseDocumentFont` is `true`.
5. Expand `=Name` text through `Parameters` and the view's own values (§4.5).
6. Do not read PCB files from `BoardSourceName`/`SourceDocumentName`: they are paths of another machine. Draw views from the snapshots.
7. Prefer the integer twin (`…V2`) of an enumeration when present (§3.5).
8. Allow XML of several hundred megabytes: stream the parse.

## 11. Unresolved aspects

The following aspects are not determined by this specification.

| Topic | What is undetermined | Section |
|---|---|---|
| Rendering and update | how Altium Designer renders items written by other software; the effect of an update from the board on such items | §6.6, §6.13 |
| Malformed input | Altium Designer's reaction to an unknown element, an element out of order, a wrong `i:type`, a missing style `Id` or a broken chunk; which elements are optional | §3.4 |
| Style ids | behaviour for a style id that does not exist, and for ids that collide | §6.3 |
| Geometry | the exact geometry of `Rect`/`Location` for each `Anchor`, of `Rotation` (pivot), of `Scale` for sheet fit, and of view and table `HorizontalAlignment`/`VerticalAlignment` | §4.2, §6.6, §6.8 |
| Enumerations | `AnchorType`, `DrawingMode` and the other enumerations beyond the values in A.1; combinations of `Decorations` | Appendix A.1, §6.3 |
| Blobs | `BoardRealisticViewData/Settings`, the `BoardProjectionInformation` blobs, `DesignatorData` and `Matrix` | §6.10, §6.12, §6.13 |
| Further items | `Arc`, `Region`, section, detail, datum, surface finish, feature control frame, counter hole and wiring views; harness and multi-board kinds | §6.6, §8 |
| Versions | whether Altium Designer accepts an arbitrary `FormatAppVersion`, and what a `FormatVersion` above 24 does | §1.4, §6.1 |
| Parameters | whether `ParametersData` values are used in `=Name` substitutions | §6.4 |

---

## Appendix A. Enumerations

### A.1 Name/integer twins (`…` and `…V2`/`…V3`)

| Element (context) | name = integer |
|---|---|
| `Rotation` (views, items, `RotationV2`) | `Ccw0` = 0; items also `Ccw90`, `Ccw180`, `Ccw270` with `Rotation2` 90, 180, 270 |
| `MeasurementSystem`, `Units`, `DualUnits` | `Metric` = 0, `Imperial` = 1 |
| `ViewSide` (`BoardAssemblyViewData`, `ComponentViewData`, `DrillViewView`) | `Top` = 0, `Bottom` = 1, `Left` = 2, `Right` = 3, `Front` = 4, `Back` = 5 |
| `ViewSide` (`BoardFabricationViewData`) | `Top` = 1, `Bottom` = 2 (differs from the assembly view) |
| `ViewSide` (`BillOfMaterialsView`) | `All` = 0 |
| `DataSource`, `DataSourceKind` | `Plate` = 0, `Project` = 1 |
| `SelectionType` | `AllVariants` = 0, `ByVariant` = 1 |
| `NonFittedComponentDisplayMode` | `Hide` = 0, `MeshBox` = 1 |
| `GeometrySource` | `Default` = 0, `BodyProjection` = 1, `BodyProjectionSimple` = 2 |
| `ReferenceMarkerDisplayMode` | `None` = 0, `InsideContour` = 1 |
| `DesignatorData/Location` | `Center` = 0, `CenterFit` = 1, `Silkscreen` = 11, `Manual` = 12 |
| `DesignatorData/TextOrientation` | `Horizontal` = 0, `AlongTheComponent` = 1 |
| `FillStyle/Pattern` | `Solid` = 0, `Ansi31` = 1, `Ansi37` = 2 |
| `FontStyleData/Decorations` | `None` = 0, `Italic` = 1, `Bold` = 2, `Underline` = 4 |
| `ArrowStyleData/HeadStyle` | `None` = 0, `FilledArrow` = 1, `FilledCircle` = 2 |
| `LinearDimension/ArrowPosition` | `Inside` = 0, `Outside` = 1; 2 is not valid (read as 0) |
| `LinearDimension/TextPosition` | `Outside` = 0, `Inside` = 1, `InsideAligned` = 2, `OutsideAligned` = 3; 4 is not valid (read as 0) |
| `ToleranceType` (`LinearDimension`, `DimensionAnchorInfo`) | `None` = 0, `Symmetric` = 1, `Bilateral` = 2, `Limit` = 3 |
| `AnchorType`/`AnchorType2`, `AnchorTypeV3` (dimension, callout and zero anchors) | `PointOnPage` = 0, `Snap` = 2 (`AnchorType2` repeats the name) |
| `SnapDesignationData` (anchors) | `None` = 0, `Hole` = 4, `Outline` = 5, `Cutout` = 7 |
| `BoardComponent/ComponentKind` | `Standard` = 0, `Mechanical` = 1 |
| `BoardComponent/FpgaDisplayMode` | `None` = 0 |
| `Component/BoardSide`, `Body/BoardSide` | `Top` = 0, `Bottom` = 1 |
| `Body/BodyType` | `Generic` = 0 |
| `CalloutSource/SourceType`, `CalloutSource/BorderStyle` | `CustomText` = 0; `None` = 0 |
| `Callout/ElbowPosition`, `ElbowStyle` | `Right` = 0, `Left` = 1; `ElbowBeforeTag` = 1 |
| `LinkedTextDrawingItemData` alignments | horizontal `Left` = 0, `Center` = 1; vertical `Top` = 0 |
| `BoardAssemblyInformation/DefaultUiFilter` | `BomItems` = 3 |
| `ShowNotFitted` (`Options`, BOM view) | `false` = 0, `true` = 1 |
| `Units` of `DrillTableBoardView` and `LayerStackLegendView` | `Imperial` = **0** (unlike every other `Units`/`DualUnits`, where `Imperial` = 1: the integer of these two views follows another enumeration) |
| `LayerPairsData/HightLayer` (sic), `LowLayer` → `…V3` | V6 layer numbers; `V3` normally repeats the V6 number, but the two V3 values of a pair can be swapped relative to the names (e.g. 12 → 32, 32 → 12); the rule for the order is not specified |
| `NoteElement/BorderStyle` | `None` = 0, `Square` = 1 (`Circle` also occurs; its integer is not specified) |
| `DrawingMode`, `PolygonFillMode` | `Full` = 0, `Filled` = 0 |
| `PadsVias`, `PlatedNonPlatedVisibility` | `All` = 3 |
| `HoleType` | `Pad` = 0, `Via` = 1 |
| `PrimitiveType` | `Arc` 0, `Fill` 1, `Pad` 2, `Poly` 3, `Region` 4, `Text` 5, `Track` 6, `Via` 7 |
| `Segment/Kind` | `Line` = 0, `Arc` = 1 |
| `GoalType` | `Dielectric` 0, `Signal` 1, `PasteMask` 3, `SolderMask` 5, `Legend` 7, `Other` 15 |
| `BomColumnType` | `Index` 0, `Pattern` 1, `Designator` 2, `Quantity` 3, `Comment` 4, `Description` 5, `DefaultPcb3DModel` 19, `ItemGuid` 20, `VaultGuid` 21, `RevisionGuid` 22, `DesignItemId` 23, `SourceLibReference` 18, `Parameters` 31 |
| `ParameterSource` | `psSCH` 0, `psPCB` 1, `psVault` 3, `psBOM` 7 |
| `BoardComponent/Side` | `Top` (V2 `Top`/`Other`, V3 0), `Bottom` (V3 1) |

### A.2 Other enumerations (names only)

`Anchor`: `Top Left`, `None`. `Text/HorizontalAlignment`: `Left`, `Center`. `Text/VerticalAlignment`: `Top`, `Center`, `Bottom`. View and table
alignments are integers 0 and 2 (meaning not specified, §11). `HoleDisplayMode`: `MinimumDiameter`, `ShowAll`. `SilkScreenDisplayMode`: `None`, `WithComponents`.
`SheetSizingMode`: `StandardSize`, `FromTemplate`. `StandardSizeName`: `A0`, `A2`, `A3`, `A4`, `ANSI B`, `ANSI C`, `ANSI D`. `ZoneLetterPosition`: `Columns`. `ZoneOrigin`: `TopLeft`.
`ViewMode` (document): `Continuous`; (BOM): `Base`, `Consolidated`. `ElbowPosition`: `Left`, `Right`. `ElbowStyle`: `ElbowBeforeTag`.

## Appendix B. Glossary

* **Draftsman**: Altium Designer's manufacturing-drawing editor; its documents are `.PCBDwf` (document kind `PcbDrawing`).
* **Sheet / page**: one drawing sheet (`Pages/Page`); a document has one or more.
* **View**: an item that draws part of a PCB (assembly, fabrication, drill, isometric, realistic, component).
* **Snapshot**: board data copied into the drawing when it was last updated from the board (§6.13).
* **Snap**: an anchor of a dimension or callout to geometry of a view (§6.9).
* **Template**: a `.DwsDot` sheet or `.DwfDot` document template (§7).
* **DataContract**: the .NET serialization style of the XML (§3).
* **LZ4 block**: the raw LZ4 compressed-data format without framing.

## Appendix C. Element inventory

The members of each record type. Use it as the list of members to write or to ignore; meanings are in §6 where known.

### C.1 Item types (`Pages/Page/Items/Item`, `i:type`)

A `?` marks a child that can be absent or present only as an `i:nil` element (written only by newer versions or for some settings). Children of each type are listed base members first (`Id`, `Anchor`, `OriginatedFromTemplate`), then alphabetically; the order Altium writes follows the inheritance levels of the type (§3.3).

* **BillOfMaterialsView**: `Id`, `Anchor`, `OriginatedFromTemplate`, `BoardSourceName`, `CurrentPage`, `CurrentVariation`, `DataSource`, `DataSourceKind`, `DataSourceKindV2`, `DualUnits`, `DualUnitsV2`, `DualValuePrecision`, `ElementItems`, `EvenRowColor`, `HorizontalAlignment`, `IsShowTitle`, `IsTableHeaderBottom`, `LabelFontStyleId`, `LimitPageHeight`, `LineStyleId`, `Location`, `MaxPageHeight`, `NonEvenRowColor`, `PageGroupId`, `ShowDualUnits`, `ShowEmptyLines`, `ShowNotFitted`, `ShowNotFittedV2?`, `ShowUnitNames`, `ShowedColumns`, `Size`, `TextColor`, `Title`, `TitleFontStyleId`, `TitleTextColor`, `Units`, `UnitsV2`, `UseDocumentDualUnits`, `UseDocumentFont`, `UseDocumentUnits`, `UseTitleDocumentFont`, `ValuePrecision`, `VerticalAlignment`, `ViewMode`, `ViewSide`, `ViewSideV2`
* **BoardAssemblyViewData**: `Id`, `Anchor`, `OriginatedFromTemplate`, `BoardShapeLineStyleId`, `BoardSourceName?`, `BondWiresDisplayMode?`, `ComponentDisplaySettings`, `ComponentLineStyleId`, `CustomScale`, `DefaultComponentDisplaySettings?`, `DesignatorFontStyleId?`, `ElementItems?`, `HoleDisplayMode`, `HorizontalAlignment?`, `Location`, `MinimumHoleDiameter`, `ProjectionInformation?`, `Rotation`, `RotationV2?`, `Scale`, `ShowNoBom?`, `ShowSilkScreen`, `ShowTitle`, `ShowedLayers?`, `SilkScreenColor?`, `SilkScreenDisplayMode?`, `Size?`, `Title`, `TitleColor`, `TitleFontStyleId`, `UseCustomScale`, `UseDocumentFontForTitle`, `UseProjection?`, `VerticalAlignment?`, `ViewComponentDisplaySettingsData`, `ViewSide`, `ViewSideV2?`
* **BoardFabricationViewData**: `Id`, `Anchor`, `OriginatedFromTemplate`, `BoardShapeLineStyleId`, `BoardSourceName?`, `BondWiresDisplayMode?`, `CustomScale`, `DefaultLayerColor?`, `DrawingMode`, `DrawingModeV2?`, `ElementItems?`, `FullDrawingColor`, `HorizontalAlignment?`, `LayerV6Id`, `LayerV7Id`, `Location`, `PolygonFillMode`, `PolygonFillModeV2?`, `Rotation`, `RotationV2?`, `Scale`, `ShowOutOfBoardCopper`, `ShowTitle`, `ShowedLayers?`, `SimplifiedDrawingLineStyleId`, `Size?`, `Title`, `TitleColor`, `TitleFontStyleId`, `UseCustomScale`, `UseDefaultLayerColor?`, `UseDocumentFontForTitle`, `VerticalAlignment?`, `ViewSide`, `ViewSideV2?`
* **BoardProjectionViewData**: `Id`, `Anchor`, `OriginatedFromTemplate`, `BoardShapeLineStyleId`, `BoardSourceName`, `CustomScale`, `ElementItems`, `Location`, `ProjectionInformation`, `Rotation`, `RotationV2`, `Scale`, `ShowNoBom`, `ShowTitle`, `Title`, `TitleColor`, `TitleFontStyleId`, `UseCustomScale`, `UseDocumentFontForTitle`, `Variant`, `ViewSide`
* **BoardRealisticViewData**: `Id`, `Anchor`, `OriginatedFromTemplate`, `BoardSourceName`, `CustomScale`, `ElementItems`, `Height`, `HorizontalAlignment`, `Location`, `MaintainAspectRatio`, `Rotation`, `RotationV2`, `Scale`, `Settings`, `ShowTitle`, `Size`, `Title`, `TitleColor`, `TitleFontStyleId`, `UseCustomScale`, `UseDocumentFontForTitle`, `VerticalAlignment`, `Width`
* **Callout**: `Id`, `Anchor`, `OriginatedFromTemplate`, `ArrowStyleId`, `BackgroundColor`, `BorderAutoSize`, `BorderHeight`, `BorderLineStyleId`, `BorderWidth`, `ElbowLength`, `ElbowPosition`, `ElbowPositionV2`, `ElbowStyle`, `ElbowStyleV2`, `FontStyleId`, `ForegroundTextColor`, `Leader`, `LineStyleId`, `Prefix`, `Sources`, `Symbol`, `SymbolContour`, `SymbolReference`, `TargetAnchor`, `TargetAnchors`, `UseDocumentFont`
* **Circle**: `Id`, `Anchor`, `OriginatedFromTemplate`, `Center`, `FillStyleId`, `LineStyleId`, `Radius`, `Version`
* **ComponentViewData**: `Id`, `Anchor`, `OriginatedFromTemplate`, `BoardShapeLineStyleId`, `BoardSourceName`, `ComponentDesignator`, `ComponentDisplaySettings`, `ComponentLineStyleId`, `CustomScale`, `DistanceToBoard`, `ElementItems`, `HoleDisplayMode`, `Location`, `MinimumHoleDiameter`, `ProjectionInformation`, `Rotation`, `RotationV2`, `Scale`, `ShowSilkScreen`, `ShowSmdPads`, `ShowThroughHolePads`, `ShowTitle`, `SilkScreenDisplayMode`, `SmdPadsColor`, `ThroughHolePadsColor`, `Title`, `TitleColor`, `TitleFontStyleId`, `UseCustomScale`, `UseDocumentFontForTitle`, `UseProjection`, `Variant`, `ViewComponentDisplaySettingsData`, `ViewSide`, `ViewSideV2`
* **DrillTableBoardView**: `Id`, `Anchor`, `OriginatedFromTemplate`, `BoardSourceName?`, `BottomLayer`, `ColumnAligns?`, `ColumnNames`, `ColumnQueue`, `ColumnWidths?`, `Columns?`, `DualUnits`, `DualUnitsV2?`, `DualValuePrecision`, `ElementItems?`, `EvenLineColor`, `HorizontalAlignment?`, `ImperialPrecision`, `IsShowFooter`, `IsShowTitle`, `LabelFontStyleId`, `LayerPair`, `LineStyleId`, `Location`, `MetricPrecision`, `NonEvenLineColor`, `OrderRule`, `PadsVias`, `PadsViasV2?`, `PlatedNonPlatedVisibility`, `PlatedNonPlatedVisibilityV2?`, `ShowDualUnits`, `ShowUnitNames`, `ShowUnits`, `Size?`, `TextColor`, `Title`, `TitleFontStyleId`, `TitleTextColor`, `TopLayer`, `Units`, `UnitsV1`, `UnitsV2?`, `UseDocumentDualUnits`, `UseDocumentFont`, `UseDocumentFontForTitle`, `UseDocumentUnits`, `ValuePrecision`, `Version`, `VerticalAlignment?`, `VisibilityColumns`
* **DrillViewView**: `Id`, `Anchor`, `OriginatedFromTemplate`, `BoardLineStyleId`, `BoardSourceName?`, `CustomScale`, `ElementItems?`, `LayerPair`, `LayerPairV2`, `Location`, `Rotation`, `RotationV2?`, `Scale`, `ShowTitle`, `TextColor`, `Title`, `TitleColor`, `TitleFontStyleId`, `UseCustomScale`, `UseDocumentFontForTitle`, `Version`, `ViewSide`, `ViewSideV2?`
* **LayerStackLegendView**: `Id`, `Anchor`, `OriginatedFromTemplate`, `BetweenLayersSpace`, `BoardSourceName?`, `CoreViewLayerHeight`, `DielectricLayerTextColor`, `DielectricLayerTextFontStyleId`, `DrawBreakLine?`, `DualUnits`, `DualUnitsV2?`, `DualValuePrecision`, `ElementItems?`, `HatchSpace`, `HatchedLineStyleId`, `HorizontalAlignment?`, `ImperialPrecision`, `IsAlignTableRows`, `IsShowDrillPairs`, `IsShowFooter`, `IsShowHeader`, `IsShowTitle`, `IsShowUnits`, `LineStyleId`, `Location`, `MaxLayerHeight`, `MetricPrecision`, `MinLayerHeight`, `PrepregViewLayerHeight`, `RelationWidth`, `ShowDualUnits`, `ShowTrueWidth`, `ShowUnitNames`, `SignalLayerTextColor`, `SignalLayerTextFontStyleId`, `Size?`, `SourceStack`, `SourceStackId?`, `TextColor`, `TextFontStyleId`, `Title`, `TitleFontStyleId`, `TitleTextColor`, `Units`, `UnitsV1`, `UnitsV2?`, `UseDocumentDualUnits`, `UseDocumentFont`, `UseDocumentFontForTitle`, `UseDocumentUnits`, `UsualLayerTextColor`, `UsualLayerTextFontStyleId`, `ValuePrecision`, `Version`, `VerticalAlignment?`, `ViewLayerHeight`, `ViewLineStyleId`, `ViewScale`, `ViewWidth`
* **Line**: `Id`, `Anchor`, `OriginatedFromTemplate`, `EndPoint`, `StartPoint`, `StyleId`
* **LinearDimension**: `Id`, `Anchor`, `OriginatedFromTemplate`, `AdditionalText`, `ArrowPosition`, `ArrowPositionV2`, `ArrowStyleId`, `DimensionLineStyleId`, `DimensionReferencePoint`, `DualTolerancePrecision`, `DualUnits`, `DualUnitsV2`, `DualValuePrecision`, `EndAnchor`, `ExtensionLineStyleId`, `ExtensionLinesGap`, `ExtensionLinesOffset`, `ExtensionsDirection`, `FontStyleId`, `HasBrokenSnaps`, `IsValueOverridden`, `NegativeTolerance`, `OverriddenValue`, `PositiveTolerance`, `ShowAdditionalText`, `ShowDualUnits`, `ShowUnitNames`, `StartAnchor`, `TextColor`, `TextPosition`, `TextPositionV2`, `TextPrefix`, `TextSuffix`, `ToleranceFontStyleId`, `TolerancePrecision`, `ToleranceTextColor`, `ToleranceType`, `ToleranceTypeV2`, `ToleranceUseDocumentFont`, `Units`, `UnitsV2`, `UseDocumentDualUnits`, `UseDocumentFont`, `UseDocumentUnits`, `ValuePrecision`
* **Note**: `Id`, `Anchor`, `OriginatedFromTemplate`, `ElementFont?`, `ElementFontStyleId`, `ElementItems?`, `ElementTextColor`, `Elements`, `HorizontalSpacing`, `StartPoint`, `Title`, `TitleFont`, `TitleFontStyleId`, `TitleTextColor`, `TitleVisible`, `UseDocumentFontForElements`, `UseDocumentFontForTitle`, `VerticalSpacing`, `Width`
* **OrdinateDimensionsItem**: `Id`, `Anchor`, `OriginatedFromTemplate`, `ArrowStyle`, `BaseLineDirection`, `BaseLineOffset`, `DimensionAnchorInfos`, `DimensionAnchors`, `DimensionLineStyleId`, `DualTolerancePrecision`, `DualUnits`, `DualUnitsV2`, `DualValuePrecision`, `ExtensionLineStyleId`, `ExtensionLinesGap`, `ExtensionLinesOffset`, `ExtentionLineTextTransition`, `FontStyleId`, `ShowDualUnits`, `ShowUnitNames`, `TextColor`, `TextPrefix`, `TextSuffix`, `ToleranceFontStyleId`, `TolerancePrecision`, `ToleranceTextColor`, `ToleranceUseDocumentFont`, `Units`, `UnitsV2`, `UseDocumentFont`, `ValuePrecision`, `ZeroDimensionAnchor`
* **Picture**: `Id`, `Anchor`, `OriginatedFromTemplate`, `Bitmap`, `Bitmap2?`, `MaintainAspectRatio`, `Rect`, `Rotation`, `Rotation2`
* **Rectangle**: `Id`, `Anchor`, `OriginatedFromTemplate`, `FillStyleId`, `LineStyleId`, `Rect`, `Rotation?`, `Version?`
* **Table**: `Id`, `Anchor`, `OriginatedFromTemplate`, `CellBackgroundColor`, `CellPaddingHorizontal`, `CellPaddingVertical`, `ColumnWidth`, `ElementItems`, `FillStyleId`, `HorizontalAlignment`, `HorizontalTextAlignment`, `InnerLineStyleId`, `IsShowTitle`, `LineStyleId`, `Payload`, `Rect`, `Rotation`, `RowHeight`, `Rows`, `TextColor`, `TextFontId`, `Title`, `TitleFontStyleId`, `TitleTextColor`, `UseDocumentFont`, `UseDocumentFontForTitle`, `Version`, `VerticalAlignment`, `VerticalTextAlignment`
* **Text**: `Id`, `Anchor`, `OriginatedFromTemplate`, `ClipToBounds`, `Color`, `FillStyleId?`, `FontStyleId`, `HorizontalAlignment`, `Rect`, `Rotation`, `Rotation2?`, `Text`, `UseDocumentFont`, `Version?`, `VerticalAlignment`
* **TransmissionLineTableData**: `Id`, `Anchor`, `OriginatedFromTemplate`, `BoardSourceName`, `CaptionFontStyle`, `CaptionTextColor`, `CaptionUseDocumentFont`, `Columns`, `DualUnits`, `DualValuePrecision`, `ElementItems`, `EvenRowColor`, `HorizontalAlignment`, `LineStyle`, `Location`, `OddRowColor`, `RowsFontStyle`, `RowsTextColor`, `RowsUseDocumentFont`, `ShowDualUnits`, `ShowUnitNames`, `Size`, `Units`, `UseDocumentDualUnits`, `UseDocumentUnits`, `ValuePrecision`, `VerticalAlignment`, `VisibleLines`

### C.2 `ElementItemData` types

* **BoardComponentElementItemData**: `Color`, `ComponentName`, `Designator`, `DesignatorData`, `DisplayDesignator`, `GeometrySource`, `GeometrySourceV2`, `HatchingPattern`, `IsShow`, `Matrix`, `Name`, `ReferenceMarkerDisplayMode`, `ReferenceMarkerDisplayModeV2`
* **LinkedTextDrawingItemData**: `Color`, `FontStyleId`, `HorizontalAlignment`, `HorizontalAlignmentV2`, `IsShow`, `ManualOffset`, `ManualPositioning`, `Name`, `Scaled`, `Title`, `UseDocumentFont`, `VerticalAlignment`, `VerticalAlignmentV2`

### C.3 Other record types

* **Page**: `Id`, `HorizontalZoneCount`, `Items`, `Margin`, `SheetSizingMode`, `ShowZones`, `Size`, `StandardSizeName`, `TemplateFileName`, `VerticalZoneCount`
* **DocumentOptions**: `AssemblyVariant?`, `AssemblyVariantV2?`, `BomDataSource`, `BomDataSourceV2?`, `BomGroupPattern`, `BorderColor`, `BottomAssemblyLayerId`, `DecimalSeparator`, `DualNominalPrecision`, `DualTolerancePrecision`, `DualUnits`, `DualUnitsV2?`, `FontStyleId`, `GridColor`, `GridMultiplier`, `GridSize`, `GridVisible`, `IterateZonesAcrossSheets`, `LayerColors`, `LayerColorsV2?`, `LineStyleSettings`, `NonFittedComponentDisplayMode`, `NonFittedComponentDisplayModeV2?`, `NonFittedFontMaxSize?`, `NonFittedFontMinSize?`, `NonFittedFontStyleId?`, `NonFittedHatchingPatternStyleId`, `NonFittedText?`, `NonFittedTextColor?`, `NotesOrder?`, `PrimaryNominalPrecision`, `PrimaryTolerancePrecision`, `ProjectionHoleDisplayMode?`, `RemoveLeadingZeros?`, `Scale`, `SheetColor`, `SnapEnabled`, `SnapToCircleCenters`, `SnapToComponentReferences?`, `SnapToGrid`, `SnapToLineCenters`, `SnapToPrimitiveBoundaries`, `SnapToVertices`, `SnapToVisible?`, `SnappingDistance`, `SnappingDistanceMultiplier?`, `TopAssemblyLayerId`, `ZoneLetterPosition`, `ZoneOrigin`
* **FontStyleData**: `Id`, `Decorations`, `DecorationsV2?`, `FamilyName`, `Size`
* **LineStyleData**: `Id`, `Color`, `DashPattern`, `DashPatternPresetId`, `Thickness`, `ThicknessPresetId`
* **FillStyle**: `Id`, `Color`, `HatchBackColor`, `HatchLineThickness`, `HatchSpacingScale`, `Pattern`, `PatternV2?`, `Rotation`
* **ArrowStyleData**: `Id`, `FullLength`, `HeadStyle`, `HeadStyleV2`, `Length`, `Width`
* **DrawingDocumentParameterData**: `Name`, `Value`, `Version?`
* **DrawingDocumentFeatureData**: `AppVersion`, `BackwardCaption`, `ForwardCaption`, `VersionString`
* **BoardAssemblyInformation**: `Id?`, `BoardBoundsBack?`, `BoardBoundsRight?`, `BoardBoundsTop?`, `BoardOutline?`, `BoardOutlineBounds?`, `BoardThickness?`, `ComponentTypes?`, `Cutouts?`, `DefaultUiFilter?`, `DefaultUiFilterV2?`, `Holes?`, `LastUpdate?`, `LayersGeometry?`, `RouteToolPathLayerId?`, `Variants?`, `WireBonding?`
* **BoardFabricationInformation**: `Id?`, `BoardOutline?`, `BoardOutlineBounds?`, `Cutouts?`, `LastUpdate?`, `LayersGeometry?`, `OriginalBoardOutline?`, `OriginalCutouts?`
* **BoardLayersGeometryInformation**: `Id?`, `LastUpdate?`, `LayersGeometry?`
* **BoardProjectionInformation**: `BoardOrigin?`, `ComponentProjections?`, `LastUpdate?`, `MbaProjections?`, `ProjectionData?`, `RealisticBitmaps?`
* **BillOfMaterialsInformation**: `Id?`, `ActiveBomComponents?`, `BoardComponents?`, `BomData?`, `BomData2?`, `LastUpdate?`, `ProjectComponents?`, `SchematicComponents?`, `Variants?`
* **LayerStackInformation**: `Id?`, `BoardLayerStackData?`, `Holes?`, `HolesDatas?`, `LastUpdate?`, `LayerPairs?`, `LayerPairsData?`, `LayerStack?`, `TransmissionLineStructure?`, `Version?`
* **DrillTableInformation**: `Id?`, `CounterHoles?`, `Holes?`, `HolesV2?`, `LastUpdate?`, `Version?`
* **ParametersData**: `LastUpdate?`, `PCBParameters?`, `PCBParametersV2?`, `ProjectParameters?`

## Licence

MIT License

Copyright (c) 2026 the PCBDWF-FORMAT contributors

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
