# Altium Designer `.PcbLib` File Format Specification (unofficial)

Version 0.8 (draft)

**Origin of the information.** This specification is based on publicly available information and on analysis of PCB
library files saved by Altium Designer. No Altium program code was decompiled or examined.

**Status.** Unofficial draft. Not produced, endorsed or reviewed by Altium. Altium, Altium Designer, CircuitMaker and
Protel are trademarks of Altium LLC and its affiliates, used here only to identify the file format. Provided as is,
without warranty: it may be incomplete or wrong, and later versions of Altium Designer may change the format.

**Licence.** MIT License, Copyright (c) 2026 the PCBLIB-FORMAT contributors; full text in the Licence section at the
end.

## Contents

1. Introduction
2. Container
3. Record framing
4. Value encoding
5. Document model
6. Library-level storages
7. Footprint-level streams
8. Primitives in a footprint
9. Layers, layer pairs, units
10. Writer checklist
11. Reader checklist
12. Unresolved aspects

Appendix A. Enumerations · Appendix B. Glossary · Appendix C. `Library/Data` key inventory · Licence

---

## 1. Introduction

### 1.0 Scope

This document specifies the `.PcbLib` file of Altium Designer: a library of PCB footprints (called *components* or
*footprints*; the file's own word is *PCB component*). It covers the compound-file container, the per-library and
per-footprint storages and streams, the footprint parameters, the embedded 3D models, and the way the primitives
(pads, tracks, arcs, texts, regions, bodies and others) are stored inside a footprint.

The primitives are stored with the same record layouts as in a `.PcbDoc`. `PCBDOC-FORMAT.md` specifies those layouts
and is **normative for them**; this document cites its sections in the form `` `PCBDOC-FORMAT.md` §x.y `` and specifies
only what differs in a library: where the data sit, what is absent, what has a different meaning, and the library-only
storages. A reader of this document needs `PCBDOC-FORMAT.md` beside it.

Its purpose is interoperability: to let independently developed software list the footprints of a library, read their
primitives, parameters and models, and write libraries that Altium Designer opens. Integrated libraries (`.IntLib`,
`INTLIB-FORMAT.md`), schematic libraries (`.SchLib`, `SCHLIB-FORMAT.md`) and library packages (`.LibPkg`,
`LIBPKG-FORMAT.md`) are separate formats and are not covered.

### 1.1 Overview

A `.PcbLib` file is an OLE2 compound file. A fixed root stream `FileHeader` identifies it. A storage `Library` holds the
library-wide data: a board-style property text (`Library/Data`, which also lists the footprints), the 3D models, the
fonts and a cache of footprint properties. Every footprint is a **root storage** of its own, named after the footprint,
with a binary `Data` stream of primitive records, a `Parameters` text and several small side streams. A storage
`FileVersionInfo` is present in every file.

```
FileHeader                 (stream, 53 bytes, §2.3)
Library/                   (storage, §6)
    Header, Data           library property text + footprint list
    EmbeddedFonts          (stream)
    Models/ ModelsNoEmbed/ Textures/ ComponentParamsTOC/ PadViaLibrary/ LayerKindMapping/
<footprint name>/          (one storage per footprint, §7)
    Data, Header, Parameters, WideStrings,
    PrimitiveGuids/, UniqueIDPrimitiveInformation/
    [ExtendedPrimitiveInformation/, CustomMaskShapes, SharedUnion]    (optional)
FileVersionInfo/           (storage, §2.4)
SectionKeys                (stream, only if a footprint name has 31 characters or more, §2.5)
```

### 1.2 Conventions

**Requirement keywords.** The key words MUST, MUST NOT, REQUIRED, SHALL, SHALL NOT, SHOULD, SHOULD NOT, RECOMMENDED,
MAY and OPTIONAL are to be interpreted as described in RFC 2119.

**Informative notes.** Paragraphs and table cells beginning "NOTE:" are informative, as is any statement qualified by
"probably"; they describe a probable interpretation that is not part of the specification.

**Normative references.** RFC 2119; the compound file format ([MS-CFB]); zlib (RFC 1950); IEEE 754; Windows ANSI code
pages; ISO 10303-21 (STEP) for the embedded models; `PCBDOC-FORMAT.md` (record framing, value encoding and the
primitive layouts).

**Citations.** Other specifications of this set are cited by file name, e.g. `` `SCHDOC-FORMAT.md` §6.1 ``.

**Notation.** Offsets are zero-based. Integers are little-endian. `u8 u16 u32 i32 f64` are unsigned/signed integers and
IEEE doubles. `ps` is a Pascal string: one length byte, then that many bytes (§4.2). `lps` is a `u32` equal to 1 + the
string length, followed by a `ps` of that string (ANSI). `ws` is a length-prefixed UTF-16 string as in
`PCBDOC-FORMAT.md` §4.11: a `u32` byte length, then UTF-16LE text including a NUL code unit. "Block" means a
length-prefixed chunk, `u32 length` then that many bytes (`PCBDOC-FORMAT.md` §3.4).

**Files saved by Altium Designer.** Statements about what Altium Designer writes apply to files saved by Altium
Designer; files written by other tools may differ.

### 1.3 Conformance

* A **conforming reader** MUST read the libraries of every era of §1.4 and MUST follow §11.
* A **conforming writer** MUST produce files whose container follows §2, whose library and footprint storages follow
  §5–§7, and whose primitive records follow `PCBDOC-FORMAT.md` §3 and §6 with the differences of §8; it MUST follow
  §10.

### 1.4 Versions and eras

The file carries no format version that separates releases (§2.4: `FileHeader` and `FileVersionInfo` are the same in
all releases). The writing release shows only in the **block lengths** of the primitives (§8.1), which are uniform
within a library, and in which optional streams exist (§7.5). Altium Designer 26 rewrites every footprint it saves in
the current era, whatever era the file was loaded from (a pad main block of 194 becomes 202, a thermal-relief pad 228
becomes 236, a body block of 481 becomes 784), so the lengths date the last save, not the creation. A reader MUST
therefore size every block from its own length prefix, never from a constant (`PCBDOC-FORMAT.md` §3.4, §8.5).

The era names and their approximate releases are those of `PCBDOC-FORMAT.md` §1.4. A library carries none of the
markers that date a `.PcbDoc` there (§2.3, §2.4); its era follows from the block lengths, which `PCBDOC-FORMAT.md`
§6.12–§6.18 assign to the eras:

| Era (`PCBDOC-FORMAT.md` §1.4) | Characteristics |
|---|---|
| A1 | pad main block 110, track 41, arc 52, text 226, fill 42; no `UniqueIDPrimitiveInformation`, no `PrimitiveGuids`, no `LayerKindMapping`; 32-byte `FileHeader` |
| A2 or early A3 | pad main block 158, track 45, arc 56, text 232, fill 46; `UniqueIDPrimitiveInformation`; no `PrimitiveGuids`, no `LayerKindMapping` |
| A3 | pad main block 170/171, track 45 or 49, text 232 or 240; `UniqueIDPrimitiveInformation`; no `PrimitiveGuids`, no `LayerKindMapping` |
| A4 or early A5 | pad main block 180–186 (extension *N* = 4 to 10, `PCBDOC-FORMAT.md` §6.16.5), track 49, arc 60, text 244 or 252; `UniqueIDPrimitiveInformation`; `LayerKindMapping`; no `PrimitiveGuids`; the same library storages as later eras (§6) |
| A5 | pad main block 194 (extension *N* = 18, `PCBDOC-FORMAT.md` §6.16.5), track 49, arc 60, text 252; `LayerKindMapping`; `PrimitiveGuids` in later files |
| late A5 or A6 | pad main block 202 (*N* = 26), as above; `PrimitiveGuids` and `LayerKindMapping` always (the form Altium Designer 26 writes) |

`LayerKindMapping` is written by every library with a pad main block of 180 or more and by none with a main block
of 171 or less. `PrimitiveGuids` appears within the *N* = 18 group, as in
a `.PcbDoc` (late A5). A library without pads is dated by its other block lengths.

---

## 2. Container

### 2.1 Compound file properties

OLE2 compound file, version 3 (512-byte sectors, minor version 62), mini sector size 64 bytes, mini-stream cut-off
4096, all CLSIDs zero. Storage and stream names are case-preserved UTF-16, at most 31 characters (§2.5). A reader that
handles compound files generally needs nothing library-specific.

### 2.2 Directory order

In the order of the directory tree as Altium Designer writes it: the root `FileHeader` stream; then the storage
`Library` with, in this order, `Header`, `Data`, `EmbeddedFonts` (a **stream**, unlike in a `.PcbDoc`, where the fonts
are in the storage `EmbeddedFonts6`, `PCBDOC-FORMAT.md` §6.21), and the storages `Models`, `ModelsNoEmbed`,
`Textures`, `ComponentParamsTOC`, `PadViaLibrary`, `LayerKindMapping` (the last one absent in older files, §6.7, §6.8);
then one root storage per footprint in creation order; then `FileVersionInfo` last. `SectionKeys`, where present, is
a root stream. The order carries no meaning (a reader finds items by name): Altium Designer opens libraries whose
storages are in any order and writes them back in its own order.

### 2.3 `FileHeader` stream

53 bytes (one exception below):

| Offset | Type | Value |
|---|---|---|
| 0 | u32 | 27 |
| 4 | ps | `PCB 6.0 Binary Library File` (27 bytes) |
| 32 | f64 | 5.01 |
| 40 | u32 | 8 |
| 44 | ps | per-file token: length byte 8 (offset 44), then 8 upper-case letters A to Z (offsets 45–52) |

The u32 at 40 equals the token length, and the length byte at 44 repeats it. The token usually differs between files
(e.g. `ABCDEFGH`), but libraries can share one, and libraries written by scripted tools may share one widely, so a
reader MUST NOT treat it as unique. It is the library's document id: a `.PrjPcb` or `.LibPkg` stores it as
`DocumentUniqueId` of the library's document section, as it stores a `.PcbDoc`'s `Board6` `UNIQUEID`
(`PRJPCB-FORMAT.md` §6.3). A save by Altium Designer keeps the token and the rest of the stream unchanged. Nothing is
known to depend on it. The text differs from the identification text of a `.PcbDoc` (`PCB 6.0 Binary File` in its
`FileHeaderSix`, `PCBDOC-FORMAT.md` §2.5; its `FileHeader` reads `PCB 5.0 Binary File`, §2.4 there).

A 32-byte form also occurs, including in a library shipped with Altium Designer 26: the u32 27 and the text only (no
f64, u32 8 or token). Readers accept it (only the text matters, §11).

Of this stream Altium Designer checks only the text. A stream cut after the f64 (40 bytes, no token) or after the text
(32 bytes, no f64), or with the f64 set to 7.5 and another token, opens without a message and with every footprint and
primitive. With the `.PcbDoc` text `PCB 6.0 Binary File` (`PCBDOC-FORMAT.md` §2.5) the library also opens without a
message and lists its footprints by name, but the footprints have **no primitives**. A writer MUST write the library text exactly; the f64
and the token are not checked.

### 2.4 `FileVersionInfo` storage

`FileVersionInfo/Header` holds `u32` 1; `FileVersionInfo/Data` is one property record of 2573 bytes in the layout of
`PCBDOC-FORMAT.md` §2.6, with `|COUNT=5|VER0=..|FWDMSG0=|BKMSG0=..` and four more entries. The stream has the same
content in every library (MD5 `14cc32a4...`), including those saved by Altium Designer 26. The five entries carry the
`VER` texts Winter 09 (three entries), Summer 09 and Release 10; they are a fixed list of their own, **not** the
`.PcbDoc` static list (which starts at 6.3, `PCBDOC-FORMAT.md` §2.6), and the era detection of `PCBDOC-FORMAT.md` §1.4
does not apply to a library (§1.4). The message texts are written as lists of character codes (`PCBDOC-FORMAT.md`
§4.8). A writer copies the stream; it carries no information about the writing release. A library without
`FileVersionInfo` opens, and Altium Designer writes the same 2573 bytes back on saving.

### 2.5 `SectionKeys` and storage names

A compound-file name is limited to 31 characters, and some characters are illegal in it. The footprint storage name is
therefore not always the footprint name:

* A name of 31 characters or more is truncated to its first 31 characters, and the pair (full name, storage name) is
  recorded in the root stream `SectionKeys`.
* Illegal characters (at least `/` and `*`) are replaced by `_` (`NAME / A` is stored as `NAME _ A`). Such a
  replacement is **not** recorded in `SectionKeys`.
* Names that are not representable in the ANSI code page of the saving machine appear in the footprint `Data` and in
  `Library/Data` as `?`; the storage name then carries the real Unicode name.
* Such names do not survive a save by Altium Designer 26. For a library whose footprints have Cyrillic, CJK or Greek
  names (Unicode storage names, `?` in the name block, `UNICODE__PATTERN` in `Parameters`), each footprint is saved
  under its ANSI name block (e.g. `????_NAME`), in a storage with `_` for each `?` (`____NAME`), with
  `PATTERN=????_NAME` and **no** `UNICODE__PATTERN`, while `UNICODE__DESCRIPTION` is kept. The Unicode name is lost;
  the description is not.

`SectionKeys` layout:

```
u32  count
repeat count: lps full_name, lps storage_key        (§1.2: u32 = 1 + n, then a ps of n ANSI bytes)
```

Altium Designer normalises storage names when it saves. A storage name that held `?` for characters outside the code
page is rewritten with `_` (`???_NAME` becomes `____NAME`), a name cut at 31 characters has its `?` positions
replaced by `_`, `SectionKeys` is rewritten with the full name and the new storage key, and the footprint list entry
becomes the ANSI form with `?`. Altium Designer finds a footprint by enumerating the storages, not through this table
(§2.6).

`SectionKeys` is not needed to read a library: a library without it opens without a message and shows the same
footprints, names, descriptions and pads. Footprints whose full names (in `SectionKeys`, the `Data` name block and
`PATTERN`) exceed the storage limit are loaded under their 31-character storage names with an empty description, with or
without `SectionKeys`; `SectionKeys` does not restore the full name (§12).

A reader finds a footprint by looking its name up in `SectionKeys`, falling back to the first 31 characters with
illegal characters replaced, falling back to a case-insensitive scan of the storages.

### 2.6 Library and footprint identity

The footprint names live in three places that MUST agree: the list at the end of `Library/Data` (§6.2), the storage
name (§2.5) and the name block at the start of the footprint `Data` stream (§7.1). In Altium-written files their values
are the same text, apart from the encoding cases of §2.5. The parameter `PATTERN` in `Parameters` (§7.3) is the
footprint name again.

When Altium Designer opens and saves a library:

* The footprint set is the set of **storages**. A library whose list in `Library/Data` is empty, lists only some of the
  storages or names a footprint that has no storage opens with every storage as a footprint and the ghost name
  ignored; on saving, the list is rewritten to match the storages.
* The footprint's name is the **name block** of its `Data` stream. A storage `PCBComponent_1` whose name block says
  `Zed` shows as `Zed`, and is saved as storage `Zed` with `PATTERN=Zed`. A `PATTERN` that differs from the name is
  ignored and rewritten.
* The footprint `Header` count is the number of records read: `0` gives a footprint without primitives (the primitives
  are lost on saving); a count higher than the number of records (e.g. 99 over 7 records) is read normally and rewritten
  as the true count.

---

## 3. Record framing

Block framing, record families and the property record are exactly `PCBDOC-FORMAT.md` §3.1 to §3.5 (property
record: `u32 length`, text `|KEY=VALUE|...`, NUL; binary record: type byte + blocks). The library-specific forms are:

| Stream | Family |
|---|---|
| `FileHeader`, `Library/Data` list, `SectionKeys` | own layouts (§2.3, §6.2, §2.5) |
| `Library/Data` (text part), `Parameters`, `WideStrings`, `Library/Models/Data`, `ComponentParamsTOC` | property records (T) |
| `<footprint>/Data` | name block + primitive records, family P (`PCBDOC-FORMAT.md` §3.4) |
| `Header` streams | single `u32` record count |

The record types in a footprint `Data` stream: 1 arc, 2 pad, 3 via, 4 track, 5 text, 6 fill, 11 region, 12 component
body. Block counts per record type: arc 1, pad 6, via 1, track 1, text 2, fill 1, region 1, body 1. No other type
occurs. A footprint contains no polygon, net, component or rule records.

---

## 4. Value encoding

### 4.1 General

Units, coordinates, angles, booleans, GUIDs and the property-text syntax are as in `PCBDOC-FORMAT.md` §4. In a
footprint the coordinate origin is the footprint origin (the reference point set in the editor), not a board origin;
x grows to the right and y upwards (`PCBDOC-FORMAT.md` §7.1).

### 4.2 Text and code page

Pascal strings and property text are bytes in the **ANSI code page of the machine that saved the file** (`PCBDOC-FORMAT.md` §4.5);
there is no declared code page. Where a text may contain characters outside it, Altium Designer writes a `UNICODE` twin
(`PCBDOC-FORMAT.md` §4.7): in `Parameters` the keys `UNICODE__PATTERN` and `UNICODE__DESCRIPTION` with `UNICODE=EXISTS` (§7.3), as
lists of character codes (`PCBDOC-FORMAT.md` §4.8). Names in the footprint list, name block and `Data` blocks are ANSI only.

---

## 5. Document model

A `.PcbLib` is a list of independent footprints plus shared library data. Differences to a board:

* The coordinate system, layers and units are per library (the layer stack text in `Library/Data`, §6.2, §9), not per
  footprint. All footprints use the same mechanical layer pairs.
* Every primitive's net, polygon and component index is `0xFFFF` and the bytes 9 to 12 of the common header are
  `0xFFFFFFFF` (`PCBDOC-FORMAT.md` §6.11). A writer MUST write exactly these values; a reader ignores them.
* A primitive is identified inside a footprint by its **record index** as `PCBDOC-FORMAT.md` §1.2 defines it: the
  0-based position of its record in the `Data` stream that holds it, here the footprint `Data` stream (the name block
  is not counted). All side streams of §7 refer to it by that number. Since a footprint `Data` stream holds records of
  every type, a record index counts across types; in a `.PcbDoc` each type has its own storage, so the same definition
  counts the records of one type only (compare `PCBDOC-FORMAT.md` §6.28).
* The footprint's own properties (height, description) are in `Parameters` (§7.3), not in a primitive.

---

## 6. Library-level storages

### 6.1 `Library/Header`

`u32` 1.

### 6.2 `Library/Data`

Layout:

```
u32   length of the text, including the terminating NUL
bytes text (ANSI), 25 lines separated by CR (0x0D); line 1 starts the property list, lines 2 to 25
      start with |RECORD=Board   (§6.2.1); normally ends with NUL (a reader MUST accept a text without it)
u32   footprint count
repeat count: lps name                   (ANSI, §1.2)
```

The text is "board-style": a property list that uses the key families of a `.PcbDoc` `Board6/Data` record. The list of
footprint names is **not** sorted; it normally equals the storage creation order (it can differ where names needed
encoding or character replacement, §2.5).

A reader needs only the list at the end to enumerate the footprints. A writer writes the text as in §6.2.2.

#### 6.2.1 Key families

(See Appendix C for the values of individual keys.)

| Keys | Meaning |
|---|---|
| `FILENAME`, `KIND`, `VERSION`, `DATE`, `TIME` | `KIND=Protel_Advanced_PCB_Library`, `VERSION=3.00`; `FILENAME` is the path the library was saved under (a writer may set any text), `DATE`/`TIME` the save time |
| `V9_MASTERSTACK_*`, `V9_CACHE*` | the V9 layer stack: nine master layers and the layer cache (typically 102 layers, can be more, e.g. 1094) (`PCBDOC-FORMAT.md` §6.1.6) |
| `LAYERV7_*`, `LAYER<n>*` (V6) | the V7 and V6 layer descriptions (`PCBDOC-FORMAT.md` §6.1.6) |
| `MECHPAIR<i>L1`, `MECHPAIR<i>L2`, `*MECHKIND`, `*MECHENABLED` | mechanical layer pairs and layer kinds (§9.2) |
| `LAYERSET1` to `LAYERSET5`, `TOGGLELAYERS` | layer sets and the layer-visibility toggles |
| `DISPLAYUNIT` | 0 metric, 1 imperial |
| `SNAPGRIDSIZE`, `LIBGRIDSNGUIDE`, `DOTGRID`, `DOTGRIDLARGE`, `CFG2D.*`, `VP.*`, `2DCONFIGURATION` | editor grid and view state |
| `BOARDVERSION` | `5.01`; `5,01` when written on a machine with a decimal-comma locale: a reader MUST accept both |
| `VAULTGUID`, `FOLDERGUID`, `LIFECYCLEDEFINITIONGUID`, `REVISIONNAMINGSCHEMEGUID` | vault links; usually empty or null GUIDs |
| `CURRENT2D3DVIEWSTATE` | `2D` or `3D` |

There is **no** board outline (`VX0..`/`KIND0`), no `SHEETX`/`SHEETY`, no plane or net-class or rule keys, no object
prefix.

#### 6.2.2 What a writer must write

A `Library/Data` whose text is reduced to `|KIND=Protel_Advanced_PCB_Library|VERSION=3.00` (footprint list kept) makes
Altium Designer show a modal **Error** dialog when the library is opened: "The following exception occurred whilst
loading section Library" / "Catastrophic failure", with an OK button. After OK the library opens with its footprints and
primitives, and the document is not marked modified. The reduced text is therefore recoverable but not acceptable for
a writer; which of the missing keys are required is not specified (§12). A writer SHOULD copy the complete text of a
library saved by Altium Designer and replace the footprint list. The layer stack keys matter for the mechanical layer
pairs (§9).

On saving, Altium Designer sets `FILENAME` to the new path, `DATE` and `TIME` to the save time (`DATE` in the format
of the machine's locale, e.g. `DD/MM/YYYY`, `DD. MM. YYYY`, `DD.MM.YYYY`), recomputes every `*USEDBYPRIMS` flag from
the primitives the footprints really use, changes the `VP.*` view-state numbers, sets `2DCONFIGFULLFILENAME` to
`(Not Saved)` and may add keys such as `LIBGRIDSNGUIDE`. Layer names and `MECHKIND` keys are kept. A writer MAY write
any of these values; none is checked on loading.

### 6.3 `Library/ComponentParamsTOC`

A cache of the footprint properties for fast listing. `Header` is `u32` 1. `Data` is a property-like record:
`u32 length`, then one line per footprint joined by CR LF, NUL-terminated:

```
Name=<name>|Pad Count=<n>|Height=<mil number>|Description=<text>
```

`Height` is a number in mils without a unit (`Height=100` is 100 mil). A description may itself contain CR LF, so a
reader splits on `CR LF` followed by `Name=`. In a library with Unicode names the record starts with `|UNICODE=EXISTS`
and ends with `CR LF |UNICODE__NAME=..|UNICODE__DESCRIPTION=..|UNICODE=EXISTS` (character-code lists, `PCBDOC-FORMAT.md` §4.8).
There is at most **one** `UNICODE__NAME` and one `UNICODE__DESCRIPTION` for the whole stream, not one per line: where
present, `UNICODE__NAME` is the name of the first line and `UNICODE__DESCRIPTION` the description of the last line, and
the description twin ends with `13,10`, so the CR LF that ends a line belongs to the `Description` value. Altium
Designer 26 writes these twins incompletely: it may omit either of them although other lines need one, and it writes no
`UNICODE__NAME` once the names have become ANSI (§2.5). The TOC therefore cannot give the Unicode names of more than one
footprint: a reader takes them from each footprint's `Parameters` (§7.3).

**It is a cache and not authoritative.** A TOC may list fewer footprints than the library holds. Altium Designer 26
itself writes wrong lines: for footprints whose names exceed 31 characters it writes `Pad Count=0` and an empty
`Description`, the same values it shows for them after loading (§2.5). A library with the TOC removed or with a wrong
TOC opens with the correct footprint list and properties, and Altium Designer writes a correct TOC back (`Height` as
the mil value with up to 4 decimals, e.g. `116.9291`); the TOC is regenerated, never read for the footprint set. A
reader takes the footprint list from `Library/Data` and the properties from each `Parameters` stream.

### 6.4 `Library/Models`, `Library/ModelsNoEmbed`, `Library/Textures`

`Library/Models` holds the embedded 3D models: `Header` (`u32` count of models, often 0), `Data` (one property record
per model, as `PCBDOC-FORMAT.md` §6.9) and one stream per model named by its decimal index (`0`, `1`, ...) holding the
zlib-compressed STEP text (the stream starts `78 9C`). The records are

```
EMBED=TRUE|MODELSOURCE=Undefined|ID={GUID}|ROTX=..|ROTY=..|ROTZ=..|DZ=..|CHECKSUM=<i32>|NAME=<file name>
```

without a leading `|`. Libraries with a pad main block of 158 or less (§1.4) write the older order with a leading `|`
(`|ID={GUID}|ROTX=..|...|CHECKSUM=..|EMBED=TRUE|NAME=..`), as `PCBDOC-FORMAT.md` §6.9.1 describes for boards; a reader
accepts both.

* `ID` is the GUID that a component body (§8.4) names in its `MODELID` property.
* `CHECKSUM` is a 32-bit sum of the **uncompressed** STEP bytes: `Σ byte[i] × max(i, 1)` modulo 2^32, with `i`
  zero-based; Altium Designer computes it on saving. It is written as a signed number in `Library/Models/Data` and as
  an unsigned number in the body's `MODEL.CHECKSUM`. A library with `CHECKSUM=0` is accepted; on saving it Altium
  Designer fills in the correct checksum in both `Library/Models/Data` and the bodies.
* With the body's `MODEL.CHECKSUM` not matching the model, Altium Designer saves the library with no model
  (`Models/Header` 0) and a different `MODEL.CHECKSUM` in the body. With the model stream `Library/Models/0` emptied, it
  can save the library with the full model back: the stream's content is not the only source of the model, and how
  Altium Designer finds it is not specified (§12). A writer MUST NOT rely on an inconsistent checksum or an empty
  stream.
* A record with `EMBED=FALSE` may still have a stream; a reader uses the stream if it exists and the file name
  otherwise.

`ModelsNoEmbed` and `Textures` are storages that are empty (`Textures`: `PCBDOC-FORMAT.md` §6.10).

### 6.5 `Library/EmbeddedFonts`

A stream (not a storage; contrast the `.PcbDoc` storage `EmbeddedFonts6`): `u32` font count (0, 1, 2 …), then the
fonts exactly as `PCBDOC-FORMAT.md` §6.21. The fonts are those used by TrueType texts of the footprints (§8.3).

### 6.6 `Library/PadViaLibrary`

`Header` `u32` 0; `Data` is a property record
`|PADVIALIBRARY.LIBRARYID={GUID}|PADVIALIBRARY.LIBRARYNAME=<Local>|PADVIALIBRARY.DISPLAYUNITS=1`
(`PCBDOC-FORMAT.md` §6.27). The GUID is a per-library value; `LIBRARYNAME` the text `<Local>`.

### 6.7 `Library/LayerKindMapping`

As `PCBDOC-FORMAT.md` §6.37: `ws "1.0"` (§1.2), a `u32` stamp, a `u32` count, then (layer, layer kind) pairs, the
layer as the V6 number 57–72 for Mechanical 1–16 and `0x04000000 | n` for Mechanical *n* ≥ 17. The stamp is
0 when the count is 0. In a library Altium Designer 26 writes the entries in no fixed order (not sorted by layer);
a reader looks an entry up by its layer. Present in every library whose pads have a main block of 180 or more and in
libraries of those eras without pads; absent in every library with pad main blocks 110–171 (§1.4). Its relation to the `MECHKIND`
keys is in §9.2.

### 6.8 Missing storages

A library without `ComponentParamsTOC`, `FileVersionInfo`, `LayerKindMapping`, `PadViaLibrary`, `Models` or
`EmbeddedFonts`, or with `Library/Header` 0, opens in Altium Designer without any message, and Altium Designer writes
all of them back in the normal form on saving (`Library/Header` becomes 1). None of them is required in a file a writer
produces. A library whose fonts are used and whose `EmbeddedFonts` is missing opens normally.

### 6.9 Absent in a library

A library contains no `Board6`, `Polygons6`, `Nets6`, `Classes6`, `Rules6`, `Components6`, `Dimensions6`,
`Connections6`, `Embeddeds6`, `Arcs6`, `Pads6` or other whole-board streams of a `.PcbDoc` (`PCBDOC-FORMAT.md` §6): a
library keeps primitives only per footprint.

---

## 7. Footprint-level streams

Every footprint is a root storage with these items:

| Item | Kind | Present |
|---|---|---|
| `Data` | stream | always |
| `Header` | stream | always |
| `Parameters` | stream | always |
| `WideStrings` | stream | always |
| `PrimitiveGuids/{Header,Data}` | storage | newer writers (§1.4) |
| `UniqueIDPrimitiveInformation/{Header,Data}` | storage | from era A2/A3, when the footprint has pads |
| `ExtendedPrimitiveInformation/{Header,Data}`, `CustomMaskShapes`, `SharedUnion` | optional | for custom pads (§7.6) |

### 7.1 `Data`

```
lps   footprint name (ANSI; the u32 equals 1 + the string length, §1.2)
repeat until end:  u8 record type, then the blocks of that record (§3)
```

Record layouts are `PCBDOC-FORMAT.md` §6.12 to §6.23; the differences are in §8.

There is no record count in `Data` and no end marker: a reader reads to the end of the stream. Altium Designer ignores
trailing bytes after the last record that are too short for a record (e.g. `00 01 02 03`), and reads a `Data` stream
whose last record is cut away as its complete records, without a message in either case.

**Record order.** No sort key exists. Altium Designer does **not** sort the records by type when it saves, and in most
footprints it keeps the input order, mixed orders included (e.g. region, pad, text, text, region, region, region,
body, via). It does not always keep it:

* In some footprints it permutes records of one type while keeping the sequence of types (two arcs swapped; two bodies
  swapped; the pads and tracks of a chip footprint reordered within each type; the pads of a plane/thermal footprint
  written in exactly reversed order).
* In some footprints it groups the records by type and reverses the order within each type, at every save: a footprint
  stored as text, body, body, text (T₁, B₁, B₂, T₂) is saved as T₂, T₁, B₂, B₁, and that output saved again as
  T₁, T₂, B₁, B₂, with the `WideStrings` entries renumbered each time. This does not depend on `PrimitiveGuids` or
  `WideStrings`, and occurs with texts only or bodies only.
* In custom-pad footprints the body can be written before the pad-copper regions.

The rule is not specified (§12). Record indices can therefore change on a save. A reader and a writer MUST NOT give
meaning to the order of the records; a writer MAY write any order but MUST keep the side streams consistent with it.

### 7.2 `Header`

`u32` number of records in `Data`. Altium Designer reads at most this many records and stops at the end of `Data` if
it comes first (§2.6, §7.1).

### 7.3 `Parameters`

A property record (T, NUL-terminated) of the footprint:

```
|PATTERN=<name>|HEIGHT=<n>mil|DESCRIPTION=<text>|ITEMGUID=<GUID or empty>|REVISIONGUID=<GUID or empty>
```

* `HEIGHT` is the footprint height property, in mils with the suffix `mil` (e.g. `HEIGHT=39.3701mil`; often `0mil`).
  NOTE: it is the height entered by the user for the footprint, independent of the height of a body. Altium Designer
  writes `HEIGHT` with at most 4 decimals (`110.23622mil` becomes `110.2362mil`).
* `DESCRIPTION` may be empty. It may contain CR LF. A `|` inside the description cannot be stored: a description
  `A|B=C` in a file of another writer is saved by Altium Designer as `A`.
* `ITEMGUID`, `REVISIONGUID` are empty unless the library is managed in a workspace.
* `UNICODE=EXISTS` appears first and last with `UNICODE__PATTERN` and `UNICODE__DESCRIPTION` (character-code lists)
  when the name or description is not representable in ANSI.
* `AREA` (e.g. `AREA=462399999999.999936`) is optional; it stands after `REVISIONGUID` and before the `UNICODE__` keys,
  in files with pad main block 194. It is an area in iu² (10 000 iu per mil), written as a float. In known cases it
  equals the area of the bounding rectangle of the pads grown by their solder mask expansion and of the track centre
  lines: 68 × 68 mil for a 60 × 60 mil pad alone with a 4 mil expansion, and 125.1968 × 68.0314 mil for a footprint
  whose silkscreen tracks lie outside the pads. How arcs, texts and bodies count is not specified (§12). Altium
  Designer 26 does not add `AREA` and does not recompute it: it keeps an existing value, written with six decimals
  (`1.5` becomes `AREA=1.500000`), drops it where it rebuilds `Parameters` (footprints with names over 31 characters),
  and does not restore a removed one. Readers ignore it.
* Altium Designer 26 **drops unknown keys** on saving. A pass-through writer SHOULD still keep keys it does not know,
  since other tools may need them.

### 7.4 `WideStrings`

A property record `|ENCODEDTEXT<n>=<list of character codes>|...`, NUL-terminated, giving the Unicode text of the
texts whose `widestring_index` equals `n` (text block 1, offset 115, `PCBDOC-FORMAT.md` §6.18). An empty stream is the five bytes
`01 00 00 00 00`. Altium Designer writes an entry for the `.Designator` and `.Comment` special strings, too. A text
that names no entry uses the index `0xFFFFFFFF`, and then the text of block 2 (the ANSI copy, a Pascal string of at
most 255 bytes) is the text; Altium Designer reads such files and on saving writes entries for those texts (e.g.
`|ENCODEDTEXT0=46,68,...|` for `.Designator`). A footprint without `WideStrings` opens and gets the stream back.

Without the stream, texts are loaded from their ANSI copies: a text `µΩ电` becomes `µ??`, a non-BMP character `??`, and
the save writes entries for those ANSI texts (`ENCODEDTEXT0=63,63`, `ENCODEDTEXT1=181,63,63`). The Unicode text is
lost: a writer MUST write `WideStrings` for every text that is not pure ANSI.

### 7.5 `PrimitiveGuids`

`Header` is a `u32` count. `Data` is a sequence of 24-byte entries

```
u32 object code | u32 index | 16 bytes GUID
```

In a library, `object code` is the object type of the primitive for arcs, pads, vias, tracks, texts and fills (1 arc,
2 pad, 3 via, 4 track, 5 text, 6 fill; the object type byte of `PCBDOC-FORMAT.md` Appendix A.9), 0x59 for regions and
0x5A for bodies (the low bytes of the board codes 0x1359 and 0x155A, `PCBDOC-FORMAT.md` §6.38), and `index` is the
record index in the footprint `Data` (§5). One additional entry `(0x55, 0, GUID)` stands for the footprint itself.
Entries are not in record order. In a board the code also names the storage and `index` counts within it
(`PCBDOC-FORMAT.md` §6.38). A library without these streams opens, and Altium Designer writes them for every footprint
on saving.

### 7.5.1 `UniqueIDPrimitiveInformation`

`Header` a `u32` count. `Data`: one property record per pad, `|PRIMITIVEINDEX=n|PRIMITIVEOBJECTID=Pad|UNIQUEID=XXXXXXXX|`
(8 characters from `A-Z` and `0-9`). `PRIMITIVEINDEX` is the **record index** in `Data` (§5), not the pad ordinal. Only
pads have an entry; a footprint without pads has no such storage. Board form: `PCBDOC-FORMAT.md` §6.28. Removed streams
are rewritten by Altium Designer with new ids on saving.

### 7.6 Optional side storages (custom pads)

A pad with a custom (arbitrary) copper shape or a custom mask or paste shape has its geometry outside its
size-and-shape block (block 5, `PCBDOC-FORMAT.md` §6.16.7). The board formats of these storages are
`PCBDOC-FORMAT.md` §6.17. For a footprint (all indices are record indices, §5):

| Item | Content |
|---|---|
| `ExtendedPrimitiveInformation/{Header,Data}` | property records per primitive with extended attributes (`PCBDOC-FORMAT.md` §6.30) |
| `CustomMaskShapes` (stream) | `u32 count`, then property records for custom solder-mask and paste shapes (`PCBDOC-FORMAT.md` §6.17.2) |
| `SharedUnion` (stream) | `u32 count`, then owner records whose `REF<k>INDEX` values name the region records of the pad's custom **paste and solder-mask** openings, not its copper (`PCBDOC-FORMAT.md` §6.17.3) |

**Custom copper.** The copper of a custom pad is stored as in a board (`PCBDOC-FORMAT.md` §6.17.1): the pad itself is
a round 1-mil anchor (10 000 × 10 000 iu for an SMD pad, no block 5), and the copper is drawn by region records on the
pad's copper layer whose `PADINDEX` is the pad's record index + 1 (one-based, counting all records of `Data`, §7.1,
not only the pads; in a board it counts `Pads6` records). A library needs no `CustomShapes` storage:
Altium Designer 26 reads such a footprint as a custom pad and saves it without one. Altium Designer 26 attaches
the copper to whatever pad record the value names (that pad becomes the custom pad), so a writer that moves records
MUST renumber `PADINDEX` with the other indices (§7.1).

Altium Designer 26 reads these storages and writes them back **in the same text formats**, e.g.
`|PRIMITIVEINDEX=1|SPM0.LAYER=TOPPASTE|SPM0.SHAPE=CUSTOM|SPM0.XSIZE=0|SPM0.YSIZE=0` in `CustomMaskShapes`,
`|PRIMITIVEINDEX=0|OBJECTID=Pad|PRIMITIVESCOUNT=2|REF0INDEX=16|REF0OBJID=Region|REF1INDEX=17|REF1OBJID=Region` in
`SharedUnion` and `|PRIMITIVEINDEX=15|PRIMITIVEOBJECTID=Region|TYPE=Mask|SOLDERMASKEXPANSIONMODE=Manual|...` in
`ExtendedPrimitiveInformation`. All indices are the record indices of the **new** record order (§7.1: Altium Designer
may move records on saving). The entries of `CustomMaskShapes` are not in index order (index 1 may precede index 0),
so a reader looks entries up by `PRIMITIVEINDEX`.

---

## 8. Primitives in a footprint

### 8.1 Block lengths

Block lengths follow the saving release and are the same for every primitive of that type within one library:

| Primitive | Known lengths |
|---|---|
| track | 41, 45, 49 |
| arc | 52, 56, 60 |
| fill | 42, 46, 50 |
| via | 321, 351 |
| pad main block (block 4) | 110, 158, 170, 171, 194, 202 (current); 228 and 236 with a thermal-relief entry |
| pad size-and-shape block (block 5) | 0, 651, 711 |
| text block 1 | 226, 232, 240, 252 (block 2 is variable) |
| region | 195 to 272 |
| body | 465 to 1640 |

Readers use the declared lengths (§1.4). Altium Designer 26 writes pad main block 202 (thermal-relief pad 236) and
body blocks that are larger than those of earlier releases (e.g. 481 becomes 784, 479 becomes 786). Pad blocks are
numbered from 0 as in `PCBDOC-FORMAT.md` §6.16.1.

### 8.2 Pads, tracks, arcs, fills, vias

Layouts: `PCBDOC-FORMAT.md` §6.12 (tracks), §6.13 (arcs), §6.14 (fills), §6.15 (vias), §6.16 (pads). The library
values: net, polygon and component indices are `0xFFFF`. The layer of a primitive is stored as in a board, as the V6
layer byte and, in blocks long enough to hold it, the V7 layer id (a track on Mechanical 20 has byte 72 and V7 id
0x01020014); a reader takes the layer by the rule of `PCBDOC-FORMAT.md` §5.7.1 (the V7 id wins; byte 72 stands for
every mechanical layer above 16). A pad's hole, size and shape fields are as in a board. The power-plane, paste and mask expansion fields keep their meaning; the rule
that supplies the *auto* values is the board rule, which does not exist in a library: the value saved is the
manual value and the library carries no rule.

### 8.3 Texts

Layout `PCBDOC-FORMAT.md` §6.18. A footprint's texts include the special strings `.Designator` and `.Comment`; their font and
position are stored like any text. TrueType texts name a font that must be in `Library/EmbeddedFonts` (§6.5) or in the
system.

### 8.4 Regions and component bodies

Layouts `PCBDOC-FORMAT.md` §6.22 (regions) and §6.23 (bodies). Library-specific: regions and bodies in a library carry
**only plain double-precision vertex data**, even where `ISSHAPEBASED=TRUE` (e.g. a body with 32 flattened vertices and
no 37-byte segment copy of the board form). Region holes use the plain form. A region with `KIND=4` is a cavity
(`TRegionKind` 4, `PCBDOC-FORMAT.md` Appendix A.15; a board cut-out is kind 3) made in the library editor.

A body names its STEP model by `MODELID`, the GUID of a `Library/Models/Data` record (§6.4); the body's own
`MODEL.*` properties repeat model name, rotation, `DZ` and the checksum. When the body is on a library without a
model record, no model is shown.

---

## 9. Layers, layer pairs, units

### 9.1 Library layer stack

The library is not a board stack: the layer cache in `Library/Data` describes **which layers exist for the footprints**
(top and bottom copper, internal planes as a set, overlays, masks, paste, drill layers, mechanical 1 to 32 and the
special layers). NOTE: a new library created by Altium Designer 26 probably enables only Mechanical 1. Layers in
primitives are identified as in a board (§8.2; `PCBDOC-FORMAT.md` §5.7).

### 9.2 Mechanical layer pairs and kinds

The pairs are stored in `Library/Data` as `MECHPAIR<i>L1`/`MECHPAIR<i>L2` in the same form as `PCBDOC-FORMAT.md`
§6.1.7. Layer kinds (`PCBDOC-FORMAT.md` Appendix A.5) are stored twice, as in a board: in the `*MECHKIND` keys of the
V9_CACHE, V8 and V6 families and in `Library/LayerKindMapping` (§6.7). When they disagree, the mapping governs, as
in a board (`PCBDOC-FORMAT.md` §6.37): Altium Designer 26 takes each layer's kind from the mapping (also for a layer
that has no `MECHKIND` key), ignores `MECHKIND` keys that differ from it in any family, and on saving rewrites the
`MECHKIND` keys of all three families from the mapping. A library whose `LayerKindMapping` is empty is saved with a
mapping built from the `MECHKIND` keys. Writers SHOULD write both, equal.
A footprint's primitives name a layer, not a pair; the role of a mechanical layer (e.g. "Top 3D Body") is given by the
layer kind of that layer, not by its number. A reader that wants to tell, say, the courtyard from the assembly outline
uses the kinds, not the layer number.

### 9.3 Units

The displayed unit is `DISPLAYUNIT` (0 metric, 1 imperial). It affects only the editor; all stored values are in
internal units of 1/10000 mil (`PCBDOC-FORMAT.md` §4.2, §7.1), and `Parameters` `HEIGHT` is in mils (§7.3).

---

## 10. Writer checklist

1. Write `FileHeader` (§2.3), `Library/{Header,Data,...}` (§6), a storage per footprint (§7), then `FileVersionInfo` as
   copied bytes (§2.4).
2. Keep the three copies of each footprint name equal (§2.6); keep the 31-character rule and write `SectionKeys`
   for long names (§2.5).
3. Set net, polygon and component indices to `0xFFFF` and the bytes 9 to 12 of the common header to `0xFFFFFFFF` (§5).
4. Write `Header` with the record count of `Data`; write `WideStrings` for texts (§7.4).
5. Use one era's block lengths consistently in a library (§8.1).
6. Write `Models` stream, `Models/Data` record and the body's `MODELID` consistently (§6.4); write the checksum.
7. Write `PrimitiveGuids` and `UniqueIDPrimitiveInformation` with record indices (§7.5), if the era requires them.
8. Write the library layer stack with the mechanical pairs that the footprints use (§9).
9. Optional streams may be omitted; §6.8 and §7 state what Altium Designer regenerates.

## 11. Reader checklist

1. Open the compound file; check the `FileHeader` text (Altium Designer loads no primitives when it is the `.PcbDoc`
   text); do not rely on the f64 or the token, which may be missing (§2.3).
2. Take footprint names from the list in `Library/Data`; look up the storage as in §2.5.
3. Read `Data` to the end, with block lengths from the prefixes; stop at `Header` records or at the end, whichever
   comes first, and ignore trailing bytes too short for a record (as Altium Designer does, §7.1).
4. Read `Parameters` as a property record, preferring `UNICODE__` values.
5. Resolve `WideStrings`, `MODELID` and the layer pairs through the library data.
6. Treat `ComponentParamsTOC`, `Header`, `PrimitiveGuids`, `UniqueIDPrimitiveInformation` as caches; ignore the
   `FileHeader` token, the `AREA` key and unknown keys but keep them when rewriting.

---

## 12. Unresolved aspects

The following aspects are not determined by this specification.

| Topic | What is undetermined | Section |
|---|---|---|
| Minimal `Library/Data` | Which keys of the text are required for a load without an error message | §6.2.2 |
| `AREA` | Which releases write it; how arcs, texts and bodies count in it | §7.3 |
| Era boundaries | Whether libraries with pad main block 186 follow the A4/early-A5 row of the era table | §1.4, §6.7 |
| Models | How Altium Designer finds a model whose stream is empty or whose checksum differs; file-name resolution for `EMBED=FALSE` | §6.4 |
| `ComponentParamsTOC` | Which lines get the `UNICODE__` twins; when the cache lists fewer footprints than the library | §6.3 |
| Record order | The rule for the order of records within a type and for the regrouping by type on saving | §7.1 |
| Long names | Whether a footprint whose name exceeds 31 characters is loaded under its full name in any case; what decides between storage name and name block | §2.5, §2.6 |
| Damaged `Data` | What Altium Designer writes back for a `Data` stream with trailing bytes or a cut last record | §7.1 |

---

## Appendix A. Enumerations

All enumerations of the primitives are those of `PCBDOC-FORMAT.md` Appendix A (A.1 V6 layer byte, A.2 V7 ids, A.5
mechanical kinds, A.9 object ids, A.12 pad enums, A.13 text enums, A.15 region/body enums). Library-specific:

| Item | Values |
|---|---|
| `Library/Data` `KIND` | `Protel_Advanced_PCB_Library` |
| `PrimitiveGuids` object code | 1 arc, 2 pad, 3 via, 4 track, 5 text, 6 fill, 0x55 footprint, 0x59 region, 0x5A body (§7.5) |
| `DISPLAYUNIT` | 0 metric, 1 imperial |

## Appendix B. Glossary

* **Footprint**: a PCB component of a library; the root storage with its `Data` stream.
* **Record index**: 0-based position of a primitive record in the footprint `Data` stream (§5; the definition of
  `PCBDOC-FORMAT.md` §1.2 applied to that stream).
* **Storage key**: the compound-file name of a footprint (at most 31 characters, §2.5).
* **Era**: an era of `PCBDOC-FORMAT.md` §1.4, recognised in a library by the block lengths that a release writes
  (§1.4).

## Appendix C. `Library/Data` key inventory

Keys not listed here (the long families of the layer stack) follow `PCBDOC-FORMAT.md` §6.1.6.

| Key | Values |
|---|---|
| `KIND` | `Protel_Advanced_PCB_Library` |
| `VERSION` | `3.00` |
| `BOARDVERSION` | `5.01`; `5,01` on decimal-comma locales |
| `DISPLAYUNIT` | 0, 1 |
| `SNAPGRIDSIZE` | typically `50000`; other values occur |
| `CURRENT2D3DVIEWSTATE` | `2D`, `3D` |
| layer cache size | typically 102 layers; larger caches occur (e.g. 1094) |

## Licence

MIT License

Copyright (c) 2026 the PCBLIB-FORMAT contributors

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
