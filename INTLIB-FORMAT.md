# Altium Designer `.IntLib` File Format Specification (unofficial)

Version 0.8 (draft)

**Origin of the information.** This specification is based on publicly available information and on analysis of
integrated library files saved by Altium Designer. No Altium program code was decompiled or examined.

**Status.** Unofficial draft. Not produced, endorsed or reviewed by Altium. Altium, Altium Designer, CircuitMaker and
Protel are trademarks of Altium LLC and its affiliates, used here only to identify the file format. Provided as is,
without warranty: it may be incomplete or wrong, and later versions of Altium Designer may change the format.

**Licence.** MIT License, Copyright (c) 2026 the INTLIB-FORMAT contributors; full text in the Licence section at the end.

## Contents

1. Introduction
2. Container
3. Primitive encodings
4. Streams
   (4.1 `Version.Txt` · 4.2 `LibCrossRef.Txt` · 4.3 `Parameters   .bin` · 4.4 Embedded source libraries and models)
5. Compilation model (how the streams are derived from the source package)
6. Reading an integrated library
7. Source package (`.LibPkg`)
8. Writer checklist
9. Reader checklist
10. Unresolved aspects

Appendix A. Enumerations and constants · Appendix B. Glossary · Licence

---

## 1. Introduction

### 1.0 Scope

This document specifies the `.IntLib` integrated library of Altium Designer: its container, its three metadata
streams (version, component cross-reference, parameters), the way the source schematic libraries, PCB libraries and
other model libraries are embedded in it, and how the content is derived from the source package (`.LibPkg`) when
Altium Designer compiles it. Its purpose is interoperability: to allow independently developed software to list the
components of an integrated library, find their symbols, footprints and parameters, extract the embedded source
libraries, and to write integrated libraries that Altium Designer can use. It describes the data in the file only, not
the Altium Designer program.

The embedded libraries are complete `.SchLib` and `.PcbLib` files; their format is specified in `SCHLIB-FORMAT.md` and
`PCBLIB-FORMAT.md`, and the schematic records that they contain (RECORD numbers, parameters, model links) follow
`SCHDOC-FORMAT.md` where a record is shared with schematic sheets. This document does not repeat those formats; it
describes only the wrapper. The library package that is the source of an `.IntLib` is specified in `LIBPKG-FORMAT.md`;
it is a project file in the INI format of `PRJPCB-FORMAT.md` (§7 here).

§2–§3 apply to every reader and writer; §4 is the stream reference; §5 is the relationship between the compiled
streams and the source files; §6 is what a viewer needs; §8 and §9 collect the requirements for writers and readers;
§10 lists what is not yet determined.

### 1.1 Overview

An `.IntLib` is a Microsoft Compound File (CFB) with a fixed, small set of top-level streams:

```
Version.Txt                the format version (the number 2)
LibCrossRef.Txt            component -> symbol library, description, parts, models
Parameters   .bin          component parameters, model parameters
SchLib/0.schlib            the source schematic library, complete, compressed
SchLib/1.schlib            ... one stream per source .SchLib
PCBLib/0.pcblib            the source PCB library, complete, compressed
CKT/0.ckt                  a SPICE model file (when a component links one)
SIPinModelLibrary/0.silib  a signal-integrity model file (when a component links one)
```

The integrated library holds **whole copies** of the source libraries (the embedded `SchLib/0.schlib` is
byte for byte the source `.SchLib` file, §4.4), not a re-encoded subset. The three metadata streams are an index
over them: `LibCrossRef.Txt` says which embedded library holds each component and which models (footprints,
simulation models) each component is linked to, and `Parameters   .bin` holds a text copy of every component's and
every model's parameters, so that a library browser can list and search components without opening the embedded
libraries.

Altium Designer cannot edit an `.IntLib` in place. It can compile one from a library package (`.LibPkg`, §7), make one
from the documents of a design project, make one from a database library, and extract (decompile) the source libraries
from it.

### 1.2 Conventions

**Requirement keywords.** The key words MUST, MUST NOT, REQUIRED, SHALL, SHALL NOT, SHOULD, SHOULD NOT, RECOMMENDED,
MAY and OPTIONAL are to be interpreted as described in RFC 2119.

**Informative notes.** Paragraphs and table cells beginning "NOTE:" are informative, as is any statement qualified
by "probably"; they describe a probable interpretation that is not part of the specification.

**Normative references.** RFC 2119; Microsoft Compound File Binary File Format (`[MS-CFB]`); ZLIB Compressed Data
Format (RFC 1950) and DEFLATE (RFC 1951); Windows code pages; `SCHLIB-FORMAT.md`, `PCBLIB-FORMAT.md` and
`SCHDOC-FORMAT.md` (the embedded libraries and their records); `PRJPCB-FORMAT.md` and `LIBPKG-FORMAT.md` (the source
package).

**Citations.** Other specifications of this set are cited by file name, e.g. `SCHDOC-FORMAT.md` §6.1.

**Notation.** Offsets are zero-based. `u32` is an unsigned 32-bit integer, little-endian. Byte values are written in
hexadecimal (`02`). A *block* is a `u32` length followed by that many bytes (§3.1). `{…}*` is zero or more
repetitions.

### 1.3 Conformance

* A **conforming reader** MUST read every integrated library that follows §2–§4, including the older forms of §4.3.3
  and §4.3.5, and MUST follow §9.
* A **conforming writer** MUST produce files that follow §2–§4 and §8.

### 1.4 Versions

`Version.Txt` holds the value 2 in all known files, written by Altium Designer releases from about Altium Designer 6 to
Altium Designer 26. There is no other version marker in the container. Altium Designer 26 writes the same layout as
older releases; the only known differences between releases are in the *content* of `Parameters   .bin` (key layouts,
§4.3.3; record framing, §4.3.5) and in the embedded libraries themselves (their own versions).

---

## 2. Container

### 2.1 Compound file

An `.IntLib` is a Microsoft Compound File Binary file (the OLE structured storage format of `[MS-CFB]`): signature
`D0 CF 11 E0 A1 B1 1A E1`, version 3 (major 3, minor 62 = 0x3E), 512-byte sectors, 64-byte mini sectors, mini stream
cut-off 4096. The root entry has no class identifier. The file size is a multiple of 512. Altium Designer uses the same
compound-file parameters (version, sector sizes, cut-off) for `.SchLib`, `.PcbLib`, `.SchDoc` and `.PcbDoc`
(`PCBDOC-FORMAT.md` §2.1); the root class identifier differs by file type: recent `.SchLib` and `.SchDoc` files carry a
random one (`SCHLIB-FORMAT.md` §2.2, `SCHDOC-FORMAT.md` §2.2).

Stream and storage names are case-sensitive as written below; note the three spaces in `Parameters   .bin`.

Altium Designer creates the directory entries in the order `Version.Txt`, `SchLib`, `PCBLib` (and the other model
storages), `LibCrossRef.Txt`, `Parameters   .bin`. The root entry and every storage carry a modification time, the
compile time. Altium Designer does not depend on the time stamps, the directory entry order or the placement of free
space when it reads the file: a copy rewritten by another compound-file writer reads like the original.

### 2.2 Streams and storages

| Path | Kind | Present | Content |
|---|---|---|---|
| `Version.Txt` | stream | always | §4.1 |
| `LibCrossRef.Txt` | stream | always | §4.2 |
| `Parameters   .bin` | stream | always | §4.3 |
| `SchLib/` | storage | always (a package without a schematic library cannot be compiled) | one stream `<n>.schlib` per source `.SchLib` (§4.4) |
| `PCBLib/` | storage | when the package holds a `.PcbLib` | one stream `<n>.pcblib` per source `.PcbLib` |
| `CKT/` | storage | when a component links a SPICE model file | one stream `<n>.ckt` per model file |
| `SIPinModelLibrary/` | storage | when a component links a signal-integrity model | one stream `<n>.silib` |

No other storage or stream is known. `<n>` is a decimal number without leading zeros, starting at 0, counted separately
per storage (§5.3).

An integrated library whose package holds a schematic library but no PCB library has no `PCBLib/` storage: it consists
of `Version.Txt`, `LibCrossRef.Txt`, `Parameters   .bin` and `SchLib/0.schlib`, and its components have empty model
lists.

### 2.3 Stream envelope

Every stream except `Version.Txt` and the embedded libraries has a one-byte *envelope flag* followed by the data:

| Flag | Meaning |
|---|---|
| `00` | the data follows as is |
| `02` | the data is one zlib stream (RFC 1950; header `78 9C`) |

No other flag value is defined. The flag is also present in `Version.Txt` (always `00`, §4.1). All embedded libraries
(§4.4) are compressed. Whether Altium Designer would leave an embedded library smaller than the threshold below
uncompressed is not specified; writers SHOULD compress every embedded library.

For `LibCrossRef.Txt` and `Parameters   .bin` Altium Designer chooses the flag by the size of the data after the flag
(the *payload*): a payload of up to **1 024 bytes** is stored raw (flag `00`), one of 1 025 bytes or more is compressed
(flag `02`). The test is on the size alone, not on the compression gain, and it is applied to each stream separately.
Altium Designer reads by the flag, not by the size: a stream above the threshold stored raw with flag `00` is read like
a compressed one. A reader MUST accept both flags in both streams. A writer MAY compress always.

Decompressed streams are used as if stored with flag `00`. Altium Designer writes the zlib stream with the default
compression level (header `78 9C`); readers MUST NOT depend on it.

---

## 3. Primitive encodings

### 3.1 Blocks and strings

All multi-byte integers are little-endian.

* **block**: `u32 n`, then `n` bytes.
* **string block**: a block whose first byte is a character count `c` and whose remaining bytes are the `c` characters
  (`n = c + 1`; a string is at most 255 characters). The string is not terminated.
* **record text** (`Parameters   .bin`, §4.3): a block holding `|`-separated `Key=Value` pairs, normally followed by one
  `00` byte (the block length includes it). Some older files omit the `00` (§4.3.5).

### 3.2 Text encoding

All text is in the Windows ANSI code page of the machine that compiled the library; the code page is **not** recorded.
Examples: `0xB5` for µ in a Western European file, and double-byte GBK sequences in a file compiled on a Chinese system.
A reader that needs the characters MUST assume a code page (the system's, or the user's choice) and SHOULD allow
overriding it. Altium Designer replaces characters that the code page cannot represent by a similar letter or by `?`
(a symbol description containing `Ω` is written with `O`). There is no Unicode twin (as there is in the `.SchDoc` and
`.PcbDoc` formats) in the metadata streams.

Strings longer than 255 characters cannot be represented in a string block: Altium Designer cuts a longer description
to 255 characters in `LibCrossRef.Txt`, while `Parameters   .bin` keeps the full description and full parameter values
(a record there has a 32-bit length).

---

## 4. Streams

### 4.1 `Version.Txt`

Five bytes: the envelope flag `00` followed by `u32 2`: `00 02 00 00 00`. 2 is the only known value; its meaning is not
specified beyond that. Writers MUST write it as given. Readers SHOULD check the value and refuse a different one.

### 4.2 `LibCrossRef.Txt`

The component cross-reference. Envelope (§2.3) around:

```
u32  ComponentCount
Component * ComponentCount

Component :=
    string-block  Name              the library reference of the component (§4.2.1)
    string-block  SchLibPath        ":\SchLib\<n>.schlib"
    u32           Parts             number of parts of the symbol (§4.2.2)
    string-block  Description       the component description
    string-block  SourcePath        full path of the source .SchLib at compile time
    u32           ModelCount
    Model * ModelCount

Model :=
    string-block  ModelName         the model name (footprint name, SPICE model name, ...)
    string-block  ModelType         "PCBLIB", "SIM" or "SI" (Appendix A.1)
    u32           One               always 1 (§4.2.4)
    string-block  ModelPath         ":\PCBLib\<n>.pcblib", ":\CKT\<n>.ckt" or ":\SIPinModelLibrary\<n>.silib"
    string-block  ModelSourcePath   full path of the source library or model file at compile time
```

The grammar consumes the stream exactly, with no byte left over.

#### 4.2.1 `Name`

The library reference of the component, the name under which the symbol is stored in the embedded `SchLib`. The stream
holds the full name; the storage name inside the `.SchLib` differs for names of 31 characters or more, names with a
character that a storage name cannot hold (`/ \ : ? * " < > ! |`), and names that collide after these changes
(`SCHLIB-FORMAT.md` §2.3, §2.3.1).

Components are listed **sorted by `Name`**, over all libraries together, with the case-insensitive, locale-aware
string comparison of Windows (the "word sort" of `CompareStringEx` with `NORM_IGNORECASE`: hyphens and apostrophes are
ignored at the first level, so `PART-50` sorts after `PART3-X`, and punctuation sorts before digits, so `CON2.5-4`
sorts before `CON-25`) in the locale of the compiling machine. Neither plain ordinal comparison nor `SORT_STRINGSORT`
gives this order. Components of different libraries are interleaved; the order is not the library order.

Altium Designer sorts the cross-reference itself when it reads the file, but pairs it with the component records of
`Parameters   .bin` by position (§4.3.1, §6). A writer MUST therefore write the cross-reference and the component
records in the same order, and SHOULD sort as described (or at least by a case-insensitive comparison). A reader MUST
NOT depend on the order.

#### 4.2.2 `SchLibPath`, `Parts`

`SchLibPath` is always of the form `:\SchLib\<n>.schlib` (the leading `:\` is the root of the integrated library). It
names the embedded schematic library that holds the symbol, `<n>` as in §2.2.

`Parts` is the number of parts of the symbol (multi-part symbols): 1 for a single-part symbol. It equals the symbol's
`PartCount` record value − 1 (the schematic library stores the part count plus one).

#### 4.2.3 `Description`, `SourcePath`

`Description` is the component's description text (`ComponentDescription` of the symbol record, truncated to 255
characters). `SourcePath` is the absolute path of the `.SchLib` file the symbol came from, as it was when compiled,
possibly of another machine (`<folder>\<name>.SchLib`): it is informational and MUST NOT be used to find
files.

#### 4.2.4 Models

Each model is a link from the symbol to a model, one entry per link *that Altium Designer could resolve and validate*
(§5.4). The list is in the order of the links of the symbol; the default (current) footprint is listed in the position
of its link. A component may have no model or many.

* `ModelName`: the name of the model: the footprint name inside the `.PcbLib`, or the name of the SPICE model.
* `ModelType`: `PCBLIB`, `SIM` or `SI`. See Appendix A.1. Whether `PCB3DLib` model links of a symbol appear is not
  specified.
* `One`: 1. It is **not** a copy of the `DatafileCount` key of the symbol's model-link record: links whose record has
  no `DatafileCount` key still hold 1. Its meaning is not specified. `One` MUST be 1: Altium Designer fails (the
  application terminates with an error) while reading the components of a library in which a model link has `One` = 0
  or `One` = 2.
* `ModelPath`: the embedded stream holding the model: `:\PCBLib\<n>.pcblib` for `PCBLIB`, `:\CKT\<n>.ckt` for `SIM`
  (the SPICE model), `:\SIPinModelLibrary\<n>.silib` for `SI`.
* `ModelSourcePath`: the source file path at compile time, informational like `SourcePath`.

### 4.3 `Parameters   .bin`

The text parameters of the components and models. Envelope (§2.3) around a sequence of *record text* blocks (§3.1)
that runs to the end of the data (there is no count):

```
{ block( "Key=Value|Key=Value|…" 00 ) }*
```

The stream consists of whole records that fill it exactly. The number of records is
`ComponentCount + ModelCount + DistinctModels` where `ModelCount` is the total number of model links of §4.2 and
`DistinctModels` is the number of library model records (§4.3.4).

#### 4.3.1 Record order

1. For each component, in the order of `LibCrossRef.Txt`: its *component record* (§4.3.2), then one *model record*
   (§4.3.3) for each of its models, in the order of its model list.
2. Then one *library model record* for every different model, **sorted by model name** with the same comparison
   as the components (§4.2.1).

The three kinds of record are distinguished only by position: use `LibCrossRef.Txt` to find them.

#### 4.3.2 Component record

`Key=Value` pairs separated by `|`, no leading or trailing `|`. The keys are the *parameters of the component*
(Altium Designer's component parameters, shown in the library's parameter table) plus a few the compiler adds. The
values are the parameter values as strings. Altium Designer 26 writes the keys of the following table; files of the
oldest layout (layout 0 of §4.3.3) have none of them:

| Key | Meaning |
|---|---|
| `Comment` | the symbol's comment text (the schematic `Comment` string; `*` when the symbol defines none) |
| `Component Kind` | the name of the symbol's component kind (`SCHDOC-FORMAT.md` §6.1): `Standard` (0), `Mechanical` (1), `Graphical` (2), `Net Tie (In BOM)` (3), `Net Tie` (4), `Standard (No BOM)` (5) or `Jumper` (6) |
| `Component Type` | the same value as `Component Kind` (see below) |
| `Description` | the symbol's description (`ComponentDescription`); absent when empty |
| `Designator` | **the library reference**, not the symbol's designator (`R?`) |
| `Footprint` | name of the *current* footprint model of the symbol; present even when the footprint could not be resolved (§5.4) |
| `Library Reference` | the component's library reference (= `Name`) |
| `Pin Count` | the number of pin records of display mode 0 of the symbol, all parts together (part 0 included), hidden pins included; absent in layout 1 (§4.3.3). A designator held by several pin records (a pin repeated in every part, or twice in one part) counts once per record; pins of the other display modes are not counted. The value is computed from the pins, not copied from the stored `AllPinCount` (`SCHDOC-FORMAT.md` §6.1), and differs from it where a designator repeats |

In addition every user parameter of the symbol appears, with its name and value as in the schematic library
(`Manufacturer`, `Value`, `Tolerance`, `Supplier 1`, `Packaging`, `ComponentLink1URL`, …). Parameters whose value is
empty are omitted. The keys of the symbol's own system parameters are *not* repeated. The value text is the parameter's
text as written, not its evaluated value.

`Component Type` has the same value as `Component Kind`. In files with double-byte text it may be cut short (`Stand`,
`Standa`; §4.3.5).

#### 4.3.3 Key layouts

Four layouts of the component record are known:

| Layout | Keys |
|---|---|
| 3 | all keys sorted alphabetically without regard to case, `Designator`, `Component Type`, `Pin Count` in their place |
| 2 | the other keys sorted, then `Designator`, `Component Type`, `Pin Count` (in that order) |
| 1 | the other keys sorted, then `Designator`, `Component Type`; no `Pin Count` |
| 0 | only the symbol's user parameters, sorted; no `Comment`, `Component Kind`, `Designator`, `Footprint`, `Library Reference` |

Altium Designer 26 writes layout 3. Layouts 0 to 2 occur in older files; the release that wrote a file is not recorded.
A file normally uses one layout throughout, but a file may mix layouts. A reader MUST NOT depend on the order of keys,
nor on the presence of any key of the table of §4.3.2 (in layout 0 a component's footprint and library reference are
known only from `LibCrossRef.Txt`). A writer SHOULD write layout 3.

#### 4.3.4 Model records and library model records

*Model record*, one per model link of the component: for a `PCBLIB` link

| Key | Meaning |
|---|---|
| `Description` | the `Description` of the model link record in the symbol when it is not empty; otherwise the description of the footprint in the `.PcbLib`; omitted when both are empty |
| `Height` | the footprint's height, as a number *in mils* with up to 4 decimals (`39.3701` for 1.0 mm), no unit; `0` when the footprint has none |
| `Pad Count` | number of pads of the footprint |

For a `SIM` link: `Kind=General|Netlist=@DESIGNATOR %1 %2 @MODEL|Spice Prefix=X|SubKind=SPICE Subcircuit` (the
parameters of the SPICE model link). For an `SI` link: `Tech=<technology>|Type=IC` (e.g. `Tech=HCT|Type=IC`).

*Library model record* (the trailer, sorted by model name, §4.3.1), one per different model:

* for a `PCBLIB` model, `Description` of the **footprint itself** in the `.PcbLib` (omitted if empty), then `Height`,
  `Pad Count` as above. The record equals the footprint's own parameters in the embedded `.PcbLib` and differs from the
  model record only in `Description`;
* for a `SIM` or an `SI` model, an empty record (the block holds a single `00` byte).

Different models are counted by `(ModelPath, ModelName)` without regard to case: two links to the same footprint of the
same embedded `.PcbLib` give one library model record. The trailer is built from every compiled symbol, including
symbols dropped as duplicate library references (§5.5): the footprint of a dropped duplicate gets a library model
record even when no listed component uses it. A link that failed (§5.4) contributes no record.

Altium Designer requires the trailer: a library without it is accepted but yields no component (§6).

#### 4.3.5 Record framing in old files

In some older files some records have no terminating `00`. A reader MUST accept both forms (strip one trailing `00` if
present).

In older files with double-byte (GBK) text, component records may be cut short at the end (e.g. ending in
`Component Type=Stand`, `=Standa` or `=` where `Standard` was meant), while the framing of the stream stays intact (the
following record starts where the length says). A reader then loses only the end of the record. The framing of
double-byte text by Altium Designer 26 is not specified (§10).

### 4.4 Embedded source libraries and models

| Stream | Content |
|---|---|
| `SchLib/<n>.schlib` | a complete `.SchLib` file (CFB) |
| `PCBLib/<n>.pcblib` | a complete `.PcbLib` file (CFB) |
| `CKT/<n>.ckt` | a SPICE model or sub-circuit file, text |
| `SIPinModelLibrary/<n>.silib` | a signal-integrity pin model library, text (`@IDBM:` header) |

Each stream is the envelope flag `02` followed by a zlib stream (§2.3). After decompression the library streams are
complete compound files that start with `D0 CF 11 E0 A1 B1 1A E1` and are **identical, byte for byte, to the source
files** that the compiler read, including footprints that no symbol uses, 3D models embedded in a footprint, and
symbols whose model links could not be resolved.

A reader extracts a source library by decompressing the stream; the result is a normal `.SchLib` or `.PcbLib` and is
read as specified in `SCHLIB-FORMAT.md` and `PCBLIB-FORMAT.md`. Altium Designer's "extract sources" command restores
the libraries under their original names.

Text models are stored as they were in the source file. How other model files (for example `.mdl`) are stored is not
specified.

---

## 5. Compilation model

This clause describes how Altium Designer derives the streams of §4 from a library package. It is needed by writers
that imitate the compiler and by readers that want to interpret the data.

### 5.1 Inputs

The input is a library package (§7) listing `.SchLib` and `.PcbLib` documents (and optionally other model files).
Footprints may also come from the library file that a model link names, from the installed libraries and from the
package's search paths, in the order of §5.4 (`LIBPKG-FORMAT.md` §6.4).

### 5.2 Which libraries are embedded

Every `.SchLib` and `.PcbLib` of the package that holds a component or is linked by a model link is embedded, and as a
whole (a footprint that no symbol uses stays in the embedded `.PcbLib`). A `.PcbLib` that no model link resolves to is
**not** embedded. A `.PcbLib` from outside the package's documents that a model link resolves to (§5.4) is embedded in
the same way. Whether an unused `.SchLib` is embedded is not specified. `CKT` and `SIPinModelLibrary` streams are
created only for the model files that a component links.

### 5.3 Numbering of embedded streams

The embedded streams are numbered from 0 in the order of the package's documents (counting only the embedded ones,
§5.2), separately for `.SchLib` and `.PcbLib`: package order `A.SchLib`, `B.SchLib`, `A.PcbLib`, `B.PcbLib` gives
`SchLib/0` = A, `SchLib/1` = B, `PCBLib/0` = A, `PCBLib/1` = B. One stream is shared by all links into the same file.

### 5.4 Which model links appear

The compiler resolves each model link of each symbol. A link is written to `LibCrossRef.Txt` and `Parameters   .bin`
only if:

1. the model is found (by name) in one of the model sources below; and
2. the pin map is valid: every pin of the symbol has a pad with the same designator in the footprint (extra pads are
   allowed). A pin that has a map definer (`RECORD=47`, `SCHDOC-FORMAT.md` §6.47) is tested against the pad
   designators of its map definer instead of its own designator; the other pins of the link are tested against their
   own designators. Several pins may map to the same pad, and one pin may map to several pads.

A link that fails either test is omitted silently from the stream (the symbol and its `Footprint` parameter are kept);
Altium Designer reports the problem in its Messages panel. A symbol linking a footprint that does not exist, or a
three-pin symbol linking a two-pad footprint, gives a component with an empty model list. The footprint name is matched
without regard to case, and `ModelName` has the spelling of the *link*, not of the footprint. Component aliases of the
symbol are not listed as components. Map definers are not recorded in `LibCrossRef.Txt` or `Parameters   .bin`; they
remain only in the embedded `.SchLib`.

The compiler takes the footprint from the first of these sources that holds it (`LIBPKG-FORMAT.md` §6.4):

1. the library file named by the link (`ModelDatafile<i>`, `SCHDOC-FORMAT.md` §6.45), when the link names one;
2. the `.PcbLib` documents of the package, the first in package order;
3. the installed libraries;
4. the package's search paths (`[SearchPath<n>]`, `LIBPKG-FORMAT.md` §5.5).

A `.PcbLib` that lies in the package folder but is none of these is not used.

### 5.5 Duplicate library references

If two source `.SchLib` files hold a component with the same library reference, only the first (in package order) is
written to the streams; the second is dropped from `LibCrossRef.Txt` and `Parameters   .bin` (the embedded
`SchLib/<n>.schlib` still contains it, §4.4). A symbol reachable only through such a duplicate is therefore invisible to
a reader that uses only the streams. The dropped copy's footprint still gets a library model record (§4.3.4). Files
exist in which a duplicate keeps the copy of the higher-numbered library; the reason is not specified.

### 5.6 What the compiler copies into the parameter records

* The component record is built from the symbol's `LibReference`, `ComponentDescription`, `Comment`, the number of
  pins, the name of the current footprint, and all user parameters (§4.3.2). Everything in it is derivable from the
  embedded `.SchLib`.
* The model record is built from the model link record of the symbol (its `Description`) and the footprint's `HEIGHT`
  (in mils) and pad count.
* The library model record is built from the footprint's own parameters (§4.3.4).

### 5.7 Re-compiling

Compiling equal sources gives identical streams: `Version.Txt`, `Parameters   .bin` and the embedded libraries are
byte-identical, compressed bytes included (the zlib output is deterministic), and `LibCrossRef.Txt` differs only in
`SourcePath` and `ModelSourcePath`. Only the compound file's time stamps (§2.1) and the source paths change.

With `[Design] OpenOutputs=1`, the default of a package, compiling also installs the output `.IntLib` in Altium
Designer's installed libraries; with `OpenOutputs=0` it does not (`LIBPKG-FORMAT.md` §7.3).

---

## 6. Reading an integrated library

A component list (what Altium Designer's Components panel shows) needs only the three small streams:

1. Open the compound file; read `Version.Txt` (§4.1).
2. Read and decompress `LibCrossRef.Txt`; parse §4.2; for each component note the symbol library, the description and
   the list of models.
3. Read and decompress `Parameters   .bin`; split it into records (§4.3); assign the records to the components and
   models by position (§4.3.1): record index `i` is a component record, then its models, and so on. The trailer
   records are not needed unless a footprint's own description is wanted.
4. To show a symbol, decompress `SchLib/<n>.schlib` and read the component named `Name` from it as in `SCHLIB-FORMAT.md`
   (the library may be large: decompress once and keep it).
5. To show a footprint, decompress `PCBLib/<n>.pcblib` and read the footprint `ModelName` (`PCBLIB-FORMAT.md`).

Altium Designer reads the file the same way, with these consequences for writers: it sorts the cross-reference by name
but takes the parameter records by position, so component *i* of the sorted list gets the *i*-th component record of
the file (§4.2.1); a library without the trailer records is accepted but yields no component, so a writer MUST write
the trailer; a library without the `Parameters   .bin` stream yields all components with their models and no
parameters.

---

## 7. Source package (`.LibPkg`)

The source of an integrated library is a *library package* project, specified in `LIBPKG-FORMAT.md`: a text file in
the INI format of `PRJPCB-FORMAT.md`, written by Altium Designer as:

```
[Design]
Version=1.0
HierarchyMode=0
...

[Document1]
DocumentPath=Lib.SchLib

[Document2]
DocumentPath=Lib.PcbLib
```

Only `[Design]` and the `[Document<n>]` sections with `DocumentPath` are required: a package containing exactly
`[Design] Version=1.0` and the document list compiles without any message. The package's own settings (output folder,
search paths, error reporting) are specified in `LIBPKG-FORMAT.md` §5. The integrated library is written as
`<package name>.IntLib` into the package's output folder: by default `Project Outputs for <package name>` beside the
package, or the folder of `[Generic_EDE] OutputDir` or `[Design] OutputPath` (`LIBPKG-FORMAT.md` §7.2). With
`[Generic_IntLibOptions] OldFormat=True` Altium Designer 26 writes no `.IntLib` (`LIBPKG-FORMAT.md` §5.6). Document
paths are relative to the `.LibPkg` or absolute; the order of `[Document<n>]` is the order of §5.3.

---

## 8. Writer checklist

1. Write a compound file (§2.1) with `Version.Txt`, `LibCrossRef.Txt`, `Parameters   .bin` and the embedded libraries.
2. `Version.Txt` is `00 02 00 00 00`.
3. Every embedded library is the whole source file, compressed: flag `02` and one zlib stream (§2.3, §4.4).
4. `LibCrossRef.Txt`: list the components sorted by name (§4.2.1); every `SchLibPath` and `ModelPath` names a stream that
   exists; `Parts` is the symbol's number of parts; `One` is 1 (§4.2.4); string blocks have `n = c + 1` and at most 255
   characters.
5. `Parameters   .bin`: one component record per component, in the order of `LibCrossRef.Txt`, followed by one model
   record per model, then one library model record per different model, sorted by model name (§4.3.1); `Designator`
   is the library reference (§4.3.2); heights are in mils. The trailer is required (§6).
6. Use one ANSI code page for all text and keep characters it cannot represent out of the data (§3.2).
7. Drop components whose library reference duplicates an earlier one and models that cannot be resolved (§5.4–§5.5);
   do not claim a model that does not exist.
8. Compress the small streams or not (§2.3): both are accepted; Altium Designer leaves a payload of up to 1 024 bytes
   uncompressed.

## 9. Reader checklist

1. Accept both envelope flags in both streams (§2.3); refuse unknown flags.
2. Parse blocks defensively: check `n` against the remaining length and `n = c + 1` for string blocks.
3. Do not rely on the order of keys in a parameter record, nor on the presence of `Pin Count`.
4. Treat all paths in the metadata streams except `:\…` stream paths as informational.
5. Decode text with a configurable code page (§3.2).
6. Ignore streams and storages that are not listed in §2.2, and do not refuse a file because of one.
7. An unreadable embedded library is an error of that library only; the cross-reference stays usable.
8. Treat `One` ≠ 1 as a damaged link (§4.2.4), and a missing trailer as a damaged file (§6).

## 10. Unresolved aspects

The following aspects are not determined by this specification.

| Topic | What is undetermined | Section |
|---|---|---|
| `One` field | Its meaning; whether values other than 0, 1 and 2 are accepted. | §4.2.4 |
| `Version.Txt` | Whether any value other than 2 exists or is accepted. | §4.1 |
| Small embedded libraries | Whether an embedded library below the compression threshold is ever stored raw. | §2.3 |
| Other model kinds | How `PCB3DLib` model links, `.mdl` model files and other model kinds are represented. | §4.2.4, §4.4 |
| Non-representable characters | Which character is written for characters outside the code page, beyond the best-fit replacement of §3.2. | §3.2 |
| Double-byte text | How Altium Designer 26 frames records with double-byte text. | §4.3.5 |
| Other ways of making a library | Whether integrated libraries made from a design project, from a database library or by component acquisition differ from compiled packages beyond `SourcePath`. | §1.1 |
| Unused schematic libraries | Whether a `.SchLib` of the package without any compiled component is embedded. | §5.2 |
| Trailer order | Whether Altium Designer relies on the sorted order of the library model records. | §4.3.1 |
| Duplicate resolution | Why some files keep the copy of a duplicate library reference from the higher-numbered library. | §5.5 |
| Model sources | Whether the compiler goes on to the other sources when the library file named by a link does not hold the footprint; the order among several installed libraries that hold it (`LIBPKG-FORMAT.md` §11). | §5.4 |

---

## Appendix A. Enumerations and constants

### A.1 Model types (`ModelType`)

| Value | Meaning | Stream |
|---|---|---|
| `PCBLIB` | PCB footprint | `PCBLib/<n>.pcblib` |
| `SIM` | SPICE simulation model (netlist) | `CKT/<n>.ckt` |
| `SI` | signal-integrity model | `SIPinModelLibrary/<n>.silib` |

The model-link record of the schematic library uses the same type names (`ModelType=PCBLIB`, `SIM`, `SI`, `PCB3DLib`:
`SCHDOC-FORMAT.md` §6.45).

### A.2 Constants

| Item | Value |
|---|---|
| CFB signature | `D0 CF 11 E0 A1 B1 1A E1` |
| Envelope flags | `00` plain, `02` zlib |
| `Version.Txt` | `00 02 00 00 00` |
| Compression threshold | payload > 1 024 bytes |
| Height unit in model records | mil (1 mm = 39.3701 mil) |
| Stream path prefix | `:\` |

## Appendix B. Glossary

* **Integrated library (IntLib)**: a compiled library that holds symbols, footprints and models in one file.
* **Library package (LibPkg)**: the project file whose compilation produces an integrated library (§7).
* **Envelope**: the one-byte flag in front of a metadata stream or embedded library (§2.3).
* **Component record, model record, library model record**: the three kinds of record of `Parameters   .bin` (§4.3).
* **Library reference**: the name of a component in a schematic library; the key of a component in an integrated library.
* **Footprint**: a PCB model of a component, an entry of a `.PcbLib`.

## Licence

MIT License

Copyright (c) 2026 the INTLIB-FORMAT contributors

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
