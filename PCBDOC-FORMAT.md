# Altium Designer `.PcbDoc` File Format Specification (unofficial)

Version 0.15 (draft)

**Origin of the information.** This specification is based on publicly available information and on analysis of
PCB files saved by Altium Designer. No Altium program code was decompiled or examined.

**Status.** Unofficial draft. Not produced, endorsed or reviewed by Altium. Altium, Altium Designer, CircuitMaker and
Protel are trademarks of Altium LLC and its affiliates, used here only to identify the file format. Provided as is,
without warranty: it may be incomplete or wrong, and later versions of Altium Designer may change the format.

**Licence.** MIT License, Copyright (c) 2026 the PCBDOC-FORMAT contributors; full text in the Licence section at the end.

## Contents

1. Introduction
2. Container
3. Record framing
4. Value encoding
5. Document model
6. Storage reference (6.0 conventions; 6.1 … 6.46 by storage)
7. Geometry semantics
8. Writer checklist
9. Reader checklist
10. Unresolved aspects

Appendix A. Enumerations · Appendix B. Glossary · Appendix C. ASCII key names of binary fields · Licence

---

## 1. Introduction

### 1.0 Scope

This document specifies the `.PcbDoc` printed-circuit-board document format of Altium Designer: the container, the
framing of the records inside its streams, the encoding of values, the document model (how records refer to each
other), every storage and record type found in files saved by Altium Designer, and the geometric meaning of the stored
data. Its purpose is interoperability: to allow independently developed software to read PCB documents saved by
Altium Designer and to write documents that Altium Designer opens. It describes the data in the files only, not the
Altium Designer program.

§2–§5 apply to every reader and writer; §6 is the per-storage reference; §7 defines the geometry; §8 and §9 collect
the requirements for writers and readers; §10 lists the aspects of the format that are not yet determined.

The footprint library format `.PcbLib` shares most primitive layouts with `.PcbDoc` but uses a different container
layout (one storage per footprint). It is specified in `PCBLIB-FORMAT.md`, which cites the sections of this document
for the record layouts; it is out of scope here except where noted.

### 1.1 Overview

A `.PcbDoc` file holds one PCB design. Three serialisations exist:

| Form | Container | Identification | Use |
|---|---|---|---|
| Binary 6.0 (normal) | OLE2 / Compound File Binary; one **storage** per object kind, each with a `Header` and a `Data` stream | root streams `FileHeader` and `FileHeaderSix`; storages named with a `6` suffix (`Board6`, `Tracks6`, …) | the form Altium Designer saves by default; the only form a writer is required to produce |
| Binary 5.0 | the same container with storages named without the `6` suffix (`Board`, `Tracks`, …); no `FileHeaderSix` | `FileHeader` = `PCB 5.0 Binary File` | older save format, still offered as a save filter (§2.8) |
| ASCII | plain text, one record per line | first record `\|RECORD=Board\|…` | export format; support by readers is optional (§2.7) |

In the binary forms each object kind lives in its own storage. A storage's `Data` stream is a concatenation of
**records**; its `Header` stream is a 4-byte count. Records are of two broad kinds:

* **property records**: text `|KEY=VALUE|KEY=VALUE…` in the ANSI code page (board settings, nets, classes,
  components, polygons, rules, dimensions, side tables);
* **primitive records**: binary, little-endian, fixed-layout blocks (tracks, arcs, vias, pads, fills, texts, regions,
  3D bodies), some of which embed a property text.

Objects refer to each other by **position**: a track's net is the 0-based index of a record in `Nets6/Data`, its
component the index of a record in `Components6/Data`, and so on (§5). Coordinates are 32-bit integers in units of
1/10 000 mil (§4.2).

### 1.2 Conventions

**Requirement keywords.** The key words MUST, MUST NOT, REQUIRED, SHALL, SHALL NOT, SHOULD, SHOULD NOT, RECOMMENDED,
MAY and OPTIONAL are to be interpreted as described in RFC 2119.

**Normative references.** RFC 2119; the compound file format ([MS-CFB]); zlib (RFC 1950); Base64 (RFC 4648);
IEEE 754; Windows ANSI code pages; `STACKUP-FORMAT.md` (the content of `V9_STACKCUSTOMDATA`, §6.1.6.1).

**Citations.** Other specifications of this set are cited by file name, e.g. `` `SCHDOC-FORMAT.md` §6.1 ``.

**Files saved by Altium Designer.** Statements about what a file contains refer to files saved by Altium Designer,
not to files produced by other software or modified by other software after Altium Designer saved them (§2.10). Where
a rule lists exceptions (usually from imported designs or stale data), readers MUST accept the exceptions and writers
SHOULD follow the rule. Statements of the form "Altium Designer 26 …" describe the load and save behaviour of that
major release.

**Informative notes.** Paragraphs and table cells beginning "NOTE:" are informative, as is any statement qualified by
"probably"; they describe a probable interpretation that is not part of the specification. A field whose meaning is described as "not specified" MUST be preserved by readers that re-write the
file and SHOULD be written with the value given.

**Numbers and units.** "iu" (internal unit) = 1/10 000 mil = 2.54 nm; 1 mil = 10 000 iu; 1 mm = 393 700.787… iu
(§4.2). All binary integers are little-endian. Byte values are hexadecimal with a `0x` prefix or in `XX XX` form.
"cp1252" is the Windows ANSI code page 1252. Offsets in byte tables are decimal and relative to the start of the
block they describe.

**Byte-layout tables.** Columns: `Offset | Size | Type | Field | Meaning`. Types: `u8`, `u16`, `u32`, `i16`,
`i32` (little-endian integers), `f32`, `f64` (IEEE 754 little-endian), `GUID` (16 bytes, Windows byte order: u32, u16,
u16, 8 bytes), `ps` (Pascal string: u8 length + that many bytes), `ws` (u32 byte length + UTF-16LE including a NUL
code unit; §4.11). Fields marked "reserved/unknown" are listed with their known values; writers SHOULD write the usual value (the
first one listed unless stated otherwise).

**Indices.** The **record index** of a record is its 0-based position in its storage's `Data` stream. All index
references between storages use record indices (§5.1).

**Storage paths.** `X/Header` and `X/Data` denote the two streams of storage `X`.

### 1.3 Conformance

* A **conforming reader** MUST parse every binary 6.0 file of every era in §1.4 without loss and MUST follow §9.
  Support for era P5 (binary 5.0) is RECOMMENDED; support for ASCII files is OPTIONAL.
* A **conforming writer** MUST produce binary 6.0 files whose container and framing follow §2–§3, whose records follow
  §6, and whose cross-references follow §5. The minimum content is defined in §8.1. A writer SHOULD target era A5 or
  A6 (§1.4) and SHOULD reproduce Altium Designer's key order and default values (§8.3), so that its files compare
  cleanly with files re-saved by Altium Designer.
* The deviations that Altium Designer tolerates on load are listed in §8.5; tolerance of other deviations is not
  specified (§10).

### 1.4 Versions and eras

There is no program version number in the file: no key or stream names the writing release. The writing
generation is identified by a combination of markers: the form of `FileHeader` (§2.4), the length of `FileHeaderSix`
(§2.5), the **static entry count** of `FileVersionInfo` (§2.6), and the `Header` value of the option storages
(§6.32). Seven eras are distinguished. Their correspondence to Altium Designer releases is approximate and informative.

**Era detection (reader step, §9):**

1. `Board6` absent and `Board` present → **P5**.
2. `FileHeaderSix` absent → not written by Altium Designer as a 6.0 file (§2.10). Altium Designer 26 itself refuses
   such a file ("File type not recognised.", §2.5); a lenient reader MAY still read it as A1 with caution.
3. `FileHeader` in ShortString form (§2.4) → **A1**.
4. `FileHeaderSix` 24 bytes → **A2**; 32 bytes → **A3**.
5. `FileHeaderSix` 75 bytes and `FileVersionInfo` static count 33 without dynamic entries → **A4**.
6. Otherwise **A6** when the three option storages have `Header` = 0, else **A5**.

| Era | FileHeader | FileHeaderSix | FVI static count (last static `VER`) | Board6 `VERSION` | Storages first written in the era | Approximate release (informative) |
|---|---|---|---|---|---|---|
| A1 | ShortString | 24 B | 1, 8, 10, 11, 15, 18 (6.3 … Summer 09) | 5.00 | base set; `Violations6` (only A1, static ≤ 15); `Models`, `ModelsNoEmbed` (static ≥ 10); `Textures` (≥ 15); `T…Violation` storages (≥ 18) | DXP 2004 … Altium Designer Summer 09 |
| A2 | UTF-16, truncated | 24 B | 18, 21, 22, 24, 25, 26 (Release 10 … Release 14) | 5.00 | `BoardRegions`, `ExtendedPrimitiveInformation`, `SmartUnions` (static 26) | Altium Designer 10 … 14 |
| A3 | UTF-16, truncated | 32 B (+ f64 5.01) | 26, 27, 29, 31, 33 (Release 14 … Release 17.1) | 5.01 | `UniqueIDPrimitiveInformation` (26); `PadViaLibrary`, `PadViaLibraryCache`, `PadViaLibraryLinks`, `PinPairsSection`, `SignalClasses`, `UnionNames` (27); `PrimitiveParameters` (31); `WaivedViolations` (33) | Altium Designer 14 … 17 |
| A4 | UTF-16, truncated | 75 B (+ GUID) | 33, no dynamic entries | 5.01 | `LayerKindMapping` (in part of A4) | Altium Designer 18 |
| A5 | UTF-16, truncated | 75 B | 33 + dynamic entries, or 34 (Release 20.0) ± dynamic entries | 5.01 | `ConstraintManager` (static 34); later `PrimitiveGuids`, `PadViaCacheLibraryLinksSection`, `DrillManager`, `LettersGeometry`; UNICODE twins (§4.7) | Altium Designer 19 … 25 |
| A6 | UTF-16, truncated | 75 B | 34 | 5.01 | as A5, `PrimitiveGuids` in all files; `ViaInstancing` (not written by Altium Designer 26); `NewRules6` (feature, §6.6.8); option-storage `Header` = 0 | Altium Designer 26 |
| P5 | ShortString `PCB 5.0 Binary File` | absent | no `FileVersionInfo` | 5.00 / 5.01 / 5,01 | storages without the `6` suffix (§2.8) | "PCB 5.0 Binary File" save filter |

* The static count is a lower bound on the writing release: an old release keeps writing its own list long after
  newer releases exist, so A1 files with recent save dates exist.
* A dynamic `FileVersionInfo` entry implies a writing release at least as new as its `VER` (§2.6).
* The `VER` texts quoted in this table and in §2.6 ("6.3", "Release 17.1", …) are values stored in the file, not
  release numbers assigned by this specification.
* Primitive block lengths also follow the era (Tracks6 41/45/49, Texts6 123…252, Pads6 main block 110…296, …); the
  per-storage tables in §6 give them. These lengths are the reliable way to decode a record; the era only predicts
  them.
* Era differences that matter to readers:

| Feature | A1 | A2 | A3 | A4 | A5 | A6 |
|---|---|---|---|---|---|---|
| `KEEPOUT` key in the object prefix (§6.0.2) | no | no | some files | yes | yes | yes |
| `Models` records start with `\|` (§6.9.1) | yes | yes | only with static count ≤ 27 (Altium Designer 15 and earlier) | rarely | rarely | rarely |
| `UniqueIDPrimitiveInformation` (pad unique ids) | no | no | yes | yes | yes | yes |
| UNICODE twins `UNICODE__K` (§4.7) | no | no | no | no | yes | yes |
| Truncated records on double-byte code pages (§4.9) | no | some | no | some | some | no |
| Option storages `Header` | 1 | 1 | 1 | 1 | 1 | 0 |
| Board6 layer-table families (§6.1.6) | V6 (+V7 late) | V6, V7 (+V8 late) | V6, V7, V8, V9 | V6–V9 | V6–V9 | V6–V9 |

Altium Designer 26 writes era A6: option `Header` 0, static count 34, a 75-byte `FileHeaderSix` and `PrimitiveGuids`,
whatever the era (A1–A6, P5 or ASCII) of the file it loaded. It reads every era above and upgrades the file to
A6 on save (§8.4).

Writers SHOULD emit A5 (static count 34) or A6. Readers MUST accept all eras.

---

## 2. Container

### 2.1 Compound File (OLE2/CFB) header

| Offset | Size | Field | Value written by Altium Designer |
|---|---|---|---|
| 0 | 8 | Signature | `D0 CF 11 E0 A1 B1 1A E1` |
| 8 | 16 | Header CLSID | 16 zero bytes |
| 24 | 2 | Minor version | 0x003E |
| 26 | 2 | Major version | 3 (512-byte sectors) |
| 28 | 2 | Byte order | 0xFFFE |
| 30 | 2 | Sector shift | 9 |
| 32 | 2 | Mini sector shift | 6 |
| 34 | 6 | Reserved | 0 |
| 40 | 4 | Directory sectors | 0 |
| 44 | 4 | FAT sectors | depends on the file size |
| 48 | 4 | First directory sector | 1 |
| 52 | 4 | Transaction signature | 0 |
| 56 | 4 | Mini-stream cutoff | 4096 |
| 60 | 4 | First mini-FAT sector | 2 |
| 68 | 4 | First DIFAT sector | ENDOFCHAIN up to about 6.8 MiB; DIFAT sectors beyond |

* The 109 DIFAT slots of the header address 109 × 128 FAT entries × 512 B ≈ 6.8 MiB; larger files use one or more
  DIFAT sectors. Readers MUST follow the DIFAT chain; writers of larger files MUST write it.
* Sector layout (writer detail, irrelevant to readers): sector 0 = FAT, 1 = directory, 2 = mini-FAT, 3 = mini stream,
  then directory, mini-stream, FAT and large-stream sectors interleave in the order the storages were written; FAT
  sectors recur at 128-sector intervals in large files; the FAT usually describes more sectors than the file holds.
  A writer MAY use any
  valid layout: Altium Designer 26 loads files whose streams are packed in another order, and files written by an
  independent CFB writer (version 3, 512-byte sectors, mini stream, red-black trees), without loss.

### 2.2 Directory

| Property | Altium Designer |
|---|---|
| Root CLSID | zero (unlike recent `.SchDoc` files); a non-zero root CLSID is accepted on load and written back as zero |
| Storage and stream CLSIDs | zero |
| Root entry timestamps | creation 0; modification = save time (FILETIME) |
| Storage timestamps | creation and modification both set to the save time (creation ≤ modification by milliseconds) |
| Stream timestamps | 0 |
| Empty stream | size 0, start sector ENDOFCHAIN (0xFFFFFFFE) |
| State bits | 0 |
| Entry order | order of creation, not sorted: `[0] Root Entry, [1] FileHeaderSix, [2] FileHeader, [3] Texts, [4] Texts/Header, [5] Texts/Data, [6] EmbeddedFonts6, …`; every storage entry is followed by its `Header`, then its `Data` stream |
| Tree | ordinary CFB red-black tree (shorter name first, then case-insensitive compare); inside a storage the child is `Header` with `Data` as its left sibling |
| Names | at most 31 UTF-16 characters; longer storage names are cut to 31 characters (`TSilkToSolderMaskClearanceViola`, `TSilkToBoardRegionClearanceViol`); one storage has a zero-length name (§6.44.2) |

* The root modification time is the save time, independent of the locale-formatted Board6 `DATE`/`TIME` (§6.1.3);
  readers wanting a save date SHOULD use it.
* Top-level storage write order (same in all eras): `FileHeaderSix, FileHeader, Texts, EmbeddedFonts6, Board6,
  Advanced Placer Options6, Design Rule Checker Options6, Classes6, Nets6, Components6, Polygons6, Dimensions6,
  Coordinates6, EmbeddedBoards6, Connections6, Rules6, FromTos6, DifferentialPairs6, Embeddeds6, Arcs6, Pads6, Vias6,
  Tracks6, Texts6, Fills6, Regions6, ComponentBodies6, Pin Swap Options6, [Violations6 / T…Violation storages],
  WideStrings6, ShapeBasedRegions6, ShapeBasedComponentBodies6`, then (era-dependent) `FileVersionInfo, Models,
  ModelsNoEmbed, Textures, ExtendedPrimitiveInformation, UnionNames, SmartUnions, BoardRegions,
  UniqueIDPrimitiveInformation, PinPairsSection, SignalClasses, PadViaLibrary…, PrimitiveParameters,
  WaivedViolations` and the newer storages. `FileVersionInfo` follows `ShapeBasedComponentBodies6` in A1–A4 and moves
  later in A5/A6.
* The complete order written by Altium Designer 26 (a storage the file does not have is
  skipped): `Texts`, `EmbeddedFonts6`, `Board6`, `Advanced Placer Options6`, `Design Rule
  Checker Options6`, `Classes6`, `Nets6`, `Components6`, `Polygons6`, `Dimensions6`, `Coordinates6`,
  `EmbeddedBoards6`, `Connections6`, `Rules6`, `FromTos6`, `DifferentialPairs6`, `Embeddeds6`, `Arcs6`, `Pads6`,
  `Vias6`, `Tracks6`, `Texts6`, `Fills6`, `Regions6`, `ComponentBodies6`, `Pin Swap Options6`, `WideStrings6`,
  `ShapeBasedRegions6`, `ShapeBasedComponentBodies6`, `Models`, `ModelsNoEmbed`, `Textures`, the `T…Violation`
  storages, `ExtendedPrimitiveInformation`, `UnionNames`, `SmartUnions`, `BoardRegions`,
  `UniqueIDPrimitiveInformation`, `PinPairsSection`, `SignalClasses`, `PadViaLibrary`, `PadViaLibraryCache`,
  `PadViaLibraryLinks`, `PrimitiveParameters`, `WaivedViolations`, `LayerKindMapping`, `ConstraintManager`,
  `ViaStructureManager`, `CounterHolesSection`, `UnionFeatures`, `ViaStructures`, `` (empty name), `CustomShapes`,
  `LettersGeometry`, `SharedUnion`, `CustomMaskShapes`, `PadViaCacheLibraryLinksSection`, `DrillManager`,
  `PrimitiveGuids`, `FileVersionInfo` (always last). The position of `NewRules6` (§6.6.8) in this order is
  not specified (§10).
* Readers MUST NOT depend on the order. Writers SHOULD use this order for clean comparisons, but Altium Designer 26
  does not depend on it: a file with an alphabetical directory, all timestamps zero and packed streams loads without
  loss, and is re-saved in the order above with timestamps.

### 2.3 Storage inventory

Every storage `X` contains exactly the two streams `X/Header` and `X/Data`, except `Models`, `Textures` and
`LettersGeometry`, which also hold numbered sub-streams or a third stream (§6.9, §6.10, §6.40). `X/Header` is always a
4-byte u32; its meaning is in the "Header" column (record count unless stated; details §3.6). An **empty
storage** is `Header` = 0 with a 0-byte `Data`, with the exceptions marked "never empty". For record storages
Altium Designer 26 reads the `Header` count: a storage whose `Header` is 0 is read as empty even when its `Data` holds
records (§3.6).

Framing families: **T** text records, **K** kind-prefixed text, **P** primitive records, and the binary families of
§3.5.

| Storage | Family | Header | Content | § | Present |
|---|---|---|---|---|---|
| `FileHeader` | stream | — | 24-byte identification | 2.4 | always |
| `FileHeaderSix` | stream | — | 24/32/75-byte identification | 2.5 | A1–A6 |
| `FileVersionInfo` | T | 1 | compatibility log | 2.6 | A1–A6 |
| `Board6` | T | 1 | one record: board settings, outline, layer stack | 6.1 | always |
| `Nets6` | T | records | nets | 6.2 | always |
| `Classes6` | T | records | object classes | 6.3 | always |
| `SignalClasses` | T | records | xSignal classes | 6.3 | A3+ |
| `Components6` | T | records | component placements | 6.4 | always |
| `Polygons6` | T | records | polygon pours and split planes | 6.5 | always |
| `Rules6` | K | records | design rules and rooms | 6.6 | always |
| `NewRules6` | K | records | rules of kinds 67–69 (`RoutingNeckDown`, `WireBonding`, `ZAxisClearance`) | 6.6.8 | feature (A6) |
| `Dimensions6` | K | records | dimension objects | 6.7 | always |
| `DifferentialPairs6` | T | records | differential pairs | 6.8 | always |
| `FromTos6` | T | records | from-tos | 6.8 | always |
| `Models` | T + sub-streams | records | 3D model catalogue and embedded model files | 6.9 | A1 (static ≥ 10)+ |
| `ModelsNoEmbed` | T | records | linked models | 6.9 | as `Models` |
| `Textures` | T + sub-streams | records | 3D texture images | 6.10 | A1 (static ≥ 15)+ |
| `Arcs6` | P (type 1) | records | arcs | 6.13 | always |
| `Pads6` | P (type 2) | records | pads | 6.16 | always |
| `Vias6` | P (type 3) | records | vias | 6.15 | always |
| `Tracks6` | P (type 4) | records | tracks | 6.12 | always |
| `Texts6` | P (type 5) | records | texts | 6.18 | always |
| `Texts` | P (type 5) | 3 | warning texts for pre-6.0 readers; never empty | 6.19 | always |
| `Fills6` | P (type 6) | records | fills | 6.14 | always |
| `Regions6` | P (type 11) | records | regions, flattened outline | 6.22 | always |
| `ShapeBasedRegions6` | P (type 11) | records | regions, exact outline | 6.22 | always |
| `ComponentBodies6` | P (type 12) | records | 3D bodies, flattened outline | 6.23 | always |
| `ShapeBasedComponentBodies6` | P (type 12) | records | 3D bodies, exact outline | 6.23 | always |
| `BoardRegions` | P (type 11) | records | layer-stack regions (rigid-flex); never empty | 6.24 | A2+ |
| `Connections6` | LB | records | ratsnest lines | 6.25 | always |
| `WideStrings6` | W | entries | UTF-16 strings of texts and dimensions | 6.20 | always |
| `EmbeddedFonts6` | EF | fonts | embedded TrueType/OpenType fonts | 6.21 | always |
| `UnionNames` | UN | 1 / 0 | union names | 6.26 | A3+ |
| `SmartUnions` | T | records | unions with behaviour | 6.26 | A2+ |
| `UnionFeatures` | IDT | entries | per-union flags (`DEADCOPPER`) | 6.26 | feature (A5+) |
| `SharedUnion` | T | owner records | primitives forming a pad's custom shape | 6.17 | feature (A5+) |
| `PadViaLibrary` | PVL | templates | the document's own pad/via templates | 6.27 | A3+ |
| `PadViaLibraryCache` | PVL | templates | cached external templates | 6.27 | A3+ |
| `PadViaLibraryLinks` | T | records | pad/via → template links | 6.27 | A3+ |
| `PadViaCacheLibraryLinksSection` | F10 | entries | binary pad/via → cache template links | 6.27 | late A5+ (rarely A4) |
| `UniqueIDPrimitiveInformation` | T | records | pad unique ids | 6.28 | A3+ |
| `PrimitiveParameters` | T | group heads | component parameters | 6.29 | A3 (static ≥ 31)+ |
| `ExtendedPrimitiveInformation` | T | records | mask expansions of free primitives | 6.30 | A2+ |
| `CustomShapes`, `CustomMaskShapes`, `CornerRadiusChamfer`, `CustomReliefs` | T | records | pad side tables | 6.17 | feature |
| `ViaStructures`, `ViaStructureManager` | T | records | IPC-4761 via structures | 6.31 | feature (kept on re-save) |
| `Advanced Placer Options6`, `Design Rule Checker Options6`, `Pin Swap Options6` | T | 1 (A1–A5), 0 (A6) | option records; never empty | 6.32 | always |
| `T<Kind>Violation` (one per violation class) | T | records | DRC violations | 6.33 | feature (A1 static ≥ 18+) |
| `WaivedViolations` | T | records | waived violations | 6.33 | A3 (static ≥ 33)+ |
| `Violations6` | F276 | entries | old violation objects | 6.33 | A1 only |
| `Coordinates6` | T | records | coordinate markers | 6.34 | always (rarely non-empty) |
| `EmbeddedBoards6` | T | records | embedded board arrays | 6.35 | always |
| `ConstraintManager` | ONE | 1 | Constraint Manager document | 6.36 | A5 (static 34)+ |
| `LayerKindMapping` | ONE | 1 | mechanical layer kinds | 6.37 | part of A4, A5+ |
| `PrimitiveGuids` | F24 | entries | primitive GUID table | 6.38 | late A5+ |
| `DrillManager` | DM | 1 | drill-tool grouping cache | 6.39 | late A5+ |
| `LettersGeometry` | LG | glyph groups | TrueType glyph outline cache | 6.40 | late A5+ |
| `ViaInstancing` | VI | prototypes | via prototype/instance cache; not written by Altium Designer 26 | 6.41 | A6 (some files) |
| `RegionHoles` | RH | entries | exact (arc) form of region holes | 6.42 | feature (A6) |
| `RuleAdditionalData` | RAD | records | clearance-rule object matrix | 6.43 | feature (A5) |
| `CounterHolesSection` | CH | 0 | counterbore/countersink definitions | 6.44 | feature (A5+) |
| (empty name) | CHP | 0 | pad → counterhole links | 6.44 | with `CounterHolesSection` |
| `SimbeorCacheSection`, `SimberianCacheSection` | T | 0 | field-solver result caches | 6.45 | feature (A5) |
| `Embeddeds6`, `PinPairsSection` | — | 0 | always empty | 6.46 | always / A3+ |

"Feature" storages are written only when the design uses the feature; they are not era markers.

What Altium Designer 26 writes:

* **Always**, empty ones with `Header` 0: every storage of §2.2's 26 order except those listed next, including
  `Texts`, `Models`, `ModelsNoEmbed`, `Textures`, `BoardRegions`, `PrimitiveGuids`,
  `PadViaCacheLibraryLinksSection`, `ConstraintManager`, `LayerKindMapping`, `WaivedViolations`, `PinPairsSection`,
  `SignalClasses`, `UnionNames`, `SmartUnions`, `UniqueIDPrimitiveInformation`, `ExtendedPrimitiveInformation`,
  `PrimitiveParameters` and the three `PadViaLibrary…` storages.
* **Only when needed**: `LettersGeometry` (first TrueType text), `DrillManager` (first hole), `Models/<i>` (embedded
  model), `NewRules6` (rule kinds 67–69), `CustomShapes`, `CustomMaskShapes`, `SharedUnion`, `UnionFeatures`,
  `CounterHolesSection` with the empty-name storage, `ViaStructureManager` / `ViaStructures`, and `T…Violation`
  storages of violations that still exist (others are removed on save).
* **Never**: `ViaInstancing` and `Violations6` (both dropped on re-save), the P5 names without the `6` suffix
  (converted).

`LettersGeometry`, `ViaInstancing`, `DrillManager`, `PadViaCacheLibraryLinksSection`, `PadViaLibraryCache`,
`PrimitiveGuids` and the two Simbeor caches hold data that can be derived from other storages (glyph outlines, via
grouping, drill-tool grouping, template links, field-solver results); the geometry and links they hold are also in
the primary storages. Readers MAY ignore them. Altium Designer 26 rebuilds
`LettersGeometry`, `DrillManager`, `PadViaLibraryCache` and `PrimitiveGuids` on save, creating them where the input
lacked them, and does not write `ViaInstancing` at all. Missing *empty* storages are tolerated and recreated
on save. Removing a *non-empty* `LettersGeometry`, `PrimitiveGuids` or `DrillManager` is tolerated: each is
rebuilt (`PrimitiveGuids` with new GUIDs). Removing a non-empty `PadViaLibraryCache` while
`PadViaCacheLibraryLinksSection` points into it makes Altium skip every primitive storage silently (§6.27.1); removing both storages, or only the links, is tolerated and both are rebuilt.
So the dangling links are the trigger, and these storages are not all optional for writers. There is no `BendingLines` storage: bending lines are `BoardRegions` keys (§6.24).

### 2.4 `FileHeader` (24 bytes)

| Variant | Bytes | Eras |
|---|---|---|
| ShortString | `u32 19`, `u8 19`, ASCII `PCB 5.0 Binary File` (4 + 1 + 19 = 24) | A1, P5 |
| Truncated UTF-16 | `u32 19`, UTF-16LE `PCB 5.0 Bi` (only the first 10 of the 19 characters; 4 + 20 = 24) | A2–A6 |

* The u32 is the character count of the full text (19) in both variants. The stream is always 24 bytes: the UTF-16
  text is cut, not padded. Readers MUST NOT validate the text beyond the prefix. Writers SHOULD write the
  truncated UTF-16 variant.
* Altium Designer 26 always writes the truncated UTF-16 variant, also when it re-saves an A1 or P5 file that had
  the ShortString form. It does not check the form on load when `FileHeaderSix` is present: a 6.0 file with a
  ShortString `FileHeader` loads without loss.
* The text names format 5.0 in 6.0 files too; the 6.0 marker is `FileHeaderSix`.

### 2.5 `FileHeaderSix`

| Offset | Size | Type | Field | Meaning |
|---|---|---|---|---|
| 0 | 4 | u32 | text length | 19 |
| 4 | 20 | ps | identification | `PCB 6.0 Binary File` (ASCII) |
| 24 | 8 | f64 | format version | 5.01 (`0A D7 A3 70 3D 0A 14 40`); present in the 32- and 75-byte variants; equals Board6 `VERSION` |
| 32 | 4 | u32 | GUID text length | 38 |
| 36 | 39 | ps | document GUID | upper-case braced GUID text `{XXXXXXXX-XXXX-XXXX-XXXX-XXXXXXXXXXXX}`; present in the 75-byte variant |

| Length | Content | Eras |
|---|---|---|
| 24 | identification only | A1, A2 |
| 32 | + f64 | A3 |
| 75 | + f64 + GUID | A4–A6 |

* The GUID is a random version-4 GUID, unique per file, and occurs nowhere else in the file. Altium Designer
  26 writes a new GUID at every save, also when the same board is saved twice.
* The f64 is 5.01 regardless of the locale (Board6 `VERSION` follows the locale, §6.1.3).
* `FileHeaderSix` is **required**: Altium Designer 26 refuses a 6.0 file without it ("File type not recognised.") and
  reads nothing from it, although `FileHeader` and all storages are present. A 24- or 32-byte stream is
  accepted without loss and re-saved as 75 bytes. The identification text is checked: a text other than
  `PCB 6.0 Binary File` is refused like a missing stream ("File type not recognised.", empty board); the f64 is not
  checked and is rewritten as 5.01.
  The length byte of the Pascal string is 0x13, equal to the u32 text length before it.
* Writers MUST write `FileHeaderSix` and SHOULD write the 75-byte variant with a fresh random GUID.

### 2.6 `FileVersionInfo`

One text record (§3.2), `Header` = 1. Keys in order: `COUNT`, then for each entry n = 0 … COUNT−1: `VERn`, `FWDMSGn`,
`BKMSGn`, and for **dynamic** entries also `GUIDn` and usually `ISDYNAMICn=TRUE`. All values except `COUNT` and
`ISDYNAMICn` are **character-code lists** (§4.8): `VER0=54,46,51` = "6.3".

* The record is a compatibility log: each entry names the release that introduced a format change and carries the
  HTML warning shown when a newer file is opened in an older release (`BKMSG`) or an older file in a newer release
  (`FWDMSG`). The **static** entries (no `GUIDn`) form a fixed list per release that grows with every format change;
  their number ("static count") identifies the writing release family (§1.4).
* **Dynamic** entries are appended after the static list only when the design uses the feature they describe.
* Writers SHOULD copy the static list of the targeted era verbatim (texts as written by Altium Designer) and add a
  dynamic entry for each feature used.
* Altium Designer 26 **reads** the list: when static entries are missing (a shorter list, or an empty storage with
  `Header` 0), it loads the file without loss and writes a "File in Previous Format" report listing the `FWDMSG`
  cautions of the missing entries; a file without `FileVersionInfo` loads with no report.
  Only the report is produced: rule values such as the polygon-connect air gap and the silk-to-mask gap are kept on
  re-save and no rule is added or renamed, although the report says the air gap is set to its default.
  Missing entries 25–33 produce no report lines.
* On save Altium Designer 26 writes `COUNT=34` static entries (extending shorter lists), keeps every dynamic
  entry of the input, and rewrites some `VER`/`FWDMSG`/`BKMSG` texts to its current spelling (entry 23 becomes
  "Altium Designer update 19"). It adds the `Release 23.6 {6BEA64DA…}` footprint-parameter entry exactly when
  `PrimitiveParameters` holds records. It drops the `Release 24.6 {13768826…}` entry when no routing neck-down rule remains.

Static list (index — `VER` — change described):

| # | VER | Change |
|---|---|---|
| 0 | 6.3 | via connections to hatched/solid polygons controlled by the polygon connect rule |
| 1 | 6.6 | rounded-rectangular pads |
| 2–7 | 6.8 | arcs in solid regions; arcs in component bodies; matched-length rule attributes; board cut-outs; barcode text; polygon/layer-dependent connect style |
| 8–9 | 6.9 | embedded STEP models in bodies; pad jumper ids |
| 10 | 7.0 | linked STEP models |
| 11–14 | Winter 09 | per-layer via diameters; pad hole offsets; new manufacturing rules; 3D textures |
| 15–17 | Summer 09 | custom violations replace old violation objects; 32 mechanical layers; assembly test points |
| 18–20 | Release 10 | custom grids/guides; structured clusters; 3D movie manager |
| 21 | Release 10 update 1 | clearance sub-scopes for differential pairs |
| 22 | Release 10 update 15 | mask expansions for tracks, arcs, fills, regions |
| 23 | Release 12 | air-gap width in the polygon connect rule |
| 24 | Release 13 | silk-over-pads ↔ silk-to-mask rule conversion |
| 25 | Release 14 | differential-pair routing width |
| 26 | Release 15 | separate top/bottom solder mask for pads |
| 27 | Release 15.1 | multi-line PCB text |
| 28 | Release 16.0 | pad/via hole tolerance |
| 29–30 | Release 17.0 | component parameters; back-drilling |
| 31–32 | Release 17.1 | waived violations; object-specific keep-outs |
| 33 | Release 20.0 | propagation delay for primitives |

(The static count is the number of entries present: static 29 = entries 0–28, last `VER` "Release 16.0". The `VER`
text of entry 23 is "Altium Designer update 19" in some files; the spelling of entry 30 varies.)

Known dynamic entries (`VER`, `GUID`, feature):

| VER | GUID | Feature |
|---|---|---|
| Release 19.0 | {2FD2E35A-671E-4995-A94B-C2FA8949ABE1} | customisable thermal relief options for pads and vias |
| Release 19.0 | {3804E4AA-F70A-463F-9BD5-1E0A561BA685} | micro-vias |
| Release 19.0 | {66BED4C0-5BF9-403D-B80E-3765D71D4EEF} | pre-calculated impedance profiles |
| Release 19.0 | {AAA83409-A5DE-40E5-939E-A31F9EB0011B} | printed-electronics layers |
| Release 20.0 | {EB6C2620-E193-494D-9A1B-EAEBA75A049A} | PCB system parameters (no `ISDYNAMIC` key) |
| Release 21.0 | {35CC8822-A8FD-4559-9071-86356B0A8FFD} | enhanced rigid-flex mode (bending lines, bookbinders, custom splits) |
| Release 22.0 | {66C85BEE-8545-4D54-9B33-5D696B5DA205} | IPC-4761 via types |
| Release 22.2 | {7F7679ED-54B1-43A5-8F69-9801CE2F376F} | rigid-flex (advanced) mode |
| Release 22.6 | {524E65F9-EBC4-44DB-B5C2-0824D4B83A08} | custom pad shapes |
| Release 23.5 | {26677C05-43AA-4428-AF8D-31C34E27762D} | custom thermal relief |
| Release 23.5 | {555C64A6-ABF0-4697-B3D6-63EF83070EFA} | paste mask for through-hole pads |
| Release 23.6 | {6BEA64DA-D88F-41D1-8A37-CF5ACC674104} | footprint parameters |
| Release 23.6 | {AB11252D-8A80-45B1-9EFA-E3DC4F67AE00} | custom masks for pads |
| Release 23.10 | {43A5E9CE-B6C9-4828-A747-453974D8E2B2} | Constraint Manager rules |
| Release 24.4 | {DAE28E86-047C-4546-B4AE-93EB88C7E8FC} | polygon pours with "Obey Rules" |
| Release 24.6 | {13768826-CC63-48FB-AB37-8B879A8E5C35} | routing neck-down rules (dropped on save when none remain) |
| Release 24.6 | {FF4640AD-91EF-45DF-AF64-504D11BCEF7A} | single-layer PCB |
| Release 26.4 | {D86213FB-51BE-4F9D-9947-F6B802CB9E5C} | advanced polygon-pour engine (true arcs) |

A file holding a dynamic entry was saved by a release at least as new as its `VER`. Rarely, an otherwise
normal recent file has an empty `FileVersionInfo` (`Header` 0, `Data`
0 bytes); readers MUST tolerate this.

### 2.7 ASCII serialisation

**Grammar.**

* Plain text in the ANSI code page (usually cp1252), lines separated by CRLF, no header line, no NUL
  bytes.
* A record is one line starting with `|RECORD=<name>|` followed by `|KEY=VALUE` pairs, split exactly as a T payload
  (§3.2). Some lines start with `RECORD=` **without** the leading bar (Region and ComponentBody records that follow a
  DifferentialPair, Text, Fill or Polygon record); readers MUST accept both forms.
* A line that does not start with `|RECORD=` or `RECORD=` continues the previous record: text values with embedded
  line breaks (e.g. layer-stack notes) are written across several lines.
* The first record is `RECORD=Board`, with the same keys as `Board6`; its sections are separated by a bare CR followed
  by `|RECORD=Board|`, exactly as inside the binary record (§6.1.1).
* Lengths carry the unit `mil` (no `mm` value outside free-text parameter values); booleans `TRUE`/`FALSE`; floats in
  the Delphi form ` 1.80000000000000E+0002` (§4.3). Exception: arc radii `R<i>` of vertex lists (§7.3) are sometimes
  written as a bare number (`R0=2.3620`), mostly in `Region` records, rarely in `Board` and `Polygon` records. A bare
  length is in mil: it equals the distance from (`CX`, `CY`) to (`VX`, `VY`) in mil. Readers MUST read a length
  without a unit as mil. (Files not written by Altium, §2.10, may use `mm`.)
* The second key of a record is usually an ownership or index key: `NET=`, `COMPONENT=`, `INDEXFORSAVE=` or `ID=`.

**Record names** (an ASCII save and a binary save of one design have the same number of records per kind, in the same order):

| ASCII `RECORD=` | Binary storage | Note |
|---|---|---|
| `Board` (+ CR-separated sections) | `Board6` | |
| `AdvancedPlacerOptions`, `DesignRuleCheckerOptions`, `PinSwapOptions` | the three option storages | |
| `EngineeringChangeOrderOptions`, `GerberOptions`, `OutputOptions`, `PrinterOptions`, `TestpointOptions` | none | ASCII only |
| `Class` | `Classes6` | |
| `Net` | `Nets6` | |
| `Component` | `Components6` | |
| `ParamItem` | `PrimitiveParameters` | one record per component parameter: `PRIMITIVEINDEX=Component#<n>`, `NAME`, `VALUE`, `ISIMPORTED` |
| `Polygon` | `Polygons6` | |
| `Rule` and `DXPRule` | `Rules6` | every rule twice: an old form (`SCOPE1COUNT`, `SCOPE1_0_KIND` …) and the current form |
| `DifferentialPair` | `DifferentialPairs6` | |
| `Embedded` | `Dimensions6` | a dimension group: `OBJECTID=13` followed by the keys of its parts in the same record |
| `Connection` | `Connections6` | |
| `Arc` (`ARC` in a few files), `Pad`, `Via`, `Track`, `Text`, `Fill` | the primitive storages | field names: Appendix C |
| `Region` | `Regions6` **and** `BoardRegions` | one more record than `Regions6`: the board region (`OBJECTKIND=BoardRegion`) |
| `ComponentBody` | `ComponentBodies6` | `MODEL.*` keys only |

**What ASCII omits.** No ASCII record carries embedded 3D model files (`Models` streams), embedded fonts, the
`WideStrings6` table (a text's Unicode string is written inline as `WIDESTRING=` with comma-separated UTF-16 code
units, non-BMP characters as two surrogates), the shape-based region and body storages, or the cache and side
storages of §6.38–§6.46. NOTE: A design saved as ASCII therefore probably loses its embedded models and fonts. Altium
Designer 26 also drops the `UNICODE__` twins of nets and classes in ASCII output: a net named `Ω°中-NET` is written
only as its 8-bit best fit `O°?-NET`, so names outside the code page are lost, while texts keep `WIDESTRING`.

Further omissions and differences in Altium Designer 26 output: texts owned by a coordinate or a
dimension (§6.18.2 bytes 9–12) are not exported; the superclasses `All Polygons` (`KIND=7`) and `All Differential
Pairs` (`KIND=6`) are not exported (so `Classes6` has 2 records more than the ASCII file); rules of `NewRules6`
(§6.6.8) are exported with the other rules, with `INDEXFORSAVE` counted inside `NewRules6`; region records say
`ISSHAPEBASED=TRUE` with `MAINCONTOURVERTEXCOUNT` where the binary property text says `FALSE`; pad custom-shape keys
(`S<i>.LAYER`, `S<i>.VERTEXCOUNT`, `S<i>.VX<j>`/`VY<j>`, `SPM<i>.*`) are written inline in the pad record
(§6.17.1); the legacy `RECORD=Rule` form writes `COMMENTLENGTH=n` before `COMMENT`, so it can bound a comment that
holds `|` (the binary form cannot, §6.6.1); and the pad block-2 text (§6.16.1) is written literally after
`SWAPID_GATE=`, so a key-value parser sees bogus keys `&` and `0`.

**What ASCII adds.** Primitive records carry `INDEXFORSAVE` = the record index in the binary storage of a file saved at
the same time; text records carry a computed bounding box `X1 Y1 X2 Y2`; pad records carry `UNIQUEID` inline (the
binary keeps it in `UniqueIDPrimitiveInformation`, §6.28); pads and vias carry the rule-cache values with their cache
states (`CCS`/`CCSV`, `CPL`/`CPLV`, `CCW`, `CEN`, `CAG`, `CPE`, `CSE`, `CPC`, `CPR`, each with a `…V` state).
Appendix C maps binary offsets to these key names; §6 uses them in the Field column where established.

Altium Designer offers "PCB ASCII File (*.PcbDoc)" as a save filter, next to "PCB Binary Files", "PCB 3.0 Binary File
(*.pcb)", "PCB 4.0 Binary File (*.pcb)" and "PCB 5.0 Binary File (*.PcbDoc)"; Altium Designer 26 writes all five. Altium Designer 26 opens ASCII PcbDoc files, its own and older ones, and saves them as binary A6, but the
round trip is **lossy**:

* the board region of the ASCII file (the extra `Region` record) is imported as an ordinary region on the keep-out
  layer with `ISBOARDCUTOUT=TRUE`, `KEEPOUT=TRUE` and `NAME=Default Layer Stack Region`, so the board gains a cut-out
  covering its own shape;
* the auto-generated layer classes lose `AUTOGENERATEDCLASS`/`AUTOGENERATEDCLASSKIND` and become `SUPERCLASS=TRUE`;
* rules are written `LAYER=TOP` (as for any loaded file, §6.6.1), Board6 `LOCKED` becomes `FALSE`, `RESTORELAYER`
  `TOP`, `COPPERINVALIDATE` is dropped.

Writers MUST produce binary files.

### 2.8 Binary 5.0 (era P5)

A P5 file carries the 5.0 `FileHeader` and no `FileHeaderSix`. OLE files of this kind with an empty directory (no
entries at all) also occur and hold nothing to decode.

* Same CFB container and Altium-style layout (storage timestamps, write-order directory starting `FileHeader,
  EmbeddedFonts, Board, Advanced Placer Options, …`). `FileHeader` in ShortString form (§2.4); no `FileHeaderSix`, no
  `FileVersionInfo`. Files of this form have a Board `FILENAME` ending in `.$$$` (Altium's temporary save name) and
  storage timestamps. The `.$$$` name is not a property of the 5.0 save filter: Altium
  Designer 26 writes the target path.
* Storage names are the 6.0 names **without the `6` suffix**. The storage set grows in five generations (labels
  cumulative):

| Generation | Storages |
|---|---|
| A | `FileHeader`, `Board`, `Nets`, `Components`, `Classes`, `Polygons`, `Arcs`, `Pads`, `Vias`, `Tracks`, `Texts`, `Fills`, `Connections`, `Rules`, `Dimensions`, `Coordinates`, `FromTos`, `Violations`, the option storages |
| B | + `Pin Swap Options` |
| C | + `Regions`, `EmbeddedBoards` |
| D | + `ComponentBodies` |
| E | + `WideStrings`, `EmbeddedFonts`, `DifferentialPairs`; `Violations` mostly absent |

* No `ShapeBased*`, `Models` or `Textures` storage in any generation.
* Framings are those of 6.0: T for property storages (option storages have `Header` 0 in a few generation-E files), K for
  `Rules` and `Dimensions`, P for primitives, LB for `Connections`, F276 for `Violations` (§6.33.3), the
  `WideStrings6` layout for `WideStrings` and the `EmbeddedFonts6` layout for `EmbeddedFonts` (§6.21). In P5 files `Texts` holds the real texts (§6.18).
* Record lengths, generations A–D (all records): Tracks 36, Arcs 48, Fills 38, Vias 70, Pads blocks 1–3 one byte each
  and main block 106 with block 5 empty, Texts block 1 43 bytes plus the block-2 string, Connections 31, Violations 272.
  These are **prefixes of the 6.0 layouts**: a track ends just before the union index at 36, an arc before 48, a fill
  before 38, a via before 70 (§6.12–§6.15), a text after 6.0 offset 42 (§6.18.2). Board `VERSION=5.00`; Board keys are
  a subset of the A1 `Board6` keys.
* Generation E files use the record lengths of the release that saved them (tracks 41/45/49, arcs 52/56/60, fills
  46/50, vias 74–321, texts 226–252, pad main blocks 114–202, block 5 of 0/596/628/651/1 131, connections 43) and
  modern Board keys, with `VERSION` `5.00`, `5.01` or `5,01`. A P5 reader MUST therefore take every record length from
  its block prefix, exactly as for 6.0 files.
* Altium Designer 26 still writes this format: a generation-E storage set (`Board`, `Nets`, `Classes`,
  `Components`, `Polygons`, `Rules`, `Dimensions`, `Coordinates`, `Connections`, `FromTos`, `DifferentialPairs`,
  `Embeddeds`, `EmbeddedBoards`, `EmbeddedFonts`, `WideStrings`, the primitive storages, `Regions`,
  `ComponentBodies` and the three option storages), and **every stream except `Board/Data` byte-identical to the
  corresponding 6.0 stream** of the same save (current record lengths: track 49, arc 60, via ≥ 321, …); `Board`
  differs only in `FILENAME` and has `VERSION=5.01` and the V9 stack. The 5.0 save therefore drops embedded models,
  the shape-based outlines, unique ids, `FileVersionInfo` and every A2+ side table.
* P5 files come from old releases and from the "PCB 5.0 Binary File" save filter of later ones, and occasionally from
  CircuitMaker.
  NOTE: CircuitMaker and CircuitStudio 6.0 documents probably use GUID-named storages instead of the names in §2.3;
  they are out of scope.

### 2.9 Older binary formats

Protel "PCB 3.0 Binary File" and "PCB 4.0 Binary File" documents are not CFB files. They are out of scope; the
structure below is informative and applies to older PCB 3.0 files and to the PCB 3.0 and 4.0 files Altium Designer 26
writes:

* The file is one flat sequence of **sections**. Each section starts with a 256-byte name field: a ShortString (u8
  length + name) padded to 256 bytes with filler or stale memory (the first section is named `PCB 3.0 Binary File`).
* Then `u16 record_size` (the fixed record size of a binary section, 4 for text sections), `u32 count` (records in the
  section) and `u32 next` (absolute file offset of the next section; the sections form a chain).
* Binary sections hold `count` × `record_size` bytes: no type byte, no length prefix. Coordinates are i32 iu.
  Readers MUST take the size from the section header: it differs between writers (pads: 101 in older files, 106
  from 26).
* Text sections hold records `u16 0`, `u16 length`, `|KEY=VALUE…` with the same keys as later files.
* Section names are the later storage names: Board text, ECO, Output, Printer, Gerber, Advanced Placer and Design Rule
  Checker options, Classes, Nets, Components, Polygons, Dimensions, Coordinates, Connections, Rules, FromTos,
  Embeddeds, Arcs, Pads, Vias, Tracks, Texts, Fills, and (PCB 3.0 only) Violations.
* The board text carries `|KIND=Protel_Advanced_PCB|VERSION=3.00|` in both formats (also in 4.0 files).

| Section | PCB 4.0 (26) | PCB 3.0 (26) | PCB 3.0 (older files) |
|---|---|---|---|
| board text | 18 CR-separated lines, `LAYERV7_*` keys, no V8/V9 | one line, 30 keys | text |
| ECO / Output / Printer / Gerber / Advanced Placer options | empty records | full records | full records |
| Nets | text | binary 49 | binary 49 |
| Components / Polygons / Dimensions / Coordinates | 581 / 45 / 60 / 58 | 571 / 45 / 60 / 58 | 571 / 45 / 60 / 58 |
| Connections | 37 | 32 | 32 |
| Rules | text (u16 word + u16 length + text) | 0 records | 0 records |
| Arcs / Pads / Vias / Tracks / Texts / Fills | 49 / 131 / 81 / 41 / 302 / 41 | 44 / 106 / 33 / 38 / 297 / 36 | 44 / 101 / 33 / 38 / 297 / 36 |
| Violations | — | 272 × 0 | 272 × 0 |

* Neither format has a section for regions, component bodies, wide strings, fonts or models, and PCB 3.0 drops all
  design rules; Altium Designer 26 warns before saving PCB 3.0 that mechanical layers above its range "can not be
  saved in Version 3 format".
* Record sketch (tracks, fills and vias written by Altium Designer 26): the 3.0 record starts with `00 00`, the layer
  byte, a flag byte (1), the net u16 and 8 × `FF` (polygon, component, 0xFFFFFFFF), then the same i32 geometry as the
  6.0 record from offset 13; the 4.0 record inserts 5 bytes `01 00 00 00 00` after the net. The PCB 3.0 via has layer
  byte 0x22 where 4.0 and 6.0 have 0x4A (multi-layer). The PCB 3.0 layer numbering is not specified.

### 2.10 Files not written by Altium Designer

Files produced by other tools occur in practice; their deviations do not describe the format Altium Designer writes.
Recognisable fingerprints:

| Fingerprint | Typical origin |
|---|---|
| Directory entries in alphabetical order, all timestamps zero, all FAT sectors first (Altium Designer 26 loads such files, but re-saves them in its own order) | some third-party writers |
| Directory order `FileHeader, FileHeaderSix, Board6, Nets6, …` (FileHeader first), empty Board6 `FILENAME` | some third-party writers, board templates |
| Directory order `Arcs6, Nets6, Pads6, Vias6, Board6, Fills6, Models, Rules6, …` | other generators |
| No `FileHeaderSix`/`FileVersionInfo`, only 3–5 storages, no timestamps | reduced sample files of importers |
| Altium-like directory order but all timestamps zero | unknown tool |
| ASCII file whose first line is `\|RECORD=Board\|KIND=Protel_Advanced_PCB\|VERSION=5.00\|LAYER=UNKNOWN\|KIND=0\|…` (`KIND` twice), outline as `KINDn/VXn/…`, coordinates offset by 1000 or 2750 mil, empty `SOURCEDESIGNATOR=` | an online EDA's export function |
| Board6 keys sorted alphabetically inside each line; repeated `LAYER<n>…` tables; placeholder GUIDs such as `{11111111-2222-4333-8444-555555555555}` | synthetic files |
| Altium's container and directory, but several record-level rules broken at once (see below) | files saved by Altium and then modified by other software |

**Modified files.** A file can carry Altium's container, timestamps and storage set and still have been
rewritten by other software after Altium saved it. Such files break many otherwise universal rules at once, for example:
`Texts` with `Header` 0 and no records; a `Texts6` block-1 length outside the era set (137); `widestring_index`
0xFFFFFFFF on real texts; option storages with `Header` 0 in an A4 file; track byte 40 = 1; arcs of 57 bytes; pad V7
field 0x0100FFFF on top-layer or multi-layer pads; plain and shape-based region storages of different length; pour
pieces with a header net; components without a comment text; free tracks and arcs with subpoly 0xFFFF; texts with
font id 0. A file that fails several of these checks SHOULD be treated as not written by Altium. Readers SHOULD still
load such files.

**Imported designs** (boards imported from other EDA formats and saved by Altium) are Altium-written, but they
produce most of the rare region, board-outline and cut-out exceptions noted in §6; this document describes such values as
occurring "in imported designs".

Readers MUST accept any valid CFB directory order, zero timestamps and missing optional storages, and SHOULD treat a
missing `FileHeaderSix` or `FileVersionInfo` as "old or foreign writer". (Altium Designer 26 itself refuses a 6.0 file
without `FileHeaderSix` and accepts one without `FileVersionInfo`.)

Altium Designer 26 can refuse such a file on load ("exception … whilst loading section Board6 — Catastrophic
failure", for example on 137-byte texts).

---

## 3. Record framing

### 3.1 The `Header` stream

`X/Header` is a 4-byte u32. For most storages it equals the number of records in `X/Data`; the exceptions are listed
in §3.6. Readers SHOULD parse `Data` until it is consumed and use `Header` only as a hint (and report a mismatch);
writers MUST write the value Altium Designer writes (§3.6).

Altium Designer 26 itself honours `Header`: a record storage whose `Header` is 0 is read as **empty**, without
any message, even when `Data` holds valid records. A file with every `Header` set to 0 loads as a board with no
primitives, dimensions, models or wide strings, the 14 built-in classes and the default rule set; only `Board6` and the
three option storages, which are read regardless of `Header`, keep their content. With a non-zero `Header` Altium
reads the first min(`Header`, records present) records and re-saves that many, without a message. So a
writer MUST write the record count wherever §3.6 does not say otherwise.

### 3.2 Family T: text property records

```
record  := [u32 LE length][length bytes payload]
payload := '|' KEY '=' VALUE ( '|' KEY '=' VALUE )* NUL
Data    := record*        (no count, no padding, no terminator)
```

* `length` counts the payload **including** its single trailing NUL (0x00). No other NUL occurs inside a payload,
  with rare exceptions (a few `Rules6` records hold a 0x00 byte inside a double-byte-code-page comment); readers MUST
  split by the length.
* Fields are separated by `|`; each field is split at its **first** `=`. There is no escape for `|` inside a value:
  a value that contained `|` is cut, and its tail appears as a stray key (e.g. `MF: ABC123` in a component
  record). Readers SHOULD ignore keys they do not know. Altium Designer 26 writes `|`, `=` and quotes inside
  rule names, scope expressions and comments raw, without escaping (`NAME=Regel_©|1`, `COMMENT=x|y=z 'q' "d"`), and
  its own `UNICODE__` twin of such a value stops at the first `|`. Writers SHOULD NOT put `|` in values.
* The payload normally starts with `|`. Exceptions: `Models` records in the `EMBED`-first key order (§6.9.1), some
  `Polygons6`, `SharedUnion` and `Rules6` records, and the property text embedded in region-like primitives
  (§6.22). Readers MUST accept a payload without a leading `|`.
* A record may lack its trailing NUL and end inside a field when it was written with the length bug of §4.9. The
  stream stays consistent: the next record starts at `4 + length`. Readers MUST split records by the length, never by
  NUL, strip one trailing NUL if present, and drop a trailing partial field.
* Keys are upper-case ASCII in every era (no mixed-case style as in `.SchDoc`). One exception: some old rule
  records write `Scope1Expression`/`Scope2Expression`. Readers MUST compare keys case-insensitively.
* Duplicate keys are normal in: Board6 (one record made of many lines, §6.1.1), SmartUnions (`X1`, `Y1` twice; an
  embedded sub-object), violation records (`P1.X`…), records with `UNICODE=EXISTS` (written first and last, §4.7),
  ComponentBodies (`ARCRESOLUTION` twice; rare, A6). Readers MUST keep duplicates in order, or keep the first or the last
  occurrence where the key's meaning is the same (§6 states where it is not).

### 3.3 Family K: kind-prefixed text records (`Rules6`, `Dimensions6`)

| Offset | Size | Type | Field | Meaning |
|---|---|---|---|---|
| 0 | 2 | u16 | kind | `Rules6`, `NewRules6`: the rule kind as a `TRuleKind` number (A.10), equal to the `RULEKIND` name; `Dimensions6`: the dimension kind (`TDimensionKind`, A.11), equal to the `DIMENSIONKIND` key |
| 2 | 4 | u32 | length | length of the text including its NUL |
| 6 | length | text | payload | as in §3.2 |

No binary data follows the text. Records follow each other without padding. `Header` = record count.

When the kind word and the text disagree:

* `Dimensions6`: the u16 kind decides the object; `DIMENSIONKIND` is ignored and rewritten from the u16 (a linear
  dimension with u16 3 loads as radial; one with `DIMENSIONKIND=3` and u16 1 loads as linear).
* `Rules6`: both are used, and any mismatch is destructive. u16 0 (Clearance) with `RULEKIND=Width` gives a rule that
  is written back as u16 2 `Width` but with the parameters of a Clearance rule; u16 2 with `RULEKIND=Clearance` makes
  Altium drop the whole document content after `Board6` without any message (no primitives, the default rule set).

Writers MUST write the kind word and the kind key consistently.

### 3.4 Family P: primitive records

```
record := [u8 object type] block{n}      n = block count of the object type
block  := [u32 LE length][length bytes]
```

| Object type byte | Object | Blocks | Storages |
|---|---|---|---|
| 1 | arc | 1 | `Arcs6` |
| 2 | pad | 6 | `Pads6` |
| 3 | via | 1 | `Vias6` |
| 4 | track | 1 | `Tracks6` |
| 5 | text | 2 | `Texts6`, `Texts` |
| 6 | fill | 1 | `Fills6` |
| 11 | region | 1 | `Regions6`, `ShapeBasedRegions6`, `BoardRegions` |
| 12 | component body | 1 | `ComponentBodies6`, `ShapeBasedComponentBodies6` |

* The object type byte equals the `TObjectId` value of the object (A.9).
* Block lengths depend on the writer's era and, for pads and vias, on the record (§6). Readers MUST take the length
  from the block prefix and decode only the fields that fit; extra trailing bytes MUST be ignored. Altium Designer 26
  accepts older (shorter) record lengths and upgrades them on save by appending the new fields, keeping the old bytes
  as a prefix (§8.4); it accepts trailing bytes after region data and drops them (§6.22.1).
* `Header` = record count.

### 3.5 Binary families

| Family | Layout of `Data` | Header | Storages |
|---|---|---|---|
| LB | repeated `[u32 length][binary block]` (no type byte) | records | `Connections6` |
| W | repeated `[u32 index][u32 nbytes][UTF-16LE text incl. NUL]`, index 0, 1, 2 … in stream order; an empty string is `nbytes` = 2 **with no data bytes** | entries | `WideStrings6` |
| UN | `u32 count`, then count × `[u32 union index][u32 nbytes][UTF-16LE incl. NUL]` | 1 if `Data` non-empty, else 0 | `UnionNames` |
| PVL | one T record (`\|PADVIALIBRARY.LIBRARYID=…`), then entries `[u8 tag][u32 length][text]` | entries after the first record | `PadViaLibrary`, `PadViaLibraryCache` |
| EF | per font: 3 × `ws` (length 2 = empty, no bytes follow), exactly 3 flag bytes, `u32 zlen`, zlib stream | fonts | `EmbeddedFonts6` |
| F24 | 24-byte entries `[u32 code][u32 record index][GUID]` (§6.38) | entries | `PrimitiveGuids` |
| F10 | 10-byte entries `[u8 0][u32 primitive index][u8 object type][u32 template index]` | entries | `PadViaCacheLibraryLinksSection` |
| F276 | repeated `[u32 272][272-byte block]` | entries (records) | `Violations6` (A1), `Violations` (P5) |
| IDT | repeated `[u32 id][u32 length][text]` | entries | `UnionFeatures` |
| ONE | a single record: `[u32 nbytes][UTF-16LE base64]` (`ConstraintManager`); `[u32 8]["1.0" UTF-16 + NUL][u32][u32 count][count × (u32, u32)]` (`LayerKindMapping`) | 1 | as named |
| DM | `[i32 −1][u32 n]`, n groups (text record + two index lists), sub-lists (§6.39) | 1 | `DrillManager` |
| LG | `Data`: per glyph group `u32 nglyphs`, glyphs, `u32 m`, m text indices; third stream `PrimIndexes` (§6.40) | groups | `LettersGeometry` |
| VI | prototype via records, each followed by its instances; `u32 0` at the end (§6.41) | prototypes | `ViaInstancing` |
| RH | `u32 n`, n × (region index, holes as 37-byte segment lists), `u32 0` (§6.42) | entries | `RegionHoles` |
| RAD | repeated `[u32 rule index][u32 nbytes][UTF-16LE base64 of zlib text]` (§6.43) | records | `RuleAdditionalData` |
| CH | `u32 1`, `u32 n`, n × `[u32 nbytes][UTF-16LE JSON + NUL][u32 id]` (§6.44.1) | 0 | `CounterHolesSection` |
| CHP | `u32 1`, `u32 n`, n × `[u32 pad index][u32 k][k × u32 id]` (§6.44.2) | 0 | the storage with an empty name |

### 3.6 `Header` values that are not the record count

| Storage | `Header` holds |
|---|---|
| `Advanced Placer Options6`, `Design Rule Checker Options6`, `Pin Swap Options6` | 1 in eras A1–A5; **0 in A6** although the single record is present. Altium Designer 26 writes 0 and reads the record with either value |
| `Board6` | 1; read regardless of the value |
| `PrimitiveParameters` | number of group-head records (§6.29), not of all records |
| `UnionNames` | 1 when `Data` is non-empty (the list is one record), else 0 |
| `PadViaLibrary`, `PadViaLibraryCache` | number of tagged template entries after the library record (usually 0) |
| `Texts` | 3 (written by Altium Designer 26 in every file; not needed on load) |
| `SimbeorCacheSection`, `SimberianCacheSection` | 0 although `Data` holds one record |
| `SharedUnion` | number of owner records (records with `OBJECTID=Pad`); the hidden-primitive records that follow an owner are not counted (§6.17.3) |
| `FileVersionInfo` | 1 (0 when empty) |
| `ConstraintManager`, `LayerKindMapping`, `DrillManager` | 1 |
| `LettersGeometry` | number of glyph groups (§6.40) |
| `ViaInstancing` | number of prototype vias (§6.41) |
| `RegionHoles` | number of entries (= regions with holes, §6.42) |
| `CounterHolesSection` and the storage with an empty name | 0; the entry count is inside `Data` (§6.44) |
| `T<Kind>Violation` | record count (rarely 1 with no record, a stale count) |

---

## 4. Value encoding

### 4.1 Binary scalars

Little-endian throughout. Coordinates and sizes are `i32` iu. Angles are `f64` degrees. Indices are `u16` (0xFFFF =
none) in primitive headers and `u32` elsewhere. GUIDs in binary blocks are 16 bytes in Windows order (u32, u16, u16,
8 bytes); in text they are written upper-case, with braces in some keys (`ID`, `LAYERSTACKID`) and without in others
(`VAULTGUID`, `AUTHORID`) — §6 states which.

### 4.2 Coordinates and lengths

| Form | Encoding | Where |
|---|---|---|
| binary coordinate | `i32` iu (1/10 000 mil) | every primitive |
| binary vertex | `f64` iu (may be fractional) | flattened region/body outlines (§6.22) |
| text length | decimal with up to 4 decimals and the suffix `mil`, no trailing zeros: `10mil`, `3.937mil`, `-393.7008mil`, `26739.9995mil` | positions, widths, sizes, expansions in all property records |
| raw text coordinate | integer iu without unit | `Models` `DZ`, `CustomMaskShapes` sizes, `SmartUnions` sizes, Rules6 `OBJECTCLEARANCES` cells and `SMDToCorner`/`SMDToPlane` `DISTANCE`, BoardRegions bending lines, Nets6 cached lengths |
| grid value | iu as `%.6f` float without unit: `SNAPGRIDSIZE=50000.000000` (= 5 mil) | Board6 grids, viewport |

* Lengths in text are always written in mil, whatever the board's display unit (a 0.2 mm clearance on a metric
  board is written `GAP=7.874mil`). Altium Designer 26 reads `mm` lengths in rule records (`GAP=0.2mm`, re-saved as
  `7.874mil`). Readers SHOULD accept `mm` and `in` suffixes.
* Coordinates are absolute; the Y axis points up (§7.1). NOTE: The board origin (`ORIGINX`/`ORIGINY`, §6.1.3)
  probably affects display only.
* NOTE: The design space is probably 0 … 999 990 000 iu (99 999 mil) on both axes.

### 4.3 Angles and floating-point text

| Form | Example | Where |
|---|---|---|
| binary `f64` degrees | | arcs, pads, texts, fills, region arcs |
| Delphi float: leading space, 15 significant digits, `E`, sign, 4-digit exponent | ` 9.00000000000000E+0001` | Components6 `ROTATION`, outline `SA`/`EA` (§7.3), rule angles, dimension angles, body texture rotation |
| fixed decimal | `90.000`, `0.500`, `250000000000.000000`, `80.000` | Models rotations, opacities, percentages, impedances, area thresholds |
| Delphi shortest float | `-9E1`, `1.8E2`, `-2.5E1` | bending-line angles (§6.24) |
| engineering string: leading space + mantissa + SI suffix | ` 750.0m`, ` 0.000`, ` 10.00n` | signal-integrity rule values |

* Angles are normally in [0, 360]; the value 360 occurs and is equivalent to 0 for rotations. An arc from 0
  to 360 is a full circle (§7.2). Altium Designer 26 stores arc angles as given (start 270, end 45 stays 270/45;
  a full circle 0/360) and rewrites a text rotation of 360 as 0 on save.
* Rotations are signed doubles: negative pad and text rotations occur (−4.5, −30, −45, −90; rare), and
  board-outline arc angles far above 360 occur rarely. Readers MUST normalise
  rotations and arc angles modulo 360; writers SHOULD write values in [0, 360).
* Board6 `VERSION` is the only value written with the locale's decimal separator (`5.01`, `5,01`, `5/01`;
  besides `5.00`). Readers MUST accept any separator there.

### 4.4 Booleans, integers, enumerations

* Booleans in text: `TRUE` / `FALSE` (both written; not omitted). Readers SHOULD also accept `T`.
* Booleans in binary: `u8` 0/1. Other non-zero values occur rarely (e.g. pad `plated` = 116);
  readers MUST treat any non-zero value as true.
* Integers: decimal ASCII, optional `-`.
* Enumerations in text are written either as the ordinal (`KIND=0`, `DIELTYPE=3`) or as a name (`HATCHSTYLE=Solid`,
  `CONNECTSTYLE=Relief`, `TEXTPOSITION=Auto`); §6 gives the form per key. Names are not always the API enumeration names
  (Appendix A lists both where they differ).

### 4.5 Text bytes and code page

* Property text, Pascal strings and the ANSI copy of texts (§6.18) are 8-bit text in the **ANSI code page of the
  saving system**: cp1252 on Western systems; GBK (cp936) and others occur. There is no code-page marker in the file.
  Altium Designer 26 makes the 8-bit form by a best-fit conversion of the UTF-16 value: on a cp1252 machine
  Ω → `O`, Cyrillic and CJK characters → `?`, and one `?` per surrogate of a non-BMP character (the conversion on other code pages is not specified, §10). Readers SHOULD decode with cp1252 unless configured otherwise and fall back gracefully; they SHOULD prefer a
  UNICODE twin (§4.7) or a UTF-16 form (§4.11) where one exists.
* Altium Designer 26 reads 8-bit text with the ANSI code page of the *loading* machine and keeps the bytes unchanged:
  GBK or cp1251 text re-saved on a cp1252 machine keeps its bytes, and its regenerated `UNICODE__` twins hold the
  cp1252 reading (mojibake). A file therefore depends on the code page of the machine that opens
  it unless every value is ASCII.
* There are no `%UTF8%` keys (the `.SchDoc` mechanism is absent).
* Byte 0xFF in a dimension's 8-bit `TEXTPREFIX`/`TEXTSUFFIX` (and their twins) stands for a space: Altium Designer 26
  writes every space there as 0xFF (`mm ` → `mm\xFF`, `R ` → `R\xFF`), while the `…UNIV` forms keep 32 (§6.7.6).
  Elsewhere 0xFF does not stand for a space.

### 4.6 Value omission and defaults

Unlike `.SchDoc`, property records write most keys even when they hold a default value (`FALSE`, `0`, `0mil`).
Keys absent from a record are either era-dependent (not yet introduced) or optional groups; §6 marks them. Readers
MUST supply era defaults for missing keys (§9). Altium Designer 26 adds the keys of its own era with explicit default
values when it re-saves an old record (e.g. `KEEPOUT`, `UNIQUEID`, `JUMPERSVISIBLE`) and drops keys it no longer uses
(§8.4).

### 4.7 UNICODE twins (A5, A6)

A property record that holds a value with characters outside ASCII:

* starts **and** ends with the key `UNICODE=EXISTS`;
* keeps the ANSI rendering of the value under its key K (characters that do not fit become best-fit or `?`);
* adds `UNICODE__K=<comma-separated decimal UTF-16 code units>` next to it.

Example: `|UNICODE=EXISTS|NAME=Tolerance|VALUE=\xB120%|ISIMPORTED=TRUE|UNICODE__VALUE=177,50,48,37|UNICODE=EXISTS`.

Keys that have twins: `VALUE`, `NAME` (PrimitiveParameters, Nets6, Rules6); `SOURCEDESCRIPTION`, `SOURCELIBREFERENCE`,
`FOOTPRINTDESCRIPTION`, `PATTERN`, `SOURCECOMPONENTLIBRARY`, `SOURCEFOOTPRINTLIBRARY`, `SOURCECOMPLIBRARYIDENTIFIER`
(Components6); `TEXTPREFIX`, `TEXTSUFFIX`, `TEXTFORMAT` (Dimensions6); `DATE`, `TIME`, `FILENAME`,
`2DCONFIGFULLFILENAME` (Board6); `AUTHORTITLE` (WaivedViolations); `REPORTFILENAME`; `SCOPE1EXPRESSION` (Rules6);
`M<n>` (Classes6). The values are UTF-16 code units, like every Unicode list form of the format (`…UNIV`, polygon
`NAME`, ASCII `WIDESTRING`), where a non-BMP character is two surrogates (also in a net-name twin: `55357,56832`
for U+1F600, read as one character).

Altium Designer 26 behaviour:

* When it writes a twin depends on the record kind. Nets, classes, component strings and dimensions get a twin (and
  the two markers) only when the 8-bit form holds a byte above 127, including the 0xFF space of dimension prefixes
  and suffixes; a value whose best fit is pure ASCII gets none (a dimension suffix `Э` is written `TEXTSUFFIX=?`
  with no twin, its text survives only in `TEXTSUFFIXUNIV`). Rules write `UNICODE__NAME` whenever the name has a
  non-ASCII character, even when the 8-bit form is pure ASCII (`Э3` → `NAME=?3`, `UNICODE__NAME=1069,51`). Pad
  designators have no twin at all (§6.16.1).
* For a value entered as Unicode (through the UI or API) the twin holds the full UTF-16 text (`Ω°中-NET` →
  `NAME=O°?-NET`, `UNICODE__NAME=937,176,20013,45,78,69,84`). For a value loaded as 8-bit text the regenerated twin
  is the machine code page's reading of the 8-bit bytes.
* On load the twin is used **when the `UNICODE=EXISTS` marker is present and the twin's length in UTF-16 code units
  equals the length of the 8-bit value**; Altium does not compare the content:
  * without the marker the twin is not read at all;
  * a twin of another length is ignored and the 8-bit value wins (net `PLAIN-NET` with twin `Ω°中-NET` loads as
    `PLAIN-NET`; rule `?3` with twin `Twin_中` loads as `?3`; net `O°-NET`, one character short, loads as
    `O°-NET`); on the next save the twin is dropped, or rebuilt from the 8-bit value when that has a byte above 127;
  * a twin of the same length is used whatever the 8-bit content: `?°?-NET`, `X°?-NET`, `O°?-NEX` and `o°?-net`
    with twin `Ω°中-NET` all load as `Ω°中-NET`, and `??O-NET` with twin `😀Ω-NET` (7 units, the surrogate pair
    counting two) loads as `😀Ω-NET`. On save Altium writes a fresh best-fit 8-bit value from the loaded string.
  Whether the length is counted in bytes or characters on a double-byte code page is not specified (§10).
* Dimension prefixes and suffixes are the exception: there only the `…UNIV` key is read (§6.7.6).

Readers SHOULD use `UNICODE__K` when the record has the `UNICODE=EXISTS` marker and the twin's length in UTF-16 code
units equals the length of K, and K otherwise, as Altium does. For dimension prefixes and suffixes readers SHOULD
prefer the `…UNIV` lists, which Altium always writes. Writers SHOULD write ASCII values, or: the 8-bit value as the
best-fit ANSI conversion of the full string (on a single-byte code page as many bytes as the twin has UTF-16 units,
one `?` per surrogate), then the twin with the full UTF-16 text, with `UNICODE=EXISTS` as the first and the last
key. A twin whose length differs from its 8-bit value is thrown away by Altium.

### 4.8 Character-code lists

Some values are written as comma-separated decimal character codes instead of text:

| Value | Where |
|---|---|
| all values except `COUNT`/`ISDYNAMICn` | `FileVersionInfo` (§2.6) |
| `NAME` | `Polygons6` (in nearly all files; plain text in a few, §6.5) |
| `IDENTIFIER`, `TEXTURE` | component bodies (§6.23) |
| `TEXTPREFIXUNIV`, `TEXTSUFFIXUNIV` | `Dimensions6` (§6.7) |
| `HEALTHCHECKSTORAGE` | `Board6` |
| `UNICODE__K` | twins (§4.7) |

A value matching `^\d+(,\d+)*$` in these keys MUST be decoded as UTF-16 code units. For `Polygons6` `NAME` the form is
ambiguous for names that are digit lists. Altium Designer 26 writes the list form even for plain ASCII names
(`GND_POUR` → `71,78,68,95,80,79,85,82`) and reads a plain-text name, re-saving it as a list. Writers MUST
write the list form.

### 4.9 The record-length bug on double-byte code pages

In some files of eras A2, A4 and A5 saved on systems with a double-byte ANSI code page (GBK, Shift-JIS), the record
length of every **text** record that contains double-byte characters was computed as the number of *characters*, not
bytes. The stored record is therefore short by the number of double-byte characters: it loses its trailing NUL and
the last few characters (e.g. `…|SPLITLINECOUN`, `…|ISIMPORTED=TRU`, `…|NEARDISTANCE=1000mi`). The length prefix
matches the bytes actually written, so the framing stays intact.

* Occurs in Board6, Components6, Classes6, PrimitiveParameters, Models, Design Rule Checker Options6, BoardRegions
  property texts; never in A1, A3 or A6 files.
* Readers MUST accept a record that ends without NUL inside a key or value, and drop the partial last field.
* Writers MUST compute every length in bytes.
* Altium Designer 26 does the same: it loads such records, drops the partial field, and writes every record
  NUL-terminated with the correct length, re-adding the keys that followed with default values. A truncated key name
  (`…|SPLITLINECOU`) is ignored and its default written; a truncated value of a present key (`JUMPERSVISIBLE=TR`) does
  not become TRUE (it is written `FALSE`).

### 4.10 Key order

Altium Designer writes keys in a fixed order per record type (given in §6 where known). Readers MUST NOT depend on
the order, except for Board6 line structure (§6.1.1) and the grouped records of PrimitiveParameters (§6.29). Writers
SHOULD reproduce the order. Altium Designer 26 keeps the key order of a record when it re-saves it (except in `Board6`
of some old files); whether the order matters on load is not specified (§10).

### 4.11 Strings in binary blocks

| Form | Encoding | Where |
|---|---|---|
| Pascal string (`ps`) | u8 n + n bytes, ANSI, no NUL | pad designator and pad blocks 1–3 (§6.16), text ANSI copy (§6.18), `FileHeader`/`FileHeaderSix` |
| fixed UTF-16 field | 64 bytes UTF-16LE, NUL-terminated (at most 31 characters); bytes after the NUL are **stale memory**, not zeros | text font names (§6.18) |
| length-prefixed UTF-16 (`ws`) | u32 byte length (including a 2-byte NUL; always even) + UTF-16LE; **an empty string is written as length 2 with no data bytes**; readers MUST treat any length < 3 as empty with no bytes following | `WideStrings6`, `EmbeddedFonts6`, `UnionNames`, `ConstraintManager`, `CounterHolesSection` |

Writers MAY zero the stale bytes of fixed fields. NOTE: Altium Designer probably ignores them.

### 4.12 Colours

Colours are decimal integers in Windows COLORREF (`0x00BBGGRR`, low byte red) order (`R + 256·G + 65536·B`), e.g. Nets6 `COLOR`,
body `BODYCOLOR3D`, Board6 grid colours. Readers mask with 0xFFFFFF.

### 4.13 Special strings

A text whose string starts with `.` is a **special string** (`.Designator`, `.Comment`, `.Layer_Name`, `.Print_Date`,
`.Pcb_File_Name_No_Path`, `.Pad_Count`, `.VariantName`, project parameters such as `.ProjectRevision` …); several may
be embedded in apostrophes (`Export: '.Print_Date' '.Print_Time'`). The stored string is the unconverted form; nothing
in the record marks it as special; Altium Designer converts it for display. Matching is case-insensitive in use
(`.designator` occurs).


---

## 5. Document model

### 5.1 Identity by position

An object is identified by its storage and its record index (§1.2). Every binary cross-reference to another storage
uses the record index of the target; no inline unique id is used for references between storages. Consequences:

* Writers MUST keep the record order of every storage consistent with all references to it (§5.2). Removing,
  inserting or reordering records of a storage requires rewriting every reference to that storage.
* Paired storages (`Regions6`/`ShapeBasedRegions6`, `ComponentBodies6`/`ShapeBasedComponentBodies6`) MUST have the
  same record count and order: record *i* of one is the same object as record *i* of the other (§6.22).
* Record order carries no meaning beyond the index links: Altium Designer 26 reorders tracks, arcs, fills and
  texts in blocks on save (free primitives move, polygon child groups swap) and renumbers every reference to them
  (violation `PRIM<n>INDEX`, `CustomShapes` `PRIMITIVEINDEX`, dimension `REFERENCE<i>PRIM`, the text widestring
  index); it does not reorder vias, and writes pads grouped by layer (top, bottom, multi-layer), keeping their order
  within a layer, so pads not already grouped this way move (§6.16). New objects are not stored in
  creation order either (mostly the newest first; new rules and classes are inserted at record 0).
* Tables are not derived from the copper: nets without primitives and polygons without primitives exist.

### 5.2 Cross-references

| From | Field | To | Form |
|---|---|---|---|
| every primitive (common header) | net (u16 at 3) | `Nets6` | index, 0xFFFF none; **always 0xFFFF on polygon children** (pour pieces, hatch and outline tracks/arcs), whose net is the polygon's `NET` (§7.6) |
| every primitive | polygon (u16 at 5) | `Polygons6` | index, 0xFFFF none, 0xFFFE plane outline (§5.4) |
| every primitive | component (u16 at 7) | `Components6` | index, 0xFFFF free |
| tracks, texts (common header) | u16 at 9 | `Coordinates6` | 0-based index of the owning coordinate, 0xFFFF none; small values 0–4 in a few files (panel and embedded-board designs) |
| tracks, texts (common header) | u16 at 11 | `Dimensions6` | index of the owning kind-8 dimension, 0xFFFF none (§6.7.5) |
| tracks, arcs, fills, vias, pads, texts | union u32 | `UnionNames` / `SmartUnions` | union index, 0 none (§5.5) |
| texts | WideStrings index (u32 at 115) | `WideStrings6` | entry index |
| regions | `PADINDEX` key | `Pads6` | **one-based** index |
| `Polygons6` | `NET` | `Nets6` | index, −1 none |
| `PrimitiveParameters` group head | `ID=Component#<n>`, `PRIMITIVEID` | `Components6` | index; `UNIQUEID` of that component |
| side tables (`UniqueIDPrimitiveInformation`, `ExtendedPrimitiveInformation`, `CustomShapes`, `CustomMaskShapes`, `CornerRadiusChamfer`, `CustomReliefs`, `SharedUnion`, `PadViaLibraryLinks`, `ViaStructures`) | `PRIMITIVEINDEX` + `PRIMITIVEOBJECTID`/`OBJECTID` | the named primitive storage | 0-based index |
| `SharedUnion` | `REF<i>INDEX` + `REF<i>OBJID` | `Arcs6`/`Fills6`/`Regions6`/`Tracks6` | 0-based index |
| `LettersGeometry` | text indices; `PrimIndexes` (13, index) pairs | `Texts6`; `Dimensions6` | 0-based index |
| `ViaInstancing` | instance via index | `Vias6` | 0-based index; every via exactly once |
| `RegionHoles` | region index | `Regions6` | 0-based index |
| `RuleAdditionalData` | rule index | `Rules6` | 0-based index |
| storage with an empty name | pad index; counterhole ids | `Pads6`; `CounterHolesSection` ids | 0-based index; id |
| `PadViaCacheLibraryLinksSection` | primitive index + object type; template index | `Pads6`/`Vias6`; `PadViaLibraryCache` template records | 0-based indices |
| `DrillManager` groups | pad and via index lists | `Pads6`, `Vias6` | 0-based index |
| `Violations6` | (`TObjectId`, index) pairs; rule index | storage of that object type; `Rules6` | 0-based index |
| `UnionFeatures` | union id | `UnionNames` | union index |
| violation records | `RULEINDEX` | `Rules6` | 0-based index |
| violation records | `PRIM<n>ID` + `PRIM<n>INDEX` | storage named by the object word (§6.33) | 0-based index |
| `WaivedViolations` | `RULEINDEX`, `PRIM<n>KIND` + `PRIM<n>INDEX` | as violations | 0-based index |
| `Dimensions6` | `REFERENCE<i>PRIM` + `REFERENCE<i>OBJECTID` | primitive storage by object id | 0-based index, −1 none |
| `Dimensions6` | `VINDEXFORSAVE` | itself | equals the record index |
| component bodies | `MODELID` (+ rotation, `DZ`, checksum) | `Models` record with the same `ID` and orientation | GUID tuple (§6.9.4); the body's `MODEL.CHECKSUM` MUST equal the checksum of the embedded data (§6.9.3) |
| `Models` record *i* | — | stream `Models/<i>` | position |
| `Textures` record *i* | — | stream `Textures/<i>` | position |
| vias, pads | template GUID, library GUID | `PadViaLibrary*` `TEMPLATE.TEMPLATEID`, `PADVIALIBRARY.LIBRARYID` | GUID; the library GUID of new pads is the `PadViaLibraryCache` `LIBRARYID` |
| `PrimitiveGuids` entry | code + record index | the storage named by the code's high byte (§6.38) | 0-based index |
| `PadViaLibraryLinks` | `TEMPLATELINK.TEMPLATEID` | `PadViaLibrary` templates | GUID |
| BoardRegions | `LAYERSTACKID` | a Board6 substack id | GUID |
| Classes6, SignalClasses | `M<n>` | nets, components, layers, polygons, … | **name** (may be stale) |
| DifferentialPairs6 | `POSITIVENETNAME`, `NEGATIVENETNAME` | `Nets6` | name |
| FromTos6 | `NET`; `FROM`, `TO` | `Nets6`; pads | name; `<designator>-<pin>` |
| rules | scope expressions | any object | query text (§6.6.5) |
| Board6 | `PLANE<n>NETNAME` | `Nets6` | name |
| `UniqueIDPrimitiveInformation` | `UNIQUEID` | (the pad itself) | 8 letters |
| ConstraintManager XML | `Id` of advanced rule items | `Rules6` | rule `UNIQUEID` |

* Name references are not maintained: class members, from-to nets and differential-pair entries naming nets that no
  longer exist occur. Readers MUST NOT assume name references resolve.
* Index references are always in range in Altium-written files, with these
  exceptions: violation records of kind `TModifiedPolygonViolation` may refer to a polygon that no longer exists;
  rarely, a stale `PrimitiveParameters` block has `ID=Component#<n>` values that exceed the component count; template and library GUIDs may be missing from `PadViaLibrary*` (§6.27).
* Union indices need not resolve: a small share of union indices have no `UnionNames` entry, and some files
  with unions have no `UnionNames` storage at all (§5.5).

### 5.3 Ownership

| Owner | Children | Link |
|---|---|---|
| component (`Components6`) | its pads, tracks, arcs, fills, texts (designator and comment included), regions, bodies, vias | component u16 in the child's header; every component owns at least one primitive |
| polygon (`Polygons6`) | pour pieces (regions) of a solid pour; tracks and arcs of a hatched pour or outline | polygon u16 in the child's header (§7.6); the child's own net field is 0xFFFF |
| dimension (`Dimensions6`, kind 8 only) | its tracks and text | u16 at header offset 11 (§6.7.5) |
| coordinate (`Coordinates6`) | its text and, in some files, tracks (a coordinate made by Altium Designer 26 stores no track; the role of such tracks is not specified) | u16 at header offset 9 |
| pad with custom shape | regions drawing its copper | region `PADINDEX` (one-based) (§6.17) |
| pad with custom mask/paste or attached primitives | arcs, fills, regions, tracks drawing the openings or extending the copper, plus hidden primitives stored inside `SharedUnion` | `SharedUnion` (§6.17.3) |
| union | any primitives and objects | union index (§5.5) |

A component's designator and comment are ordinary `Texts6` records owned by the component, flagged at text offsets 41
and 40 (§6.18.4). There is no component-relative coordinate system: children are stored at absolute positions with
absolute rotations (§7.11).

### 5.4 Polygon index 0xFFFE

The polygon field value 0xFFFE occurs only on tracks and arcs on internal-plane layers (V6 39–54) with no net and no
component. Their track width equals twice the Board6 `PLANE<n>PULLBACK` of that plane in nearly all cases, so they
are the drawn outline/pull-back boundary of the plane. Split lines do not
use it: they stay free tracks (0xFFFF) on the plane layer. Fills, vias, pads and regions never use 0xFFFE. Readers MUST
NOT treat 0xFFFE as a polygon index. Tracks drawn on a plane layer are ordinary tracks with polygon 0xFFFF and
the plane's V7 id; adding planes to a board creates no 0xFFFE primitive before the save, only the next load does.

### 5.5 Unions

* Every object record and most primitives carry a union index: text key `UNIONINDEX` (property records, region-like
  primitives), u32 in binary primitives (tracks 36, arcs 48, fills 38, vias 70, pads 106, texts 119). 0 = no union.
* Union names are in `UnionNames` (§6.26); unions with behaviour (drill tables, via stitching, length tunings, …)
  have a `SmartUnions` record of the same index. Ordinary unions ("Unions *n*") have only a name.
* Indices with high bits set (0x10xxxx via stitching, 0x20xxxx via shielding) occur; they need not have a
  `UnionNames` entry. The high word follows the `SmartUnions` `UNIONTYPE`: 0x10 for type 2, 0x20 for type 6, 0 for
  all other types (§6.26.2). Track union fields with high
  word 0x0010 occur too (rarely), so the field is a full u32 in every primitive.
* Union indices in general may be dangling (no `UnionNames` entry) or appear in files without a `UnionNames` storage.
  Readers MUST tolerate both. Altium Designer 26 itself writes a dangling index when a union index is set on a
  primitive through its scripting interface: the index is stored at the
  offsets above (track 36, arc 48, fill 38, via 70, pad 106, text 119) and no `UnionNames` or
  `SmartUnions` entry is created.

### 5.6 Unique ids

| Object | Unique id |
|---|---|
| nets, classes, components, differential pairs, rules | `UNIQUEID` key: 8 upper-case letters A–Z (rules also: GUIDs, a single space, in a few files) |
| pads | not in the pad record; one `UniqueIDPrimitiveInformation` record per pad (A3+) |
| tracks, arcs, vias, fills, texts, regions, bodies | none inline (the GUID table `PrimitiveGuids`, late A5+, assigns a GUID per object and storage record, §6.38; regenerated on every save) |
| Board6 | `UNIQUEID` (8 letters, A3+) |
| document | `FileHeaderSix` GUID (A4+); new at every save |

* Pad unique ids come from the footprint and are unique only within a component: the same id repeats on pads of
  different components with the same footprint.
* Rule unique ids are duplicated within some files. Identity is position, never the unique id.

### 5.7 Layers

Four layer identifications are used:

| Form | Where | § |
|---|---|---|
| V6 layer byte (`TV6_Layer`, 0–82) | byte 0 of every primitive header; via start/end layers; connection ends; LayerKindMapping for Mechanical 1–16 | 5.7.1 |
| V7 layer id (u32) | binary primitives (after the V6-only eras), pad/via stack entries, Board6 layer tables (`LAYERID`), impedance profiles, PadViaLibrary stack data | 5.7.2 |
| layer token (text) | `LAYER=`, `V7_LAYER=`, `DIMENSIONLAYER=`, layer pairs, class members, layer sets | 5.7.3 |
| layer position name | rules (`TOPLAYER_…`, `MIDLAYER<n>_…`, `TOP LAYER_V5`), Board6 routing keys | 6.6.5 |

#### 5.7.1 V6 layer byte

| Byte | Layer | Notes |
|---|---|---|
| 0 | none | used only by regions on layers that have no V6 number (rigid-flex layers, `V7_LAYER=MECHANICAL64530` … `MECHANICAL64543`, §5.7.2) |
| 1 | Top Layer | |
| 2–31 | Mid-Layer 1–30 | |
| 32 | Bottom Layer | |
| 33 / 34 | Top / Bottom Overlay | |
| 35 / 36 | Top / Bottom Paste | |
| 37 / 38 | Top / Bottom Solder | |
| 39–54 | Internal Plane 1–16 | |
| 55 | Drill Guide | |
| 56 | Keep-Out Layer | also every `BoardRegions` record and board cut-out |
| 57–72 | Mechanical 1–16 | **72 also stands for every mechanical layer above 16**: the real layer is in the V7 id or `V7_LAYER` |
| 73 | Drill Drawing | |
| 74 | Multi-Layer | every via; through-hole pads |
| 75 | Connections | `Connections6` records |
| 76–82 | Background, DRC Error Markers, Selections, Visible Grid 1, Visible Grid 2, Pad Holes, Via Holes | display only; never used by primitives |

Primitives on mechanical layers 17+ carry byte 72; writers MUST write 72 in the byte for mechanical layers above 16
(for example, a track on Mechanical 20 has byte 72 and `LAYER_V7` 0x01020014).

**Which layer field wins**. Readers MUST take the layer from the V7 id (binary primitives) or `V7_LAYER`
(region-like primitives) when present, with one exception: on **polygon children** (pour-piece regions, hatch and
outline tracks and arcs) the V7 field may say CONNECT (0x01030010 / `V7_LAYER=CONNECT`) while the V6 byte holds the
real copper layer (equal to the polygon's `LAYER`). This occurs on tracks, arcs and pour pieces in eras A2–A6, on the
children of **shelved** polygons (§7.6). So:

1. If the V6 byte is 0, use the V7 field (layers without a V6 number).
2. Else, if the V7 field is CONNECT and the record is not a `Connections6` record, use the V6 byte.
3. Else use the V7 field (it carries mechanical layers above 16, where the byte is 72).

Writers SHOULD write a V7 field consistent with the V6 byte (§5.7.2) also for polygon children.

#### 5.7.2 V7 layer id

`id = 0x01 << 24 | family << 16 | index` (the top byte is 0x01 in every id stored in primitives and Board6):

| Family | Index | Layers |
|---|---|---|
| 0x00 signal | 1 = Top, 2–31 = Mid-Layer 1–30 (index = V6 byte), 0xFFFF = Bottom | |
| 0x01 plane | 1–16 = Internal Plane *n* | |
| 0x02 mechanical | 1–1024 = Mechanical *n*; 0x7FFF = Route Guide; 0xFC12 / 0xFC13 = top/bottom coverlay-outline layers; 0xFC12–0xFC1F (64530–64543, token `MECHANICAL64530` …) = per-substack coverlay-type layers of rigid-flex boards, named `<Top\|Bottom> <Coverlay\|Polyimide\|Solder> (<substack name>)`, with no V6 byte; even indices are mostly top and odd mostly bottom layers, with exceptions, so the name decides the side; only `Regions6` primitives (`KIND` 0/1, layer byte 0) use them | |
| 0x03 system | index = `TLayerPartition` (A.4): 0 none, 6 Top Overlay, 7 Bottom Overlay, 8 Top Paste, 9 Bottom Paste, 10 Top Solder, 11 Bottom Solder, 12 Drill Guide, 13 Keep-Out, 14 Drill Drawing, 15 Multi-Layer, 16 Connections, 17 Background, 18 DRC Error Markers, 19 Selections, 20 Visible Grid 1, 21 Visible Grid 2, 22 Pad Holes, 23 Via Holes, 24 Top Pad Master, 25 Bottom Pad Master, 26 DRC Detail Markers | |
| 0x04 dielectric | 1–*n* = Dielectric *n* (an identity, not a position) | |

* Ids written by Altium Designer 26 for objects on these layers, as (V6 byte, V7 id): Top (1, 0x01000001), Mid-Layer 1 (2, 0x01000002), Mid-Layer 2 (3, 0x01000003), Bottom
  (32, 0x0100FFFF), Top Overlay (33, 0x01030006), Bottom Overlay (34, 0x01030007), Top Paste (35, 0x01030008), Bottom
  Paste (36, 0x01030009), Top Solder (37, 0x0103000A), Bottom Solder (38, 0x0103000B), Internal Plane 1 (39,
  0x01010001), Internal Plane 2 (40, 0x01010002), Drill Guide (55, 0x0103000C), Keep-Out (56, 0x0103000D),
  Mechanical 1 (57, 0x01020001), Mechanical 2 (58, 0x01020002), Mechanical 14 (70), Mechanical 16 (72, 0x01020010),
  Drill Drawing (73, 0x0103000E), Multi-Layer (74, 0x0103000F), Connections (75, 0x01030010); dielectrics in Board6
  `LAYERID` 0x01040002 … 0x01040005. Also every mid layer and plane: Mid-Layer *n* (*n* + 1, 0x01000000 + *n* + 1)
  for *n* = 1–30 (Mid-Layer 30: 31, 0x0100001F) and Internal Plane *n* (38 + *n*, 0x01010000 + *n*) for *n* = 1–16
  (Plane 16: 54, 0x01010010), with ASCII `LAYER=MID1` … `MID30`, `PLANE1` … `PLANE16`.
* When the V6 byte and `LAYER_V7` disagree, the V7 id wins and the V6 byte is rewritten; a primitive on a mid layer
  or plane that is not in the stack is kept and the layer is added to the stack (a plane also gets its outline
  tracks).
* 0x01030000 (system, index 0) means "no layer" in Board6 `PREV`/`NEXT` and impedance-profile references.
* `0x04000000 | n` is not a V7 id: it is the form in which `LayerKindMapping` (§6.37) names Mechanical *n* ≥ 17. A
  primitive on Mechanical 20 carries the V7 id 0x01020014. (Draftsman drawings use the `0x04000000 | n` form in their
  own layer numbers, `PCBDWF-FORMAT.md` §6.15.)
* Dielectric ids (family 0x04) are identities: in a PCB document they need not follow the layer order (§6.1.6.2).
  The stand-alone layer stack files number them by position on every save (`STACKUP-FORMAT.md` §6.6).
* Pseudo-ids outside this scheme appear in stack entries: **0x01800004** (first row of most pad and via stack tables)
  and **0x01800006** (some pads). 0x01800004 holds the **base size and shape, used for every
  layer not listed** in the table (in full-stack pads and vias Altium Designer 26 lists 0x01800004 plus
  only the layers that differ, §6.16.7, §6.15.3). **0x01800006** in a pad table holds the size and shape of every
  **mid layer** not listed: adding a 0x01800006 entry changes all unlisted `MID<n>XSIZE`/`YSIZE`. `0x01800006` also appears, rarely, in a Board6 via template.
* V7 → V6 mapping: signal *n* → *n* (0xFFFF → 32); plane *n* → 38 + *n*; mechanical *n* ≤ 16 → 56 + *n*, *n* > 16 →
  72; system partition *p* → 6→33, 7→34, 8→35, 9→36, 10→37, 11→38, 12→55, 13→56, 14→73, 15→74, 16→75, 17→76,
  18→77, 19→78, 20→79, 21→80, 22→81, 23→82; partitions 24–26, dielectrics and coverlay outlines have no V6 byte.
* NOTE: The layer-family constants of Altium Designer's scripting interface (misc 0, electrical 1, mechanical 4) do
  not match the family byte above; they describe another field.

#### 5.7.3 Layer tokens

Upper-case tokens without spaces in `LAYER=`, `V7_LAYER=`, `DIMENSIONLAYER=`, `LAYERPAIR…`: `TOP`, `MID1`…`MID30`,
`BOTTOM`, `TOPOVERLAY`, `BOTTOMOVERLAY`, `TOPPASTE`, `BOTTOMPASTE`, `TOPSOLDER`, `BOTTOMSOLDER`, `PLANE1`…`PLANE16`,
`DRILLGUIDE`, `KEEPOUT`, `MECHANICAL1`…`MECHANICAL<n>`, `DRILLDRAWING`, `MULTILAYER`, `CONNECT`, `UNKNOWN`. Layer
sets and class members use CamelCase names (`TopLayer`, `MultiLayer`, `Mechanical13`).

#### 5.7.4 Layer definitions

The board's layers are defined in Board6 by up to four generations of layer tables written side by side (V6 `LAYER<n>…`,
V7 `LAYERV7_<k>…`, V8 `LAYER_V8_<k>…`, V9 `V9_STACK_LAYER<i>_…`/`V9_CACHE_LAYER<j>_…`), §6.1.6. Mechanical layer kinds
are also stored in `LayerKindMapping` (§6.37). Readers SHOULD use the newest family present and fall back to older
ones.

---

## 6. Storage reference

### 6.0 Conventions and common keys

#### 6.0.1 Table conventions

Byte tables give offsets within the block (§1.2). Key tables list keys in the order Altium Designer writes them; a key
in brackets is optional.

#### 6.0.2 Object prefix

Property records that describe board objects (Board6, Nets6, Classes6, SignalClasses, Components6, Polygons6,
Rules6, Dimensions6, DifferentialPairs6, FromTos6, EmbeddedBoards6, Coordinates6, SmartUnions, violation records)
start with the same keys:

| # | Key | Type | Typical value | Meaning |
|---|---|---|---|---|
| 1 | `SELECTION` | bool | `FALSE` | selection state; not saved (always `FALSE` in Altium Designer 26 output, also for selected objects) |
| 2 | `LAYER` | token | per storage: Nets6 `TOP`, Classes6 `MULTILAYER`, Components6 `TOP`/`BOTTOM`, Board6 `UNKNOWN` | the object's layer where meaningful |
| 3 | `LOCKED` | bool | | locked |
| [3a] | `SELECTIONMEMORYFLAGS` | int | 1 | selection-memory slots (rare) |
| 4 | `POLYGONOUTLINE` | bool | `FALSE` | |
| 5 | `USERROUTED` | bool | `TRUE` | |
| 6 | `KEEPOUT` | bool | `FALSE` | absent in A1–A2 and some A3 files; added by Altium Designer 26 on re-save |
| 7 | `UNIONINDEX` | int | 0 | union (§5.5) |
| (8) | `PRIMITIVELOCK` | bool | | Nets6, Components6, Polygons6, Coordinates6, Dimensions6 only |

The storage-specific keys follow; `UNIQUEID` (§5.6) is near the end where present.

---

### 6.1 `Board6`

`Header` = 1; `Data` = exactly one T record. The record holds the board's identity, origin, grids, board
outline, sheet, plane nets, the full layer stack (four generations), drill and mechanical pairs, view state and many
editor settings. The record can exceed 1 MB and hold tens of thousands of keys.

Load behaviour of Altium Designer 26:

* `Header` is ignored: the record is read with `Header` 0.
* Only line 1 (no layer tables): the file loads with the message "The following exception occurred whilst loading
  section Board6 — Catastrophic failure"; the rest of the file loads, line-1 values (grids, origin) are kept, and
  Altium substitutes a default two-layer stack with new ids and default view settings. The board outline is not
  rebuilt: it is the stored `BoardRegions` outline. Per-substack rule keys are lost.
* Only the V9 keys of the layer stack (no V6, V7, V8 tables): **no loss**; the V6, V7 and V8 tables are regenerated
  from the V9 stack.
* Only the V6 `LAYER<n>…` table: the copper stack survives, but substacks and mechanical layers 17–32 are lost and the
  V9 stack is rebuilt with new ids.
* Only parts of the V9 keys (no V6, V7, V8 tables): see §6.1.6; each of the three V9 groups (stack layers, master
  stack and substacks, cache) is needed.
* A truncated last key (`…|SPLITLINECOU`, no NUL) is ignored and its default written.

#### 6.1.1 Line structure

The payload is a sequence of **lines joined by a bare CR** (0x0D, no LF). Every line after the first starts with
`RECORD=Board`. Split on `|` only, the last value of every line carries a trailing CR (`PLANE16NETNAME=(No Net)\r`).
Readers MUST split on CR first (or strip a trailing CR from every value).

The record has 27 lines (26 CRs) in eras A2–A6 and in most A1 files; other A1 files have 20 lines (19 CRs) or 19
(18 CRs). The record usually ends with its NUL; some files end the payload without NUL (not an error; readers split
by length). Line layout of a current file:

| Line | First key … last key | Content |
|---|---|---|
| 1 | `SELECTION` … `PLANE16NETNAME` | object prefix, file identity, origin, grids, board-outline polygon (second object prefix), sheet, plane nets |
| 2 | `RECORD`, `V9_MASTERSTACK_STYLE` … `LAYER5DIELMATERIAL` | V9 master stack, substacks, stack layers, V9 cache, impedance profiles, V8 stack, dielectric summary, V6 layers 1–5 |
| 3–17 | `RECORD`, `LAYER6NAME` … `LAYER80DIELMATERIAL` | V6 layers, five per line |
| 18 | `RECORD`, `LAYER81NAME` … pairs | V6 layers 81–82, V7 table, plane pull-backs, drill pairs, mechanical pairs |
| 19 | `TOGGLELAYERS` … `BOARDINSIGHTVIEWCONFIGURATIONNAME` | visibility, layer sets, routing memory |
| 20 | `VISIBLEGRIDMULTFACTOR` … `OUTLINEMODELNAME` | grid factors |
| 21 | `CURRENT2D3DVIEWSTATE` | |
| 22 | `VP.LX` … `VP.HY` | viewport |
| 23 | `2DCONFIGTYPE`, `2DCONFIGURATION` | 2D view configuration |
| 24 | `2DCONFIGFULLFILENAME` | |
| 25 | `3DCONFIGTYPE`, `3DCONFIGURATION` | 3D view configuration |
| 26 | `3DCONFIGFULLFILENAME` | |
| 27 | `LOOKAT.X` … `SPLITLINECOUNT` | 3D view, grid manager, snapping, routing/teardrop settings, pin pairs, split lines |

In older files the V6 line opens with `TOPTYPE` (V6/V7 tables only) or `LAYERMASTERSTACK_V8STYLE` (V8 era) instead of
`V9_MASTERSTACK_STYLE`.

Keys that legitimately repeat: the object-prefix keys (twice: board and outline polygon), `RECORD` (once per line),
`SPLITLINECOUNT` (outline polygon and end of record), `UNICODE` (first and last, §4.7), `LAYERV7_<n>NAME` (written
twice in a row in many files, identical), `USERDEFINEDBOARDREGIONCOUNT`/`USERDEFINEDBOARDREGION<n>` (rare).

Nested configuration values (`2DCONFIGURATION`, `3DCONFIGURATION`) are records of their own with backtick separators
(`` `RECORD=Board`CFGALL.CONFIGURATIONKIND=1`… ``), percent-encoded text (`%20`) and per-layer lists separated by `?`.
They hold view settings (opacities) only; layer colours are not in Board6.

#### 6.1.2 Object prefix

As §6.0.2 with `LAYER=UNKNOWN`; the board-outline polygon (§6.1.4) repeats the prefix with `LAYER=TOP`.

#### 6.1.3 File identity, origin and grids (line 1)

| Key | Values | Meaning |
|---|---|---|
| `FILENAME` | path | path of the temporary save file `<name>.$$$` in most files; `<name>.PcbDoc` or another name when saved by another route (Altium Designer 26: the target path, also for PCB 5.0); empty in a few. Rewritten on every save, with its `UNICODE__FILENAME` twin dropped when the new path is ASCII. Leaks a local path; writers MAY write any path |
| `KIND` | `Protel_Advanced_PCB` | constant |
| `VERSION` | `5.00` (A1, A2), `5.01` (A3–A6) | format version, written with the locale's decimal separator (`5,01`, `5/01`) |
| `DATE`, `TIME` | locale strings (`1/13/2020`, `13/1/2020`, `2020/1/13`, `13.01.2020`, `13. 1. 2020`, CJK text) | save date/time; MUST NOT be parsed strictly; a `UNICODE__DATE` twin occurs for non-ASCII dates |
| `ORIGINX`, `ORIGINY` | mil | user origin (§4.2) |
| `BIGVISIBLEGRIDSIZE`, `VISIBLEGRIDSIZE` | iu `%.6f` | legacy visible grids |
| `ELECTRICALGRIDRANGE`, `ELECTRICALGRIDENABLED` | mil, bool | electrical grid |
| `SNAPGRIDSIZE`, `SNAPGRIDSIZEX`, `SNAPGRIDSIZEY`, `TRACKGRIDSIZE`, `VIAGRIDSIZE`, `COMPONENTGRIDSIZE`, `COMPONENTGRIDSIZEX`, `COMPONENTGRIDSIZEY` | iu `%.6f` | legacy grids |
| `DOTGRID` | bool | |
| `DISPLAYUNIT` | 0 / 1 | display unit: 0 metric, 1 imperial; a new board has 1 |
| `DESIGNATORDISPLAYMODE` | 0 / 1 | `TDesignatorDisplayMode` (0 physical, 1 logical) |

Grid manager and snapping keys (line 27; the meaning of each key is not specified beyond its name): `GR<n>_TYPE` (`CartesianGrid`,
`PolarGrid`), `GR<n>_NAME` (`Global Board Snap Grid`), `_COLOR`, `_COLORLGE`, `_PRIO`, `_OX`, `_OY` (mil),
`_DRAWMODE`, `_DRAWMODELARGE`, `_ENABLED`, `_MULT`, `_MULTLARGE`, `_DISPLAYUNIT`, `_COMP`, `_GSX`, `_GSY` (iu),
`_QSX`, `_QSY`, `_ROT`, `_FLAGS`, polar `_MINR`, `_MAXR`, `_RSTEP`, `_SA`, `_EA`, `_ASTEP`; `EGRANGE`, `EGMULT`,
`EGENABLED`, `EGSNAPTOARCCENTERS`, `EGSNAPTOBOARDOUTLINE`, `EGUSEALLLAYERS`, `OGSNAPENABLED`, `MGSNAPENABLED`,
`POINTGUIDEENABLED`, `GRIDSNAPENABLED`, `NEAROBJECTSENABLED`, `FAROBJECTSENABLED`, `NEAROBJECTSET`, `FAROBJECTSET`
(27-character 0/1 strings), `NEARDISTANCE`, `SNAPPINGENTITYSET`; guides `GU<n>_TYPE`, `_COLOR`, `_ENABLED`, `_X`, `_Y`,
`_OX`, `_OY`, `_X<n>`, `_Y<n>`.

#### 6.1.4 Board outline (line 1)

After `DESIGNATORDISPLAYMODE` the record carries a complete polygon object (the board shape), introduced by the second
object prefix (`LAYER=TOP`). Keys in order, with the values written in every file unless noted:

`PRIMITIVELOCK=TRUE`, `POLYGONTYPE=Polygon`, `POUROVER=FALSE`, `REMOVEDEAD=FALSE`, `GRIDSIZE=10mil`,
`TRACKWIDTH=10mil`, `HATCHSTYLE=None`, `USEOCTAGONS=FALSE`, `MINPRIMLENGTH=3mil`, vertex list (§7.3),
`SHELVED=FALSE`, `RESTORELAYER` (`UNKNOWN` or `TOP`), `RESTORENET=`, `REMOVEISLANDSBYAREA=TRUE`, `REMOVENECKS=TRUE`,
`AREATHRESHOLD=250000000000.000000`, `ARCRESOLUTION=0.5mil`, `NECKWIDTHTHRESHOLD=5mil`, `POUROVERSTYLE` (2 or 0),
`NAME=`, `POURINDEX=-1`, `IGNOREVIOLATIONS=FALSE`, [`COPPERINVALIDATE`], [`POURED`, `COPPERINVALID`],
`SPLITLINECOUNT=0`.

* Altium Designer 26 writes the outline prefix `LOCKED=TRUE`, `RESTORELAYER=UNKNOWN` and `COPPERINVALIDATE=TRUE` for a
  board it created in the session; after the board has been loaded from a file it writes `LOCKED=FALSE`,
  `RESTORELAYER=TOP` and no `COPPERINVALIDATE`. `POURED` and `COPPERINVALID` are dropped on re-save.

* The vertex list uses the `KIND<i>, VX<i>, VY<i>, CX<i>, CY<i>, SA<i>, EA<i>, R<i>` scheme of §7.3, closed by
  repeating the first vertex as the last in nearly all files; a few files of all eras have an open outline (last ≠
  first). Readers MUST close the outline themselves; writers SHOULD close it.
* KIND 0 vertices may keep stale `CX`/`CY`/`R`/`SA`/`EA` values; readers MUST ignore them.
* KIND 1 vertices lie on their circle (`CX`, `CY`, `R`) except in rare imported designs; `SA`/`EA` lie in [0, 360]
  except in rare files (values about 10⁷; readers take them modulo 360).
* A rectangle has 5 vertices; up to 1 500 occur.

#### 6.1.5 Sheet and plane nets (line 1)

| Key | Values | Meaning |
|---|---|---|
| `SHEETX`, `SHEETY`, `SHEETWIDTH`, `SHEETHEIGHT` | mil (defaults 1000, 1000, 10000, 8000) | drawing sheet |
| `SHOWSHEET`, `LOCKSHEET` | bool | |
| `PLANE1NETNAME` … `PLANE16NETNAME` | `(No Net)`, a net name, or `(Multiple Nets)` (split plane) | net of internal plane *n* (V6 layer 38 + *n*); all 16 always written |

#### 6.1.6 Layer-stack families

Four generations of the layer table are written side by side. A current file carries all four (V9 + V8 + V7 + V6);
older files fewer (V7 + V6, V8 + V7 + V6, V6 only). The newer families are supersets. Readers SHOULD use the newest
family present and fall back. Altium Designer 26 needs only the V9 family: it regenerates V6, V7 and V8 from
it without loss, while a V6-only table loses substacks and mechanical layers 17–32 (§6.1). Writers targeting
A5/A6 MUST write the V9 family and SHOULD write all four with the same GUIDs, names and V7 ids, for other readers.
Altium adds the V8/V9 keys when it re-saves an old file.

Within the V9 family, when the V6, V7 and V8 keys are absent:

* Without the `V9_STACK_LAYER*` keys the stack is lost silently: no stack layers are written back, the master stack
  and substack are kept, and primitives keep their layers.
* Without the `V9_MASTERSTACK_*` and `V9_SUBSTACK*` keys Altium reports "Catastrophic failure" in `Board6`, builds a
  new master stack (new GUID) with **no** substack, and keeps the stack layers without their per-substack
  `CONTEXT`/`USEDBYPRIMS` keys; the board outline is rebuilt as after a failed `Board6` load.
* Without the `V9_CACHE_*` keys the stack is kept, but every non-stack layer (Drill Guide, Keep-Out, Mechanical 1–32,
  Drill Drawing) is dropped from the V7, V8 and V9 tables on re-save.

So writers MUST write all three key groups.

Single keys and key families:

* No single key and no single key family (all `VX<i>`, all `V9_CACHE_LAYER<j>_ID`, …) is needed for the board to load:
  a missing key raises no message.
* The V6, V7 and V8 tables are rebuilt from V9 byte-identically, custom mechanical names and dielectrics included.
* Most other keys are defaults or derived. The rest lose only
  their own setting, which reverts to its default. Examples: view and 3D state, grid, snapping, layer sets,
  `DISPLAYUNIT`, `POUROVERSTYLE`, routing widths, `OUTLINEMODEL*`, and `PLANE<n>NETNAME` (the planes lose their nets).
  The drill hash keys are recomputed.
* Content is lost when one of these is missing, even a single instance:
  * an outline vertex's `KIND`, `VX` or `VY`: the outline becomes a default rectangle and primitives are lost
  * `SPLITLINECOUNT`: no split lines; one `SPLITLINE<n>`: the later lines move up a number and the last is lost
  * a stack layer's `V9_STACK_LAYER<i>_ID` or `_LAYERID`: the whole stack is replaced by a default; its `_NAME` is
    not needed
  * a stack layer's `{<substack GUID>}CONTEXT`: becomes 1 and the primitives on that layer are lost
  * `V9_SUBSTACK<s>_ID`: the substack is dropped; `_NAME`, `_ISFLEX`, `_TYPE`: reset to empty, `FALSE`, 1
  * a `V9_CACHE_LAYER<j>_ID`, `_LAYERID` or `_NAME`: regenerated or default (a `MECHENABLED=TRUE` of a layer with
    primitives is restored)
  * `V9_MASTERSTACK_ID`: every cache layer gets a new GUID
* Writers MUST therefore write all of these, plus every key whose setting matters; they MAY leave out the V6–V8
  tables when targeting Altium Designer 26.

##### 6.1.6.1 V9 master stack and substacks (line 2)

| Key | Values | Meaning |
|---|---|---|
| `V9_MASTERSTACK_STYLE` | 0, 1, 3 | `TLayerStackStyle` (A.6); equals `LAYERSTACKSTYLE` |
| `V9_MASTERSTACK_ID`, `V9_MASTERSTACK_NAME` | GUID, `Master layer stack` | |
| `V9_MASTERSTACK_SHOWTOPDIELECTRIC`, `…SHOWBOTTOMDIELECTRIC`, `…ISFLEX` | bool (`ISFLEX` always `FALSE`) | |
| `V9_SUBSTACK<s>_ID`, `_NAME`, `_SHOWTOPDIELECTRIC`, `_SHOWBOTTOMDIELECTRIC`, `_ISFLEX`, `_SERVICE` (`FALSE`), `_USEDBYPRIMS`, `_TYPE` | one substack in most boards; several in rigid-flex boards | layer-stack substacks; `_NAME` `Board Layer Stack` or user names |
| `V9_SUBSTACK<s>_TYPE` | 1 (usual), 0, or the string `BoardRegionLayerStack` | `TLayerStackType` (A.6; names informative: 0 `eBoardLayerStack`, 1 `eBoardRegionLayerStack`). Altium Designer 26 writes 1 for a new flex substack and for the board substack. 0 occurs on a flex substack only, on both substacks of a rigid-flex board, and on the single substack of a one-stack board; it does not follow `ISFLEX`, and every substack with 0 is named by a `BoardRegions` `LAYERSTACKID`. Altium Designer 26 keeps 0 on re-save. What 0 changes is not specified (§10) |
| `V9_STACKCUSTOMDATA` | base64 of a zlib stream of the XML text `<StackupDocument … xmlns="http://altium.com/ns/LayerStackManager">`, converted to the PCB document's ANSI code page (non-ASCII characters as single ANSI bytes, not UTF-8) and usually starting with `?` (0x3F) in place of a byte-order mark (`STACKUP-FORMAT.md` §2.2) | Layer Stack Manager document, specified in `STACKUP-FORMAT.md` §7 and §8 |
| `V9_IMPEDANCEPROFILE<n>_ID`, `_NAME`, `_DISPLAY_NAME`, `_IMPEDANCE`, `_IMPEDANCE_TOLERANCE`, `_ISDIFFPAIR`, `_ISCOPLANAR` | | impedance profiles |
| `V9_TRACEIMPEDANCE<n>_PROFILE_ID`, `_SUBSTACK_ID`, `_LAYER_V7ID`, `_REF_TOP_V7ID`, `_REF_BOT_V7ID`, `_ENABLED`, `_TRACEWIDTH_LOCKED`, `_TRACEGAP_LOCKED`, `_CALC_IMPEDANCE`, `_IMPEDANCE_ERR`, `_TRACE_WIDTH`, `_TRACE_MINWIDTH`, `_TRACE_MAXWIDTH`, `_USESOLDERMASK`, `_ETCH_FACTOR` (may be `+Inf`), `_DIFF_PAIR_GAP`, `_MINGAP`, `_MAXGAP`, `_PROPAGATION_SPEED`, `_SOLDERMASK_THICKNESS_*`, `_CLEARANCE_TO_PLANE` | `REF_*_V7ID = 16973824` (0x01030000) = no reference layer | per-layer trace impedance data |

##### 6.1.6.2 V9 stack layers (line 2)

One group `V9_STACK_LAYER<i>_…` per physical layer, *i* = 0 … from top to bottom (top paste, top overlay, top solder,
top copper, dielectrics, …, bottom copper, bottom solder, bottom overlay, bottom paste). The copper/plane order equals
the V6 `NEXT` chain (§6.1.6.6). Suffixes:

| Suffix | Present for | Values |
|---|---|---|
| `{<substack GUID>}CONTEXT`, `{<substack GUID>}USEDBYPRIMS` | every layer, one pair per substack, written first | `CONTEXT` 1 = the layer is not part of that substack, 0 = it is (a flex substack without overlay and solder layers has 1 for those four layers and 0 for the rest, paste layers included; the board substack has 0 for every layer); bool |
| `ID` | all | GUID of the layer, stable across saves; the same GUID in the V9 cache and the V8 table |
| `NAME` | all | layer name as shown |
| `LAYERID` | all | V7 layer id (§5.7.2) |
| `USEDBYPRIMS` | all | bool |
| `COPPERORIENTATION` | copper (newer files) | 1 |
| `DIELTYPE`, `DIELCONST`, `DIELHEIGHT`, `DIELMATERIAL`, [`DIELLOSSTANGENT`] | dielectrics, solder masks, coverlays | `DIELTYPE` = `TDielectricType` (A.6): solder masks 3, cores 1, prepregs 2; 0 for layers without dielectric |
| `COVERLAY_EXPANSION` | solder-mask layers | `0mil` |
| `COPTHICK`, `COMPONENTPLACEMENT` | signal and plane layers | `COMPONENTPLACEMENT` 1 top layer, 2 bottom layer, 0 others = `TComponentPlacementType` (A.6) |
| `PULLBACKDISTANCE` | internal planes | mil (default 20mil; Altium Designer 26 writes 20mil for a plane it adds, with `COPTHICK=1.4mil` and new dielectrics `DIELTYPE=0`, `DIELCONST=4.800`, `DIELHEIGHT=12.6mil`, `DIELMATERIAL=FR-4`) |

Dielectric ids do not follow position (`Dielectric 6` may sit between ids 5 and 7), also in files written by Altium
Designer 26; the stand-alone stack files renumber them by position (`STACKUP-FORMAT.md` §6.6).

##### 6.1.6.3 V9 cache (line 2)

`V9_CACHE_LAYER<j>_…` groups with the suffixes of §6.1.6.2 plus `MECHENABLED` (mechanical layers) and `MECHKIND`
(mechanical layers with a kind; the `TMechanicalLayerKind` name without the `ml` prefix, e.g. `AssemblyTop`,
`CourtyardBottom`, `3DBodyTop`). It lists **every** layer the board knows: *j* 0–11 the system layers (Multi-Layer,
Connections, Background, DRC Error Markers, DRC Detail Markers, Selections, Visible Grid 1/2, Pad Holes, Via Holes,
Top/Bottom Pad Master), then the stack layers in stack order, then the unused Mid-Layer 1–30 and Internal Plane 1–16,
Drill Guide, Keep-Out Layer, Mechanical 1–16, Drill Drawing, Mechanical 17 …. About 100 groups for a two-layer board
with 32 mechanical layers; about 1 100 in boards with 1 024 mechanical layers. Names, `MECHENABLED` and `MECHKIND`
agree with the V6 and V7 tables for the same layer. Enabling Mechanical 2 sets `V9_CACHE_LAYER70_MECHENABLED`,
`LAYER_V8_12MECHENABLED` and `LAYER58MECHENABLED` together. Setting a mechanical layer kind writes
`MECHKIND` (the `TMechanicalLayerKind` name without `ml`, e.g. `Dimensions`) in all three tables
(`LAYER57MECHKIND`, `LAYER_V8_11MECHKIND`, `V9_CACHE_LAYER69_MECHKIND` for Mechanical 1), renames the layer to the
kind's name, and adds the `LayerKindMapping` entry (§6.37).

##### 6.1.6.4 V8 stack (line 2)

`LAYERMASTERSTACK_V8STYLE`, `…V8ID`, `…V8NAME`, `…V8SHOWTOPDIELECTRIC`, `…V8SHOWBOTTOMDIELECTRIC`, `…V8ISFLEX`;
`LAYERSUBSTACK_V8_<s>ID`, `NAME`, `SHOWTOPDIELECTRIC`, `SHOWBOTTOMDIELECTRIC`, `ISFLEX`, `SERVICE`, `USEDBYPRIMS`,
`TYPE`; then `LAYER_V8_<k>…` groups with the V9 suffixes written without the separating underscore
(`LAYER_V8_3NAME`, `LAYER_V8_3LAYERID`, `LAYER_V8_0_{GUID}CONTEXT`). Values equal the V9 ones (same GUIDs). The V8 list
holds the stack layers, then Drill Guide, Keep-Out, Mechanical 1–16, Drill Drawing, system layers, Mechanical 17 … —
the V9 cache without the unused mid-layers, planes and dielectrics.

##### 6.1.6.5 Dielectric summary and stack style (line 2)

`TOPTYPE`, `TOPCONST`, `TOPHEIGHT`, `TOPMATERIAL`, `BOTTOMTYPE`, `BOTTOMCONST`, `BOTTOMHEIGHT`, `BOTTOMMATERIAL`
(solder-mask dielectrics, `TYPE` usually 3), `LAYERSTACKSTYLE` (0/1/3), `SHOWTOPDIELECTRIC`,
`SHOWBOTTOMDIELECTRIC` — always present.

##### 6.1.6.6 V6 layer table (lines 2–18)

Always all 82 layers, *n* = 1 … 82 in order (*n* = V6 layer number, §5.7.1), each with these keys in this order:
`LAYER<n>NAME`, `PREV`, `NEXT`, `MECHENABLED`, `COPTHICK`, [`MECHKIND`], `DIELTYPE`, `DIELCONST`, `DIELHEIGHT`,
`DIELMATERIAL`.

* `PREV`/`NEXT` form a doubly linked list of the copper stack over V6 numbers: start at 1 (Top), follow `NEXT`
  through mid-layers and planes, end at 32 (Bottom, `NEXT` 0). Exceptions: some flex and rigid-flex boards whose chain
  ends at 5 or at 1.
* From era A3 on, top overlay/paste/solder (33, 35, 37) have `PREV` 0, `NEXT` 1 and the bottom ones (34, 36, 38)
  `PREV` 32, `NEXT` 0 — but any of the six may be 0/0 (not in the stack, in some later files). In A1 and A2 files
  (nearly all) all six are 0/0. All other non-stack layers are 0/0. Readers MUST accept 0/0.
* The `DIEL*` keys of a copper layer describe the dielectric **below** it; its `DIELHEIGHT` equals the sum of the V9
  dielectric heights between this copper layer and the next.
* Unused layers keep defaults: `COPTHICK=1.4mil`, `DIELTYPE=0`, `DIELCONST=4.800`, `DIELHEIGHT=12.6mil`,
  `DIELMATERIAL=FR-4`.
* `MECHENABLED` is meaningful for 57–72 only (`FALSE` elsewhere).

##### 6.1.6.7 V7 table (line 18)

`LAYERV7_<k>LAYERID`, `NAME` (often written twice), `PREV`, `NEXT`, `MECHENABLED`, [`MECHKIND`], `COPTHICK`, `DIELTYPE`,
`DIELCONST`, `DIELHEIGHT`, `DIELMATERIAL`. *k* = 0 … 15 for Mechanical 17–32, up to about 1 007 for Mechanical
17–1024; extra entries for Route Guide (0x01027FFF) and coverlay-outline layers (0x0102FC12/13) occur. `PREV`/`NEXT`
are always 16973824 (0x01030000); `COPTHICK`/`DIEL*` always the defaults.

#### 6.1.7 Plane pull-back, drill pairs, mechanical pairs (line 18)

| Keys | Values |
|---|---|
| `PLANE<n>PULLBACK` (mil), `PLANE<n>PULLBACK.LAYER` (`PLANE<n>`) | plane pull-back distance; removed by Altium Designer 26 on re-save (the V9 `PULLBACKDISTANCE` holds it) |
| `AUTOMATICSPLITPLANES` | `TRUE` (A1 only; removed on re-save) |
| `LAYERPAIR<i>LOW`, `LAYERPAIR<i>HIGH` (tokens `TOP`, `MID<n>`, `PLANE<n>`, `BOTTOM`), `LAYERPAIR<i>DRILLGUIDE`, `LAYERPAIR<i>DRILLDRAWING`, [`LAYERPAIR<i>INVERTED=TRUE`], `LAYERPAIR<i>SUBSTACK_<s>` (GUID of each substack the pair belongs to) | drill layer pairs; at least one pair (TOP–BOTTOM) |
| `VIATYPE<i>LOW`, `HIGH`, `DRILLGUIDE`, `DRILLDRAWING`, `SUBSTACK_<s>`, `DRILLPAIRTYPE`, `INVERTED` | drill pair types (`TDrillLayerPairType`, A.6) (rare) |
| `MECHPAIR<i>L1`, `MECHPAIR<i>L2` (tokens `MECHANICAL<n>`, *n* may exceed 16) | mechanical layer pairs |

#### 6.1.8 Visibility, view state and other settings (lines 19–27)

| Keys | Values / meaning |
|---|---|
| `TOGGLELAYERS` | string of 82 `0`/`1` characters: visibility of V6 layers 1 … 82 |
| `PLACEMARKERX<n>`, `PLACEMARKERY<n>` (1–10, `-0.0001mil` = unset), `SELECTIONMEMORYLOCK<n>` (1–8) | location markers, selection memories |
| `SURFACEMICROSTRIP_I`, `_W`, `SYMMETRICSTRIPLINE_I`, `_W` | impedance formula strings |
| `ROUTINGDIRECTIONTOP LAYER`, `ROUTINGDIRECTIONMID LAYER <n>`, `ROUTINGDIRECTIONBOTTOM LAYER` (keys contain spaces) | `Automatic`, `Horizontal`, `Vertical`, `Not Used`, `Any` |
| `TOPLAYER_MRLASTWIDTH`, `MIDLAYER<n>_…`, `BOTTOMLAYER_…`, `MRLASTVIASIZE`, `MRLASTVIAHOLE`, `LASTTARGETLENGTH`, `MRLASTVIASTYLE_*` | interactive-routing memory |
| `LAYERSETSCOUNT`, `LAYERSET<n>NAME` (`&All Layers`, `&Signal Layers`, `&Plane Layers`, `&NonSignal Layers`, `&Mechanical Layers`, user sets), `LAYERSET<n>LAYERS` (comma list of CamelCase layer names), `LAYERSET<n>ACTIVELAYER.7` (token; A1: `LAYERSET<n>ACTIVELAYER` = V6 number), `ISCURRENT`, `ISLOCKED`, `FLIPBOARD` | layer sets |
| `VISIBLEGRIDMULTFACTOR`, `BIGVISIBLEGRIDMULTFACTOR`, `ELECTRICALGRIDMULTFACT`, `OUTLINEMODELCRC`, `OUTLINEMODELNAME` | |
| `CURRENT2D3DVIEWSTATE` (`2D`/`3D`), `VP.LX`, `VP.HX`, `VP.LY`, `VP.HY` (iu), `2DCONFIGTYPE`, `2DCONFIGURATION`, `2DCONFIGFULLFILENAME`, `3DCONFIGTYPE`, `3DCONFIGURATION`, `3DCONFIGFULLFILENAME`, `LOOKAT.X/Y/Z`, `EYEROTATION.X/Y/Z`, `ZOOMMULT`, `VIEWSIZE.X/Y` | view state |
| `UNIQUEID` (8 letters, A3+), `PINPAIRCOUNT`, `PINPAIRNAME<n>`, `PINPAIRCOLOR<n>`, `PINPAIRPINS<n>`, `PINPAIRGUID<n>`, `PINPAIROVERRIDECOLORFORDRAW<n>`, `PINPAIRPINUNIQUEIDS<n>` | board id, pin pairs |
| `ROUTELASTVIA.TEMPLATE.*` (incl. `VIA.STACKDATA<n>.LAYER` = V7 id) | last-used via template |
| `HOLESHAPEHASHSIZE`, `HASHKEY<n>`, `HASHVALUE<n>` | hole-shape table |
| `SHOWSIGNALLAYERSONLY`, `LAYERCOUNT`, `VALUECOUNT=13`, `FN<n>`/`FV<n>` (13 named options such as `MEANDERCONTROLPERCENT`, `DIFFPAIRMAXAMPLITUDE`, `ISPINSWAPENABLED`), `L<n>` | A4+ |
| `TEARDROPPARAM_*`, `SILKSCREENCLIPPER_*` (keys with trailing spaces), `RIGIDFLEXADVANCED`, `USECONSTRAINTMANAGER`, `HEALTHCHECKSTORAGE` (character codes), `GVC`, `SELECTIONFILTER_*`, `CLASSIFIERUSEFIELD*`, accordion settings (`GAP`, `STYLE`, `AMPLITUDE` …) | later A5 |
| `USERDEFINEDBOARDREGIONCOUNT`, `USERDEFINEDBOARDREGION<n>` | base64 of a zlib stream holding the property text of a board region (vertex list, `MAINCONTOURVERTEXCOUNT`, `LAYERSTACKID`) |
| `SPLITLINECOUNT`, `SPLITLINE<n>` (`x1;y1;x2;y2` in iu) | split lines between board regions, **relative to the lower-left corner of the board outline's bounding box**; last key of the record |

Altium Designer 26 re-save: `FILENAME`, `DATE`, `TIME` and `VP.*` change on every save; old files gain the
V8/V9 stack keys, `KEEPOUT`, `SNAPPINGENTITYSET`, `DRILLSYMBOLSIZE`, `HASHKEY<n>`/`HASHVALUE<n>` and others; it
removes `PLANE<n>PULLBACK`, `AUTOMATICSPLITPLANES`, `LAYERSET<n>ACTIVELAYER`, `COPPERINVALID`/`COPPERINVALIDATE`,
`POURED` and the Board-level `PASTEMASKEXPANSIONMODE`/`SOLDERMASKEXPANSIONMODE`. `VERSION` is normalised to `5.01`.

Era markers among Board6 keys: `AUTOMATICSPLITPLANES`, `LAYERSET<n>ACTIVELAYER` only A1; `GR<n>_…`, `EG…`,
`NEAROBJECTS…`, `LAYERV7_…` from A2; `LAYERMASTERSTACK_V8…`, `LAYERSUBSTACK_V8…`, `LAYER_V8_…` from late A2;
`V9_MASTERSTACK_…`, `V9_STACK_LAYER…`, `V9_CACHE_LAYER…`, `UNIQUEID`, `PINPAIRCOUNT`, `DRILLSYMBOLSIZE` from A3;
`LAYERCOUNT`, `SHOWSIGNALLAYERSONLY`, `FN<n>`/`FV<n>`/`VALUECOUNT` from A4; `V9_TRACEIMPEDANCE…`,
`V9_IMPEDANCEPROFILE…` from A5 (when profiles exist); `TEARDROPPARAM_…`, `…COPPERORIENTATION`, `…DIELLOSSTANGENT`
from later A5.

---

### 6.2 `Nets6`

One T record per net; record index = net index (§5.2). `Header` = count. Keys after the object prefix
(`LAYER=TOP`, `PRIMITIVELOCK` included):

| Key | Type | Meaning |
|---|---|---|
| `NAME` | str | net name; unique within the file except in a few files |
| `VISIBLE` | bool | not specified (probably: connection lines shown) |
| `COLOR` | int | colour (§4.12) |
| `LOOPREMOVAL` | bool | not specified (probably: per-net loop removal) |
| `OVERRIDECOLORFORDRAW` | bool | |
| `TOPLAYER_MRWIDTH`, `MIDLAYER1_MRWIDTH` … `MIDLAYER30_MRWIDTH`, `BOTTOMLAYER_MRWIDTH` | length | 32 keys, one per signal layer; not specified (probably: most-recently-used routing width) |
| [`MRVIASIZE`, `MRVIAHOLE`] | length | not specified (probably: most-recent via size/hole) |
| [`TARGETLENGTH`] | length | not specified (probably: target length; `99999mil` = unset) |
| [`ROUTEDLENGTH`, `SIGNALLENGTH`, `ESTIMATEDLENGTH`, `MANHATTANLENGTH`] | int iu | not specified (probably: cached lengths) |
| [`SIGNALDELAY`, `DELAYTOTAL`, `CURRENTTOTAL`, `RESISTANCETOTAL`] | float text | not specified (probably: cached analysis values) |
| `UNIQUEID` | 8 letters | A3+ |
| `JUMPERSVISIBLE` | bool | last key, A3+ |

Nets are referenced by index from primitives and `Polygons6`, by name from classes, differential pairs, from-tos,
rules, violation descriptions and Board6 plane nets. A net name whose best-fit 8-bit form has a byte above 127
gets a `UNICODE__NAME` twin holding the full UTF-16 text (§4.7); the ASCII form drops it (§2.7).

### 6.3 `Classes6` and `SignalClasses`

#### 6.3.1 `Classes6`

One T record per class; `Header` = count. Key order: object prefix (`LAYER=MULTILAYER`), [`AUTOGENERATEDCLASS=TRUE`],
`NAME`, `KIND`, `SUPERCLASS`, `M0` … `M<n−1>`, `SELECTED`, `SCHAUTOGENERATEDCLUSTER`, `UNIQUEID`,
[`AUTOGENERATEDCLASSKIND`].

| Key | Type | Meaning |
|---|---|---|
| `NAME` | str | class name |
| `KIND` | int | member kind = `TClassMemberKind` (A.8): 0 net, 1 component, 2 from-to, 3 pad, 4 layer, 5 design channel, 6 differential pair, 7 polygon, 8 split plane, 9 object class, 10 signal (xSignal), 11 xNet, 12 xNet class; 0–7 and 9 seen in Classes6. An out-of-range kind (99) is not refused: Altium keeps the class with an empty name, no members and `KIND=0`, and keeps its `UNIQUEID` |
| `SUPERCLASS` | bool | built-in "All …" class |
| `M<i>` | str | member **names** (not indices), contiguous from 0 |
| `SELECTED` | bool | |
| `SCHAUTOGENERATEDCLUSTER` | bool | not specified (probably: class created from the schematic) |
| `AUTOGENERATEDCLASS`, `AUTOGENERATEDCLASSKIND` | bool, int 0–3 | `TRUE` on classes generated by Altium Designer (e.g. per-sheet component classes); the meaning of the kind number is not specified |
| `UNIQUEID` | 8 letters | A3+ |
| [`NET_CLASSES`, `COMPONENT_CLASSES`] | str | not specified (probably: design-channel class extras) |

* The built-in superclasses, each once and without members: `All Nets` (0), `All Components` (1), `All From-Tos` (2),
  `All Pads` (3), `All Layers`, `Signal Layers`, `Electrical Layers`, `Component Layers` (4), `All Differential Pairs`
  (6), `All Polygons` (7). Some files lack one of them. Readers MUST create any missing built-in class;
  writers SHOULD always write all of them. Some old files give three of them other kinds (`All From-Tos` 0, `All
  Differential Pairs` 5, `All Polygons` 6). NOTE: This is probably an older numbering.
* Members: KIND 0 net names; 1 component designators (unannotated `C?` occur); 4 layer names (`TopLayer`); 5 room or
  channel names; 6 differential-pair names; 7 polygon names. Members may be stale (§5.2). Class names and members
  whose 8-bit form has a byte above 127 get `UNICODE__NAME` / `UNICODE__M<i>` twins with the full text (`Klasse-Ä`,
  member `O°?-NET` with `UNICODE__M0=937,…`); the ASCII form drops them.
* A new board of Altium Designer 26 has 14 classes: `All Polygons` (7), `All Differential Pairs` (6), the
  four layer superclasses (4), four auto-generated component classes (1, `AUTOGENERATEDCLASS=TRUE`,
  `AUTOGENERATEDCLASSKIND` 3 … 0), `All Components` (1), `All Pads` (3), `All Nets` (0), `All From-Tos` (2). A new
  class is inserted at record 0. A design-channel class added in the Object Class Explorer is
  `|NAME=…|KIND=5|SUPERCLASS=FALSE|SELECTED=FALSE|SCHAUTOGENERATEDCLUSTER=FALSE|UNIQUEID=…` with no members. The ASCII form omits `All Polygons` and `All Differential Pairs`, and an ASCII
  round trip turns the four auto-generated classes into plain superclasses (§2.7).

#### 6.3.2 `SignalClasses` (A3+)

Same keys as Classes6, always `KIND=10`; each file has the superclass `All xSignals`; members are xSignal names. The
xSignals themselves are not stored. NOTE: They are probably derived from nets and pins.

### 6.4 `Components6`

One T record per component; record index = component index (§5.2). `Header` = count. Keys after the object
prefix (`LAYER=TOP`/`BOTTOM`, [`SELECTIONMEMORYFLAGS`], `PRIMITIVELOCK`):

| Key | Type | Meaning |
|---|---|---|
| `X`, `Y` | length | reference point (footprint origin), absolute |
| `PATTERN` | str | footprint name |
| `NAMEON`, `COMMENTON` | bool | designator / comment text visible (§6.18.4) |
| `GROUPNUM`, `COUNT` | int | always 0 |
| [`UNICODE`] | `EXISTS` | twin marker (§4.7) |
| `ROTATION` | Delphi float | degrees |
| `HEIGHT` | length | component height |
| [`LOCKSTRINGS`] | bool | strings locked |
| `COMMENTAUTOPOSITION`, `NAMEAUTOPOSITION` | int 0–9 | `TTextAutoposition` (A.13): 0 manual, 1–9 positions |
| [`COMPONENTKIND`, `COMPONENTKINDVERSION2`, `COMPONENTKINDVERSION3`] | int | `TComponentKind` (A.14); known values 0, 1, 4 |
| [`ENABLEPINSWAPPING`, `ENABLEPARTSWAPPING`] | bool | |
| `UNIONINDEX` | int | union (§5.5) |
| `CHANNELOFFSET` | int | multichannel offset |
| `SOURCEDESIGNATOR`, `SOURCEUNIQUEID` (`\XXXXXXXX`), `SOURCEHIERARCHICALPATH`, `SOURCEFOOTPRINTLIBRARY`, `SOURCECOMPONENTLIBRARY`, `SOURCELIBREFERENCE`, `SOURCEDESCRIPTION` | str | link to the schematic part |
| `FOOTPRINTDESCRIPTION`, [`FOOTPRINTCONFIGURATORNAME`] | str | |
| [`VAULTGUID`, `ITEMGUID`, `ITEMREVISIONGUID`] | GUID without braces | managed-library links |
| [`SOURCECOMPLIBIDENTIFIERKIND`, `SOURCECOMPLIBRARYIDENTIFIER`] | int, str | |
| [`FLIPPED`, `FLIPPINGCHANGED`] | bool | |
| [`DEFAULTPCB3DMODEL`] | str | |
| `UNIQUEID` | 8 letters | = `PrimitiveParameters` `PRIMITIVEID` (§6.29) |
| [`AREA`] | fixed float | not specified (probably: an area in iu²) |
| `JUMPERSVISIBLE` | bool | last key |

* The designator and comment strings are not in Components6: they are `Texts6` records owned by the component
  (§6.18.4).
* `LAYER` is `TOP` or `BOTTOM` in nearly all records; other tokens (`MECHANICAL1`, `MID1`, `DRILLGUIDE`) occur.
* Altium Designer 26 re-save: adds `KEEPOUT`, `UNIQUEID` and `JUMPERSVISIBLE`, drops `FLIPPED` and
  `FLIPPINGCHANGED`, normalises `ROTATION`. On load the 8-bit value of a twinned key wins and the twin is rebuilt from
  it (§4.7).

### 6.5 `Polygons6`

One T record per polygon pour or split plane; record index = polygon index (§5.2). `Header` = count. Keys
after the object prefix (`PRIMITIVELOCK` included):

| Key | Values | Meaning |
|---|---|---|
| `POLYGONTYPE` | `Polygon`, `Split Plane` | `TPolygonType` names. An unknown name loads as a split plane: the re-save writes `Split Plane` and drops every pour key, the pour region in `Regions6` is kept |
| `POUROVER` | bool | pour over same-net objects |
| `REMOVEDEAD` | bool | remove dead copper |
| `GRIDSIZE`, `TRACKWIDTH` | length | hatch grid, hatch track width |
| `HATCHSTYLE` | `Solid`, `None`, `45Degree`, `90Degree`, `Horizontal`, `Vertical` | fill mode (`TPolyHatchStyle`, A.7) |
| `USEOCTAGONS` | bool | |
| `MINPRIMLENGTH` | length | |
| vertex list | §7.3 | outline |
| `SHELVED` | bool | shelved (kept but not poured; the pieces of the last pour usually stay stored, §7.6) |
| `RESTORELAYER`, `RESTORENET` | token, str | layer and net to restore when un-shelving |
| `REMOVEISLANDSBYAREA`, `REMOVENECKS` | bool | |
| `AREATHRESHOLD` | fixed float (iu²) | island area threshold |
| [`NECKWIDTHFROMRULE`] | bool | |
| `ARCRESOLUTION` | length | arc approximation |
| `NECKWIDTHTHRESHOLD` | length | |
| `POUROVERSTYLE` | 0, 1, 2 | `TPolygonPourOver` (A.7) |
| `NAME` | character-code list (§4.8) in nearly all records, plain text in a few | polygon name; Altium Designer 26 always writes the list, reads plain text too |
| `POURINDEX` | int | pour order |
| `IGNOREVIOLATIONS` | bool | |
| [`AUTONAME`, `OPTIMALVOIDROTATION`, `COPPERINVALIDATE`, `OBEYPOLYGONCUTOUT`] | bool | |
| [`DEADCOPPERINDICES`] | int | written (value 2) on a new `HATCHSTYLE=None` polygon; meaning not specified |
| `NET` | int | net index, −1 none |

* Split planes lack most pour keys.
* Some records lack the leading `|`.
* The poured copper is stored as child primitives (§7.6).
* Vertex count: for a polygon whose outline was set as *n* segments, Altium Designer 26 writes `KIND0` …
  `KIND<n>`, *n* + 1 vertices, the last being the closing vertex; it pours from the first *n* and neither checks nor
  repairs the closing vertex (a closing vertex that was never set is written as (0, 0)). When such a file is reopened and
  saved again, the closing vertex is written as the first vertex. Readers SHOULD
  treat the list as closed (§7.3).
* A new pour of Altium Designer 26 writes `PRIMITIVELOCK=TRUE`, `POUROVERSTYLE=2`, `AREATHRESHOLD=250000000000.000000`,
  `POURINDEX=0`. On re-save `RESTORELAYER` may change and `KEEPOUT` is added.

### 6.6 `Rules6`

Family K (§3.3). One record per rule; `Header` = count. Rooms are rules (kind 22, §6.6.6). The rule file that
Altium Designer exports and imports (`.RUL`, one `Rules6` text per line) is specified in `RUL-FORMAT.md`. Record order is not by kind
or priority, but it is significant: violation records refer to rules by record index (§6.33). Rules of kinds
67–69 are not in `Rules6` but in `NewRules6` (§6.6.8). A rule added in Altium Designer 26 is inserted at
record 0 with `PRIORITY=1`, and the existing rules of its kind move down one priority.

#### 6.6.1 Common keys

| Key | Values | Meaning |
|---|---|---|
| `SELECTION` | `FALSE` | base field |
| `LAYER` | `TOP`, `UNKNOWN`, `BOTTOM` | rooms: the room's side; other rules: meaning not specified. Altium Designer 26 writes `UNKNOWN` on rules it created in the session (new-board defaults, newly added rules, the default set substituted after a failed load) and `TOP` on every non-room rule it loaded from a file (binary or ASCII), converting `UNKNOWN` |
| `LOCKED` | bool | |
| `POLYGONOUTLINE` | `FALSE` | |
| `USERROUTED` | `TRUE` | |
| [`KEEPOUT`] | `FALSE` | absent in older files; added on re-save |
| `UNIONINDEX` | 0 | |
| `RULEKIND` | name (§6.6.4) | rule kind name |
| `NETSCOPE` | `AnyNet`, `DifferentNets`, `SameNetOnly`, `DifferentPairs`, `SameDiffPairs` | `TNetScope` (A.10) |
| `LAYERKIND` | `SameLayer` | `TRuleLayerKind` |
| `SCOPE1EXPRESSION`, `SCOPE2EXPRESSION` | `All` or query text | object scopes; `SCOPE2EXPRESSION=All` for unary rules |
| `NAME` | text | rule name, 8-bit best fit; `\|` and `=` are stored raw (§3.2). Any non-ASCII character adds `UNICODE=EXISTS` and `UNICODE__NAME`, even when the 8-bit form is ASCII (`NAME=?3`, `UNICODE__NAME=1069,51`); the twin stops at a `\|` (§4.7) |
| `ENABLED` | bool | |
| `PRIORITY` | 1 … *n* | precedence within the kind, 1 = highest; contiguous per kind |
| `COMMENT` | text | defaults use e.g. `Fanout_BGA (Default Rule)`; `\|`, `=` and quotes stored raw (§3.2) |
| `UNIQUEID` | 8 letters (occasionally a GUID or a space) | |
| `DEFINEDBYLOGICALDOCUMENT` | bool | not specified (probably: rule created from schematic directives) |
| [`ISADVANCED`] | `TRUE` | not specified (probably: rule created as an "advanced rule" in the Constraint Manager) |

Records are not stored in priority order; readers MUST use `PRIORITY` for precedence.

#### 6.6.2 The kind word and `RULEKIND`

The u16 prefix is the `TRuleKind` value (A.10) and matches the `RULEKIND` name one-to-one, except three renames where
an older name shares the u16 with the current one: 43 `Testpoint` → `FabricationTestpoint`, 44 `TestPointUsage` →
`FabricationTestPointUsage`, 54 `SilkscreenOverComponentPads` → `SilkToSolderMaskClearance`. Readers SHOULD map both
names to the same kind. Altium Designer 26 converts the old names on re-save, keeping the rule `NAME` (a
`SilkscreenOverComponentPads` rule becomes a `SilkToSolderMaskClearance` rule named `SilkscreenOverComponentPads`).

For every kind 0–66 it creates (61 excepted), Altium Designer 26 writes a u16 equal to the `RULEKIND` name.
When the two disagree on load, Altium uses both:

* the u16 selects the rule object and its parameter set: the record keeps the keys of the u16's kind (or gets that
  kind's defaults), whatever `RULEKIND` says;
* a known `RULEKIND` name sets the rule's kind: the record is written back with the u16 of that name, and a default
  rule of the u16's kind is added when the board then has none (named e.g. `Width_1`);
* an unknown `RULEKIND` value or a missing `RULEKIND` key leaves the u16's kind (the record is written back with the
  matching name);
* `RULEKIND=Clearance` on a record whose u16 is not 0 makes Altium drop **all** document
  content without a message: every primitive, dimension and model, and the rules are replaced by a new board's
  defaults. Adding the Clearance keys or moving the record to the first or last place does not prevent it. No other
  kind name does this; the reverse (u16 0 with `RULEKIND=Width`) loads;
* `RULEKIND` = `RoutingNeckDown`, `WireBonding` or `ZAxisClearance` (67–69) on a u16-2 record drops that record only.

Writers MUST keep the two consistent. Why only the name `Clearance` aborts the load is not visible in the file;
impossible kinds in other storages behave differently
(§6.3.1, §6.5, §6.7, §8.5).

#### 6.6.3 Value formats

Lengths are `<number>mil` (§4.2). Exceptions: `OBJECTCLEARANCES` cells and `SMDToCorner`/`SMDToPlane` `DISTANCE` are
plain integers in iu; counts and enumerations are plain integers; percentages and impedances are fixed decimals;
angles Delphi floats; signal-integrity values engineering strings (§4.3); enumerations are names. Altium Designer 26
writes rule lengths in mil also on a metric board, and reads `mm` lengths (`GAP=0.2mm`).

#### 6.6.4 Rule kinds

Kind-specific keys come after the common keys. (Altium Designer 26 creates kinds 35, 39, 40 and 67–69; a u16-38 `LayerStack` record is
dropped on load; 61 is `eRule_None`.)

Keys Altium Designer 26 adds or removes when it re-saves old rules: adds `KEEPOUT` (every kind),
`ISTENTINGTOP` (`SolderMaskExpansion`), `IGNOREPADTOPADCLEARANCEINFOOTPRINT`, `GENERICCLEARANCE` and
`OBJECTCLEARANCES` (`Clearance`), the per-layer `…_MINWIDTH`/`_MAXWIDTH`/`_PREFWIDTH` of `DiffPairsRouting`;
removes `SOLDERMASKEXPANSIONMODE`/`PASTEMASKEXPANSIONMODE` from non-mask rules, `AMPLITUDE`, `GAP` and `STYLE` from
`MatchedLengths`, and `ALLOWUNPOURED` (rare); rewrites `COLLISIONCHECKMODE` 2 as 3 and some
`OBJECTCLEARANCES`. Rule kinds missing from an old board's default set (e.g. `UnpouredPolygon`,
`SilkToBoardRegionClearance`, `SilkToSolderMaskClearance`, `NetAntennae`, `SilkToSilkClearance`,
`MinimumSolderMaskSliver`, `HoleToHoleClearance`, the assembly/fabrication test-point rules) are added.

| u16 | `RULEKIND` | Kind-specific keys |
|---|---|---|
| 0 | `Clearance` | `GAP`, `GENERICCLEARANCE`, `OBJECTCLEARANCES`, `IGNOREPADTOPADCLEARANCEINFOOTPRINT`; rare: `ISMATRIX`, `INNERLAYERS`, `OUTERLAYERS`, `SOURCERULE`, `CELLROWNAME`, `CELLROWTYPE`, `CELLCOLNAME`, `CELLCOLTYPE` |
| 1 | `ParallelSegment` | `LIMIT`, `GAP` |
| 2 | `Width` | `MINLIMIT`, `MAXLIMIT`, `PREFEREDWIDTH` (sic); per layer `TOPLAYER_MINWIDTH/_MAXWIDTH/_PREFWIDTH`, `MIDLAYER<n>_…`, `BOTTOMLAYER_…`; `MINIMP`, `MAXIMP`, `FAVIMP`; `IMPEDANCEDRIVEN`, `IMPEDANCEPROFILEDRIVEN`, `IMPEDANCEPROFILEID`, `IMPEDANCEPROFILEVALUE`; `CHECKCONNECTEDCOPPER`; `SUBSTACK<n>` + `<LAYER>_{substack GUID}_MINWIDTH…`; `ISADVANCED` |
| 3 | `Length` | `MINLIMIT`, `MAXLIMIT` |
| 4 | `MatchedLengths` | `TOLERANCE`, `CHECKNETSINDIFFPAIR`, `CHECKDIFFPAIRVSDIFFPAIR`, `CHECKOTHERS`, `CHECKXSIGNALS`, `USEDELAYUNITS`, `DELAYTOLERANCE`, `TARGETSOURCENAME` |
| 5 | `StubLength` | `LIMIT` |
| 6 | `PlaneConnect` | `PLANECONNECTSTYLE`, `RELIEFEXPANSION`, `RELIEFENTRIES`, `RELIEFCONDUCTORWIDTH`, `RELIEFAIRGAP`; advanced form adds the five keys prefixed `PAD.` and `VIA.`; `ISADVANCED` |
| 7 | `RoutingTopology` | `TOPOLOGY` |
| 8 | `RoutingPriority` | `ROUTINGPRIORITY` |
| 9 | `RoutingLayers` | 32 keys `TOP LAYER_V5`, `MID LAYER 1_V5` … `MID LAYER 30_V5`, `BOTTOM LAYER_V5` (names contain spaces), each bool |
| 10 | `RoutingCorners` | `CORNERSTYLE`, `MINSETBACK`, `MAXSETBACK` |
| 11 | `RoutingVias` | `VIASTYLE`, `WIDTH`, `MINWIDTH`, `MAXWIDTH`, `HOLEWIDTH`, `MINHOLEWIDTH`, `MAXHOLEWIDTH`; `USEVIATEMPLATES`, `VIATEMPLATENAME#<n>`, `VIATEMPLATEGUID#<n>` (*n* from 1; literal `#`) |
| 12 | `PlaneClearance` | `CLEARANCE` |
| 13 | `SolderMaskExpansion` | `EXPANSION`, `ISTENTINGTOP`, `ISTENTINGBOTTOM`, `USESEPARATEEXPANSIONS`, `EXPANSIONBOTTOM` |
| 14 | `PasteMaskExpansion` | `EXPANSION`, `PERCENT`, `THPADUSETOPPASTE`, `THPADUSEBOTTOMPASTE` |
| 15 | `ShortCircuit` | `ALLOWED` |
| 16 | `UnRoutedNet` | [`CHECKBADCONNECTIONS`] |
| 17 | `ViasUnderSMD` | `ALLOWED` |
| 18 | `MaximumViaCount` | `LIMIT` (plain integer) |
| 19 | `MinimumAnnularRing` | `MINIMUMRING` |
| 20 | `PolygonConnect` | `CONNECTSTYLE`, `RELIEFCONDUCTORWIDTH`, `RELIEFENTRIES`, `POLYGONRELIEFANGLE`, `AIRGAPWIDTH`; advanced form adds the five keys prefixed `THPAD.`, `SMDPAD.`, `VIA.` |
| 21 | `AcuteAngle` | `MINIMUM` (Delphi float, degrees), `CHECKTRACKSONLY` |
| 22 | `RoomDefinition` | room shape and options (§6.6.6) |
| 23 | `SMDToCorner` | `DISTANCE` (plain integer iu) |
| 24 | `ComponentClearance` | `GAP`, `VERTICALGAP`, `COLLISIONCHECKMODE`, `SHOWDISTANCES`, `DONOTCHECKWITHOUT3DBODY` |
| 25 | `ComponentOrientations` | `ALLOWEDROTATIONS` (integer) |
| 26 | `PermittedLayers` | `TOPLAYERPERMITTED`, `BOTTOMLAYERPERMITTED` |
| 27 | `NetsToIgnore` | none |
| 28 | `SignalStimulus` | `KIND`, `LEVEL`, `STARTTIME`, `STOPTIME`, `PERIODTIME` (engineering strings) |
| 29 | `OvershootFalling` | `MAXIMUM` |
| 30 | `OvershootRising` | `MAXIMUM` |
| 31 | `UndershootFalling` | `MAXIMUM` |
| 32 | `UndershootRising` | `MAXIMUM` |
| 33 | `MaxMinImpedance` | `MINIMUM`, `MAXIMUM` |
| 34 | `SignalTopValue` | `MINIMUM` (engineering string, e.g. ` 5.000`) |
| 35 | `SignalBaseValue` | `MAXIMUM` (default ` 0.000`) |
| 36 | `FlightTimeRising` | `MAXIMUM` (engineering string) |
| 37 | `FlightTimeFalling` | `MAXIMUM` |
| 38 | `LayerStack` | a u16-38 record is dropped on load, while a Width record with `RULEKIND=LayerStack` is kept with u16 38 and its Width keys |
| 39 | `SlopeRising` | `MAXSLOPE` (default ` 1.000n`) |
| 40 | `SlopeFalling` | `MAXSLOPE` (default ` 1.000n`) |
| 41 | `SupplyNets` | `VOLTAGE` (engineering string) |
| 42 | `HoleSize` | `ABSOLUTEVALUES`, `MINLIMIT`, `MAXLIMIT`, `MINPERCENT`, `MAXPERCENT` |
| 43 | `FabricationTestpoint` (old `Testpoint`) | `SIDE`, `TESTPOINTUNDERCOMPONENT`, `MINSIZE`, `MAXSIZE`, `PREFEREDSIZE`, `MINHOLESIZE`, `MAXHOLESIZE`, `PREFEREDHOLESIZE`, `TESTPOINTGRID`, `USEGRID`, `GRIDTOLERANCE`, `ALLOWSIDETOP`, `ALLOWSIDEBOTTOM`, `MINSPACING`, `BOARDEDGECLEARANCE`; old form also `STYLE`, `ORDER` |
| 44 | `FabricationTestPointUsage` (old `TestPointUsage`) | `VALID` (`TTestpointValid`), `ALLOWMULTIPLE` |
| 45 | `UnConnectedPin` | none |
| 46 | `SMDToPlane` | `DISTANCE` (plain integer iu) |
| 47 | `SMDNeckDown` | `PERCENT` |
| 48 | `LayerPairs` | `ENFORCE` |
| 49 | `FanoutControl` | `FANOUTSTYLE`, `FANOUTDIRECTION`, `BGADIR`, `BGAVIAMODE`, `VIAGRID` |
| 50 | `Height` | `MINHEIGHT`, `MAXHEIGHT`, `PREFHEIGHT` |
| 51 | `DiffPairsRouting` | `MINLIMIT`, `MAXLIMIT`, `MOSTFREQGAP` (gap min/max/preferred), `MAXUNCOUPLEDLENGTH`; per-layer widths as Width and gaps `*_MINGAP`/`*_MAXGAP`/`*_PREFGAP`; impedance-profile keys as Width; `SUBSTACK<n>` |
| 52 | `HoleToHoleClearance` | `GAP`, `ALLOWSTACKEDMICROVIAS` |
| 53 | `MinimumSolderMaskSliver` | `MINSOLDERMASKWIDTH` |
| 54 | `SilkToSolderMaskClearance` (old `SilkscreenOverComponentPads`) | `MINSILKSCREENTOMASKGAP`, `CLEARANCETOEXPOSEDCOPPER` |
| 55 | `SilkToSilkClearance` | `SILKTOSILKCLEARANCE` |
| 56 | `NetAntennae` | `NETANTENNAETOLERANCE` |
| 57 | `AssemblyTestpoint` | as 43 without `SIDE`; `COMPBODYCLEARANCE` |
| 58 | `AssemblyTestPointUsage` | [`VALID`] |
| 59 | `SilkToBoardRegionClearance` | none |
| 60 | `SMDEntry` | `SIDE`, `CORNER`, `ANYANGLE` (bool) |
| 62 | `UnpouredPolygon` | `ALLOWUNPOURED`, [`ALLOWSHELVED`] |
| 63 | `BoardOutlineClearance` | as Clearance (`GAP`, `GENERICCLEARANCE`, `OBJECTCLEARANCES`, `IGNOREPADTOPADCLEARANCEINFOOTPRINT`) |
| 64 | `BackDrilling` | `MAXSTUBLENGTH`, `USETOPBACKDRILL`, `USEBOTTOMBACKDRILL`, `HOLEOVERSIZE`, `HOLETOLPLUS`, `HOLETOLMINUS` |
| 65 | `Creepage` | `CHECKDISTANCE`, `APPLYTOPOLYGONPOUR`, `IGNOREINTERNALLAYERS` |
| 66 | `ReturnPath` | `IMPEDANCEPROFILEID`, `_GAPLIMIT`, `_USEANTIPADS` (leading underscore) |
| 67 | `RoutingNeckDown` | `LAYERMAXLENGTH` (default `SerializeLayerHash.Version~2,ClassName~TLayerToCoord`); stored in `NewRules6` |
| 68 | `WireBonding` | `WIRETOWIREGAP` (4mil), `MINWIRELENGTH` (39.3701mil), `MAXWIRELENGTH` (196.8504mil), `BONDFINGERSPACE` (3.937mil), `BONDFINGERMARGIN` (1mil), `ANGLE` (` 4.50000000000000E+0001`), `BONDFINGERTOWIREALIGNMENT` (`FALSE`); stored in `NewRules6` |
| 69 | `ZAxisClearance` | `ZAXISCLEARANCE` (10mil); stored in `NewRules6` |

#### 6.6.5 Kind details

* **Scope expressions** are query-language strings: `All`, `InNet('…')`, `InComponent`, `InComponentClass`,
  `InNetClass`, `IsPad`, `IsBGA`, `IsLCC`, `IsSOIC`, `CompPinCount < 5`, `HasFootprint`, `InxSignalClass`,
  `InDifferentialPairClass`, `OnLayer`, `IsVia`, `InPadClass`, `InNamedPolygon`, `InPolygon`, `WithinRoom`,
  `InDrillLayerPair`, `AsMM`; operators in any case (`or`, `OR`, `and`, `not`); strings quoted with `'`. A
  `|`, `=` or `"` inside an expression is stored raw (`SCOPE1EXPRESSION=InNet('A|B') or InNet('C=D') or InNet("E")`),
  so a reader that splits on `|` cuts such an expression; a reader MAY rejoin a stray key with no `=` onto the
  previous value.
* **Clearance, BoardOutlineClearance**: `GAP` = `GENERICCLEARANCE` (the latter absent in older files).
  `OBJECTCLEARANCES` is a `;`-separated list of `ClearanceObj_<A>-ClearanceObj_<B>:<iu>` cells; object names `Hole`,
  `Poly`, `Via`, `SMDPad`, `Track`, `THPad`, `Arc`, `Region`, `Text`, `Fill`, `SplitContinuation`, `SplitBarrior`
  (sic), `OutlineEdge`, `CutoutEdge`, `CavityEdge` (cf. `TObjectClearanceId`, A.10). An empty value means every pair
  uses the generic gap. The default rule of most files lists exactly the nine `…-ClearanceObj_Hole:0` cells
  (hole clearance 0 = not checked); the default rule of a new Altium Designer 26 board has an empty
  `OBJECTCLEARANCES=` and no `RuleAdditionalData` record. Only cells that differ from `GAP` are listed, as raw
  iu: a Track–Via clearance of 11 mil alone is written `ClearanceObj_Track-ClearanceObj_Via:110000` and nothing
  else; Hole–Track 12 mil `ClearanceObj_Track-ClearanceObj_Hole:120000`; a value set in the matrix's Simple mode writes
  every cell it covers (Track–SMD pad 13 mil: `ClearanceObj_Arc-ClearanceObj_SMDPad:130000;`
  `ClearanceObj_Track-ClearanceObj_SMDPad:130000`).
* **Width, DiffPairsRouting**: per-layer keys name layers by position (`TOPLAYER`, `MIDLAYER<n>`, `BOTTOMLAYER`), not
  by layer name; they are present only for some layers. Rigid-flex boards add `SUBSTACK<n>={GUID}` and layer keys with
  the substack GUID inside (`TOPLAYER_{…}_MINWIDTH`). NOTE: `IMPEDANCEPROFILEID` probably refers to a Board6 impedance profile.
* **Enumerated values**: `PLANECONNECTSTYLE` and `CONNECTSTYLE` `Relief`/`Direct`/`NoConnect`; `RELIEFENTRIES` 4 (NOTE: 2
  is probably also allowed); `POLYGONRELIEFANGLE` `90 Angle`/`45 Angle`; `VIASTYLE` `Through Hole`; `CORNERSTYLE`
  `45-Degree`/`Round` (`TCornerStyle`); `TOPOLOGY` `Shortest`/`Daisy_Simple` (`TNetTopology`); `COLLISIONCHECKMODE` 3
  (`TComponentCollisionCheckMode` component-body check); `FANOUTSTYLE` `Auto`/`BGA`/`Rows`/`Staggered`;
  `FANOUTDIRECTION` `Alternating`/`OutThenIn`/`OutOnly`/`InOnly`; test-point `SIDE` 3 (current) / 15 (old): the `AllowedSide`
  set as a bit mask, bit 0 top, bit 1 bottom (none → 0, top → 1, bottom → 2, both → 3; written only by
  fabrication test-point rules, kind 43; `ALLOWSIDETOP`/`ALLOWSIDEBOTTOM` are written only when TRUE, in kinds 43 and
  57); kind-43 `FabricationTestpoint` rules hold 3 (usual), 1 (with `ALLOWSIDETOP` only) or 2 (with `ALLOWSIDEBOTTOM`
  only). The old form (`RULEKIND=Testpoint`, A1 only, with `STYLE` and `ORDER`) holds 15, 3 or 7 (NOTE: there the set
  probably had four members, `eAllowTopSide`, `eAllowBottomSide`, `eAllowThruHoleTop`, `eAllowThruHoleBottom`, so
  that bit 2 is through-hole top, bit 3 through-hole bottom, and 15 allows all four); `VALID` 0 require / 2 ignore
  (`TTestpointValid`); `HoleSize.ABSOLUTEVALUES` `TRUE`; `VERTICALGAP=100000mil` (NOTE: probably "infinite").

#### 6.6.6 Rooms (`RoomDefinition`, kind 22)

* Shape: vertex list of §7.3 (`KIND<i>` 0 line / 1 arc, `VX<i>`, `VY<i>`, `CX<i>`, `CY<i>`, `SA<i>`, `EA<i>`, `R<i>`);
  line vertices have `0mil` centre/radius and `0.0` angles; the last vertex repeats the first; a rectangle has 5.
* After the vertices: [`SELECTIONMEMORYFLAGS`], `CONFINEMENTSTYLE` (`ConfineIn`/`ConfineOut`, `TConfinementStyle`),
  `FORMATCOPY`, `LOCKCOMPONENTS`.
* `LAYER` = `TOP` or `BOTTOM` (the room's side); `SCOPE1EXPRESSION` = the room's component scope, typically
  `InComponentClass('<sheet name>')`; `NAME` = room name.

#### 6.6.7 Default rule set

The default rule set of a new board (35 rules; all `NETSCOPE=AnyNet`, scopes `All`, enabled, priority 1 unless
given) is, in stored order: kinds 62, 56, 59, 55, 54, 53, 52, 51, 49 (×5), 42, 48, 50, 24, 57, 58, 43, 44, 7, 13, 14,
11, 10, 9, 8, 2, 20, 12, 6, 0, 16, 15, with these values (a new Altium Designer 26 board has exactly these 35 rules in
this order, written `LAYER=UNKNOWN`, with the two differences marked in the table):

| Kind | Values |
|---|---|
| Clearance | `NETSCOPE=DifferentNets`; `GAP` = `GENERICCLEARANCE` = 10mil; the nine hole cells at 0 (Altium Designer 26: `OBJECTCLEARANCES` empty) |
| ShortCircuit | `ALLOWED=FALSE` |
| Width | min = max = preferred = 10mil |
| RoutingTopology | `Shortest` |
| RoutingPriority | 0 |
| RoutingLayers | `TOP LAYER_V5`, `BOTTOM LAYER_V5` `TRUE` (all 32 keys written) |
| RoutingCorners | `45-Degree`, setbacks 100mil / 100mil |
| RoutingVias | `Through Hole`; diameter 50mil (min/max 50), hole 28mil (min/max 28) |
| FanoutControl | `Fanout_BGA`, `Fanout_LCC`, `Fanout_SOIC`, `Fanout_Small`, `Fanout_Default` with scopes `IsBGA`, `IsLCC`, `IsSOIC`, `(CompPinCount < 5)`, `All`; priorities 1–5; `Auto`, `Alternating` (Small: `OutThenIn`), `BGADIR=Out`, `BGAVIAMODE=Centered`, `VIAGRID=1mil` |
| DiffPairsRouting | gap 10/10/10mil, widths 15mil top/bottom, `MAXUNCOUPLEDLENGTH=500mil` |
| SolderMaskExpansion | 4mil, `ISTENTINGTOP=FALSE` (Altium Designer 26 new board: 0mil; 4mil stored last in the set substituted for a `Rules6` read as empty, see below) |
| PasteMaskExpansion | 0mil |
| PlaneConnect | `Relief`, expansion 20mil, 4 entries, conductor 10mil, air gap 10mil |
| PlaneClearance | 20mil |
| PolygonConnect | `Relief`, conductor 10mil, 4 entries, `90 Angle`, air gap 10mil |
| HoleSize | absolute, 1mil … 100mil (`MINPERCENT=20.000`, `MAXPERCENT=80.000`) |
| HoleToHoleClearance | 10mil, `ALLOWSTACKEDMICROVIAS=TRUE` |
| MinimumSolderMaskSliver | 10mil |
| SilkToSolderMaskClearance | `SCOPE1EXPRESSION=IsPad`; 10mil; `CLEARANCETOEXPOSEDCOPPER=TRUE` |
| SilkToSilkClearance | 10mil |
| NetAntennae | 0mil |
| LayerPairs | `ENFORCE=TRUE` |
| Height | 0 / 1000mil / preferred 500mil |
| ComponentClearance | `GAP=10mil`, `VERTICALGAP=10mil`, `COLLISIONCHECKMODE=3`, `SHOWDISTANCES=FALSE` |
| Fabrication/AssemblyTestpoint, …TestPointUsage | `SIDE=3` (fabrication only), sizes 40/100/60mil, holes 0/40/32mil, grid 1mil, tolerance 0.01mil, both sides; `VALID=0`, `ALLOWMULTIPLE=FALSE` |
| UnRoutedNet, UnpouredPolygon, SilkToBoardRegionClearance | common keys only |

A file holds at most one default rule per kind its release knows, plus user rules.

Substituted rule sets: a missing `Rules6` storage gives the new-board set above (0mil, Altium
Designer 26 values). A `Rules6` that is present but read as empty (`Header` 0, also when every `Header` is 0)
gives the new-board set with `SolderMaskExpansion` replaced by a 4mil rule written **last** (after `ShortCircuit`);
`OBJECTCLEARANCES` stays empty. Neither set is taken from the file: a board whose own rules have 4mil and nine hole cells
gets the same 4mil set with empty `OBJECTCLEARANCES` when loaded with every `Header` 0. All substituted rules get new
`UNIQUEID`s. After an all-`Header`-0 load the fanout priorities are also reversed (`Fanout_BGA` 5, `Fanout_LCC` 4,
`Fanout_SOIC` 3, `Fanout_Small` 2, `Fanout_Default` 1). A file whose `Board6` load fails still has its
`Rules6` read from the file.

#### 6.6.8 `NewRules6`

Rules of kinds 67 (`RoutingNeckDown`), 68 (`WireBonding`) and 69 (`ZAxisClearance`) are written by Altium Designer 26
to a storage of their own, `NewRules6`, not to `Rules6`. Its framing is family K (§3.3), with the same common keys as
`Rules6` (§6.6.1) and the kind-specific keys of §6.6.4; `Header` = record count. The storage exists only when such a
rule exists (e.g. `Header` 3, kind words 0x45, 0x44, 0x43: the newest rule first). The ASCII export lists these
rules with the others, numbering their `INDEXFORSAVE` from 0 within `NewRules6`.
Altium reads kinds 67 and 68 from either storage and writes them back to `NewRules6`; `NewRules6` is not required and
its directory position does not matter. Altium Designer 26 does **not** read back a
kind-69 (`ZAxisClearance`) rule from either storage, not even from its own unchanged `NewRules6`: it is lost on every
reopen (the reason is not specified, §10). Removing `NewRules6` also drops the `Release 24.6 {13768826…}` dynamic
`FileVersionInfo` entry on save (§2.6). Readers SHOULD read `NewRules6` as a continuation of `Rules6`. NOTE: Violation
`RULEINDEX` values probably refer to `Rules6` only.

### 6.7 `Dimensions6`

Family K (§3.3); u16 = `DIMENSIONKIND` = `TDimensionKind` (A.11). One record per dimension; `Header` = count.
Kinds 1–10 are defined; kind 1 (linear) is the most common.

* On load Altium Designer 26 uses the u16 kind and ignores `DIMENSIONKIND`, which it rewrites from the u16
  (§3.3). Writers MUST write both equal. An out-of-range u16 kind (99) aborts the whole `Dimensions6` section with
  "Catastrophic failure": all dimensions and their texts are lost, the rest of the file loads, and Altium does not write
  its in-place binary save afterwards.
* Altium Designer 26 creates every kind 1–10, including kind 8. Defaults of new dimensions: kinds 9
  and 10 (diameter dimensions) prefix `ø ` and 2 references; kind 3
  (radial) prefix `R `, `ARROWPOSITION=Outside`, `ANGLESTEP`; kind 2 (angular) 4 references, `TEXTFORMAT=%d°`,
  `TEXTDIMENSIONUNIT=Degrees`; kind 4 (leader) `TEXTFORMAT=String`, `SHAPE`, `DOT`, `DOTSIZE`; kind 7 (centre)
  `HEIGHT=60mil`, 1 reference, no text; kind 8 `REFERENCES_COUNT=0`, `STYLE=Brackets` and an owned `Texts6` text.
* On re-save Altium adds `KEEPOUT`, `TEXTPREFIXUNIV` and `TEXTSUFFIXUNIV` to old records, renumbers
  `REFERENCE<i>PRIM` after reordering primitives, and recomputes the cached keys `LX`…`HY`, `X1`/`Y1` and
  `TEXT1X`/`TEXT1Y`/`TEXT1ANGLE` from the references and `TEXTX`/`TEXTY` (§6.7.7).

#### 6.7.1 Keys, in stored order

[`UNICODE=EXISTS`], object prefix with `PRIMITIVELOCK=TRUE`, `DIMENSIONLAYER`, `DIMENSIONLOCKED`, `OBJECTID=13`
(`TObjectId` dimension), `DIMENSIONKIND`, `DRCERROR=FALSE`, `VINDEXFORSAVE`, `LX`, `LY`, `HX`, `HY` (bounding box,
mil), kind keys (points `X1`…/`Y1`…), `TEXTX`, `TEXTY`, `HEIGHT`, `LINEWIDTH`, `TEXTHEIGHT`, `TEXTWIDTH`, `FONT`
(`DEFAULT`, `SERIF`, …), `STYLE` (`None`, `Brackets`, …), `TEXTLINEWIDTH`, `TEXTPOSITION`, `TEXTGAP`, `TEXTFORMAT`,
`TEXTDIMENSIONUNIT`, `TEXTPRECISION`, `TEXTPREFIX`, `TEXTSUFFIX`, [`TEXTPREFIXUNIV`, `TEXTSUFFIXUNIV`], `ARROWSIZE`,
`ARROWLINEWIDTH`, `ARROWLENGTH`, `ARROWPOSITION`, `EXTENSIONOFFSET`, `EXTENSIONLINEWIDTH`, `EXTENSIONPICKGAP`,
`REFERENCES_COUNT`, references (§6.7.3), text placements (§6.7.4), `USETTFONTS`, `BOLD`, `ITALIC`, `FONTNAME`, kind
tail, [`UNICODE__<KEY>`…], [`UNICODE=EXISTS`].

| Key | Values | Meaning |
|---|---|---|
| `LAYER`, `DIMENSIONLAYER` | `MECHANICAL1` … `MECHANICAL16` | layer; for mechanical layers above 16 both say `MECHANICAL16` and `LAYER_V7` / `DIMENSIONLAYER_V7` hold the real layer |
| `VINDEXFORSAVE` | 0 … | equals the record index |
| `TEXTPOSITION` | `Auto`, `Manual`, `Left`, `Right`, `InsideRight`, `UniDirectional`, … | `TDimensionTextPosition` names |
| `TEXTDIMENSIONUNIT` | `Millimeters`, `Centimeters`, `Inches`, `Mils`, `AutomaticUnit`, `Degrees` | `TDimensionUnit` names; `AutomaticUnit` = the board's display unit (Board6 `DISPLAYUNIT`: mm when metric, mil when imperial) (§6.7.8) |
| `TEXTFORMAT` | `10`, `10mil`, `10 (mil)`, `%d°` | label format: number only, number + unit, number + ` (unit)`; any other value gives an empty label for kinds 1, 9, 10 (§6.7.8) |
| `TEXTPRECISION` | 0–6 | number of decimals, always all written (trailing zeros kept) |
| `ARROWPOSITION` | `Inside`, `Outside` | `TDimensionArrowPosition` |
| `HEIGHT` | length | always 10 mil in kind-1 records; not used to draw kinds 1, 9 and 10 and written back as stored. It is **not** the dimension-line offset, which comes from `TEXTX`/`TEXTY` (§6.7.7) |
| `X<i>`, `Y<i>` | length, *i* from 1 | cached points, written by Altium (§6.7.7): kind 1 `X1`/`Y1` = start of the dimension line (on the line through `TEXTX`/`TEXTY`, level with reference 0), `X2`/`Y2` written back as stored and not used; kind 9 both the arc centre; kind 10 `X1`/`Y1` the elbow, `X2`/`Y2` the arc centre |
| `TEXTX`, `TEXTY` | length | kinds 1 and 9: a point of the dimension line (only its distance from the references matters); kind 10: the leader's target (§6.7.7) |
| `LINEWIDTH` | length | not used by any track of kinds 1, 9 and 10: their dimension line is drawn `ARROWLINEWIDTH` wide |
| `TEXTLINEWIDTH`, `TEXTWIDTH` | length | stroke width of the text = `TEXTLINEWIDTH`; `TEXTWIDTH` not used (the two often differ) |

Kind tails: linear, datum, leader `ANGLE` (Delphi float); radial and radial-diameter `ANGLESTEP`; angular `RADIUS`,
`SECTOR`; leader `SHAPE` (`NONE`), `DOT`, `DOTSIZE`; baseline `TEXTLOCATIONS_COUNT`, `TEXTLOCATIONSX<i>`,
`TEXTLOCATIONSY<i>`.

#### 6.7.2 Graphics are not stored (except kind 8)

Dimensions of kinds 1–7, 9 and 10 have no track, arc or text primitives: their graphics are regenerated from the
record (Altium Designer 26 creates none; changing a stored kind or suffix makes it redraw them). Their display
strings are stored in `WideStrings6` (§6.20). The legacy kind 8 (`eOriginalDimension`) stores its drawing as ordinary
primitives on the dimension's layer (typically 8 tracks + 1 text), linked by §6.7.5; a kind-8 dimension created by
Altium Designer 26 stores only its text (e.g. `2236.068 (mil)`).

#### 6.7.3 References

`REFERENCES_COUNT=n`, then for *i* = 0 … *n*−1: `REFERENCE<i>PRIM`, `REFERENCE<i>OBJECTID`, `REFERENCE<i>OBJECTSTRING`,
`REFERENCE<i>POINTX`, `REFERENCE<i>POINTY`, `REFERENCE<i>ANCHOR`.

* `OBJECTID`/`OBJECTSTRING` pairs: −1 `NoObject`, 0 `ComponentBody`, 1 `Arc`, 2 `Pad`, 3 `Via`, 4 `Track`,
  6 `Fill`, 10 `Poly`, 11 `PolyRegion`, 20 `EmbeddedBoard`, **25 `BoardOutline`** (`TObjectId` 25 is `eBoardObject` and 26 `eBoardOutlineObject`; files write 25 with
  `BoardOutline`; likewise 0 is written with `ComponentBody` although a body's `TObjectId` is 12; writers SHOULD copy
  the pair as written).
* `PRIM` = record index of the referenced primitive in its storage, −1 for none. Track references have `POINTX/Y` on
  the track start (`ANCHOR` 1) or end (`ANCHOR` 2); arc references the centre or a point on the arc (`ANCHOR` 1–6);
  pads `ANCHOR` 1 (NOTE: probably the centre). A free point: `PRIM` −1, `OBJECTID` −1, `NoObject`, `ANCHOR` −1.
* Counts: linear 2, angular 4, datum up to 8, kind 8: 0; new dimensions: linear, kinds 9 and 10: 2,
  angular 4, centre 1, kind 8 0.
* Unset references are written `PRIM=-1`, `OBJECTID=-1`, `OBJECTSTRING=NoObject`, `ANCHOR=-1`.
* `REFERENCE<i>PRIM` depends on primitive order; writers that reorder primitives MUST update it (Altium Designer does).
* With all references at (0, 0), the first location set is written as `X2`/`Y2` and `X1`/`Y1` holds (0, …).
  References stored in the file are honoured: free points, track ends (`OBJECTID` 4, `ANCHOR` 1 start, 2 end) and
  arcs (`OBJECTID` 1) are drawn as §6.7.7 describes. Altium rewrites an arc reference with `ANCHOR` 4 and a
  point on the arc as `ANCHOR` 1, and turns one with `ANCHOR` 1 and the point at the centre into a free point.

#### 6.7.4 Text placements

`TEXT<i>X`, `TEXT<i>Y`, `TEXT<i>ANGLE` (Delphi float), `TEXT<i>MIRROR` for *i* = 1 … *k* (*k* = 1 except datum
dimensions, one per reference). Center dimensions (7) have none. For kinds 1, 9 and 10, `TEXT1X`/`TEXT1Y` and
`TEXT1ANGLE` are the drawn text's location (the stroke glyph corner, §7.8) and rotation: an input only with
`TEXTPOSITION=Manual`, otherwise computed and written on save (360 is written as 0) (§6.7.7). `TEXTX`/`TEXTY`
is not a text position: it places the dimension line (§6.7.7).

#### 6.7.5 Link from primitives (kind 8)

In the common primitive header (§6.11), bytes 11–12 (u16) hold the record index of the owning `Dimensions6` record,
0xFFFF for none. Only tracks and texts of kind-8 dimensions use it (the text of a new kind-8 dimension carries its `Dimensions6`
index there). A writer that drops kind-8 records MUST drop or unlink their
primitives. Texts owned by a dimension are not exported to the ASCII form.

#### 6.7.6 Unicode side channel

* `TEXTPREFIXUNIV`, `TEXTSUFFIXUNIV` (A5+): prefix/suffix as character-code lists, empty when the text is empty.
* `UNICODE=EXISTS` first and last with `UNICODE__TEXTSUFFIX`, `UNICODE__TEXTPREFIX`, `UNICODE__TEXTFORMAT` (§4.7);
  the plain key keeps an 8-bit version (`TEXTFORMAT=%d°` with byte 0xB0 and `UNICODE__TEXTFORMAT=37,100,176`).
* In some records `TEXTSUFFIX` = byte 0xFF + `mm`, `UNICODE__TEXTSUFFIX=255,109,109` but `TEXTSUFFIXUNIV=32,109,109`.
  This is Altium's own encoding: in the 8-bit `TEXTPREFIX`/`TEXTSUFFIX` every space is written as
  byte **0xFF** (`R\xFF`, `\xF8\xFF`, `mm\xFF`, `\xFFUNV`), the `UNICODE__` twin is built from those 8-bit bytes with
  the machine code page (255 for 0xFF), and the `…UNIV` list keeps 32. Any 0xFF makes Altium add the twin and
  `UNICODE=EXISTS`.
* Altium Designer 26 reads **only `TEXTSUFFIXUNIV`**: it sets the displayed text and the dimension is
  redrawn from it; `TEXTSUFFIX` and `UNICODE__TEXTSUFFIX` are ignored and rebuilt. A twin that disagrees with the
  8-bit value (e.g. written under another code page) is replaced by the machine-code-page reading of the 8-bit bytes
  while `TEXTSUFFIXUNIV` is kept. The prefix behaves the same: `TEXTPREFIXUNIV` sets the displayed text and
  the 8-bit value and twin are rebuilt from it (with 0xFF for the space); `TEXTPREFIX` and its twin are ignored and
  rebuilt; without `TEXTPREFIXUNIV` the 8-bit value (or its twin) is read with 0xFF as a space and `TEXTPREFIXUNIV` is
  derived from it with 32.
* Readers SHOULD take the `…UNIV` value; without it, they SHOULD map 0xFF in the 8-bit value to a space.
* The rendered text in `WideStrings6` has a real space. A degree sign in the format is rendered there as U+00F8
  (`0.000ø`) while `TEXTSUFFIX` held 0xB0 and `TEXTSUFFIXUNIV` 176. NOTE: U+00F8 is probably a stroke-font glyph
  code.

#### 6.7.7 Drawing linear and diameter dimensions (kinds 1, 9, 10)

Lengths in mil; all tracks have round ends. In this section g = `TEXTGAP`, *AS* = `ARROWSIZE`, *AL* = `ARROWLENGTH`,
*aw* = `ARROWLINEWIDTH`.

**Frame (kind 1).** d = (cos `ANGLE`, sin `ANGLE`), n = d turned +90°. P0, P1 = `REFERENCE0POINT`, `REFERENCE1POINT`;
T = (`TEXTX`, `TEXTY`).

* Dimension line ends: E0 = P0 + ((T − P0)·n) n and E1 = E0 + ((P1 − P0)·d) d. So the line runs along d through T,
  between the feet of the two references. Measured value |(P1 − P0)·d| (the references need not be level).
* Only T's distance from the references matters: moving T along the line changes nothing (§6.7.1). `X1`/`Y1`,
  `X2`/`Y2` and `HEIGHT` do not place anything. On save `X1`/`Y1` = E0; `X2`/`Y2`, `HEIGHT` and `TEXTX`/`TEXTY` are
  written back as stored. In Altium-written files `X1`/`Y1` lies on the line through `TEXTX`/`TEXTY` with rare
  exceptions, while `X2`/`Y2` seldom equals E1.

**Extension lines**, one per reference, width `EXTENSIONLINEWIDTH`: from S_i to E_i + `EXTENSIONOFFSET`·s_i·n, with
s_i = ±1 the side of the line seen from P_i (they overshoot the line away from the reference).

* A free point (`NoObject`): S_i = P_i; `EXTENSIONPICKGAP` is not applied.
* An object reference: S_i lies `EXTENSIONPICKGAP` beyond the object's edge, measured from P_i towards the line: gap
  + half the width for a track, gap alone from the point on an arc (kind 9). The behaviour for other objects (pads,
  vias, board outline) is not specified.

**Arrows.**

* `ARROWPOSITION=Inside`: at each tip E_i two tracks from E_i to E_i + *AS*·e ± (*AS*/3)·n, where e is the unit vector
  from E_i into the span (towards the other tip). Width *aw*.
* `Outside`: the same two tracks with e pointing away from the span, plus a tail from E_i to E_i + *AL*·e. Nothing is
  drawn between the tips.
* *AL* is used only for the Outside tails and the InsideLeft/InsideRight text offsets.

**Dimension line.** E0–E1, width *aw* (`LINEWIDTH` is not used), Inside arrows only:

* broken where the text box grown by g covers it, for Auto, Center, UniDirectional, InsideLeft, InsideRight and
  Manual. The box is rotated with the text, so a text at another angle (Manual, or UniDirectional on an oblique line)
  clips the line where the line crosses the grown box;
* continuous for Top, Bottom, Left and Right (two collinear tracks, one of them may have zero length).

**Text.** Prefix + value + suffix in the dimension's font, stroke width `TEXTLINEWIDTH`, height `TEXTHEIGHT`.

* Rotation ρ: `ANGLE` mod 180° brought into (−90°, 90°] (so 90 and 270 both read upwards, 100 → 280, 180 → 0, 200 →
  20). UniDirectional: 0. Manual: `TEXT1ANGLE`.
* r = (cos ρ, sin ρ) is the reading direction and u = r turned +90°. W × H is the text's box: the glyph extent grown by
  one stroke width on each side (§7.8), so H = 0.99968·`TEXTHEIGHT` + 2·`TEXTLINEWIDTH` for stroke text. The
  text's location (the glyph corner, §7.8) lies one stroke width inside the box's lower-left corner.
* Altium places the **location** at these points, as if it were the box corner. M = (E0 + E1)/2; positions are
  (along r, along u). Left/Right/InsideLeft/InsideRight take the r coordinates of E0 and E1:

| `TEXTPOSITION` | Text location |
|---|---|
| Auto (fits), Center | M − (W/2 + g)·r − (H/2)·u |
| UniDirectional | M − (W/2)·r − (H/2)·u, with r = (1, 0) |
| Top | M − (W/2 + g)·r + H·u |
| Bottom | M − (W/2 + g)·r − 2H·u |
| Left | r: E0 − g − W; u: −H/2 |
| Right | r: E1 + g; u: −H/2 |
| InsideLeft | r: E0 + *AL* + g; u: −H/2 |
| InsideRight | r: E1 − *AL* − g − W; u: −H/2 |
| Manual | (`TEXT1X`, `TEXT1Y`), rotation `TEXT1ANGLE` |

* The g shift along r of the centred layouts is absent in UniDirectional. The box centre sits one stroke width below
  the line in the centred rows.
* Auto, short spans: when the text box grown by g, placed as in the first row, does not fit between E0 and E1, Altium
  draws the Outside arrows with tails and puts the text in the Top layout on the side of the line away from the
  references (the Bottom layout when the references are above the line). In Altium-written files, Auto records in the
  Top layout have the line above their references and those in the Bottom layout, with rare exceptions, below it.
  Center keeps the arrows inside and the text over the line.
* Top, Bottom, Left and Right with a flipped text (`ANGLE` in (90°, 270°]) and TrueType text: the same formulas in the
  text's frame, with a TrueType box from the font's metrics (NOTE: informative; not confirmed).

**Cached keys.** On save Altium writes `TEXT1X`/`TEXT1Y`/`TEXT1ANGLE` with the location and rotation drawn, and
`LX`…`HY` with the union of the tracks (end points ± half width) and the text's bounding rectangle. Readers SHOULD
recompute; the cached text location is usable for files Altium saved, although many older files hold text locations
that match none of the layouts above (NOTE: probably cached by older releases).

**Kind 9 (linear diameter).** `REFERENCE0` is an arc (`OBJECTID` 1, `Arc`, `PRIM` its `Arcs6` index), C its centre
and r its radius. The measured points are P0 = C − r·d and P1 = C + r·d; `REFERENCE1` is not used. Everything else is
drawn as kind 1, with value 2r and the prefix forced to `ø ` (Altium rewrites `TEXTPREFIX` and `TEXTPREFIXUNIV`). On
save `X1`/`Y1` = `X2`/`Y2` = C. With free-point references the value is 0 and both extension lines stand at
`REFERENCE0POINT`.

**Kind 10 (radial diameter).** `REFERENCE0` is the arc and its point is the centre C, whatever the `ANCHOR`;
r is the arc's radius. `REFERENCE1` is a free point Q.

* Direction θ = angle of Q − C rounded to the nearest multiple of `ANGLESTEP`, with unit vector u_θ.
* Elbow K = C + |Q − C|·u_θ.
* Diameter line: tracks C − r·u_θ → C → K. Arrows at C ± r·u_θ, tips on the circle, barbs towards the centre (*AS*,
  *AS*/3, *aw*).
* Leader: from K towards T = (`TEXTX`, `TEXTY`). Direction φ = angle of T − K rounded to `ANGLESTEP`, length |T − K|,
  end L.
* Text: rotation φ brought into (−90°, 90°]. If the reading direction r points along the leader, location =
  L + g·r − (H/2)·u; otherwise L − (W + g)·r − (H/2)·u. UniDirectional: rotation 0, right of L when the leader points
  right, else left.
* On save `X1`/`Y1` = K, `X2`/`Y2` = C.
* NOTE: `ANGLESTEP` 0 probably gives θ = 0 and a leader along θ.
* Outside arrows and an elbow inside the circle are not specified (§10).

#### 6.7.8 Label text (kinds 1, 9, 10)

Built by Altium Designer 26 from the keys, never read from `WideStrings6` (§6.20).

* Label = prefix + number + unit part + suffix, with nothing added between them. Prefix and suffix come from
  `TEXTPREFIXUNIV`/`TEXTSUFFIXUNIV` (§6.7.6); kinds 9 and 10 always use the prefix `ø ` (§6.7.7).
* Number: the measured value (§6.7.7) converted to the unit (1 mm = 1000/25.4 mil, 1 cm = 10 mm, 1 in = 1000 mil),
  with exactly `TEXTPRECISION` decimals (0–6; 50.8 mm at 0 → `51`, at 6 → `50.800000`). Halves round up:
  1000.05, 1000.15 and 1000.25 mil at one decimal → `1000.1`, `1000.2`, `1000.3`. No digit grouping.
* Decimal separator: `.` with an English Windows locale; files also have `,` (`99,99`, `11,21 Inches`): the separator
  probably follows the saving machine's locale. A reader cannot know which locale is wanted; `.` matches Altium
  on an English-locale system.
* Unit part per `TEXTFORMAT`, with the unit abbreviations `mil`, `mm`, `cm`, `in`:

| `TEXTFORMAT` | Unit part | Example (2000 mil, precision 2) |
|---|---|---|
| `10` | none | `50.80` (mm) |
| `10mil` | the abbreviation, no space | `2000.00mil`, `50.80mm`, `5.08cm`, `2.00in` |
| `10 (mil)` | a space and the abbreviation in parentheses | `2000.00 (mil)`, `50.80 (mm)`, `5.08 (cm)`, `2.00 (in)` |
| any other (`xyz`, empty) | the whole label is empty | (no text drawn) |

* `AutomaticUnit` uses the board's display unit: mil on an imperial board (`DISPLAYUNIT=1`), mm on a metric one
  (`0`); it does not switch with the size of the value.
* A unit written as a suffix adds to the unit part: `10mil` with suffix ` mm` gives `50.80mm mm`. Stored labels such
  as `11,21 Inches` or `40.00 mm` with `TEXTFORMAT=10` carry the unit in the suffix.
* The stored kind-1 labels of files saved by Altium Designer follow this rule (with either separator), except for
  values on a rounding boundary, which may differ in the last digit, and labels stored in another dimension's place
  (§6.20).

### 6.8 `DifferentialPairs6` and `FromTos6`

`DifferentialPairs6`: one T record per pair; keys after the prefix: `POSITIVENETNAME`, `NEGATIVENETNAME`, `NAME`,
`GATHERCONTROL`, `UNIQUEID`. Net names resolve in Nets6. The record index is used by violation records
(`PRIM1ID=DifferentialPair`).

`FromTos6`: one T record per from-to; keys after the prefix: `FROM`, `TO` (pin references `<designator>-<pin>`),
`NET` (net name; may be stale).

### 6.9 `Models`, `ModelsNoEmbed`

#### 6.9.1 `Models/Data`

One T record per **(model, orientation)**; `Header` = count; one stream `Models/<i>` per record, *i* = record index.
Key order: two orders occur. Files whose `FileVersionInfo` has a static count of 29 or more (§2.6; Altium Designer 16
and later, part of A3 and all of A4–A6) normally write `EMBED|MODELSOURCE|ID|ROTX|ROTY|ROTZ|DZ|CHECKSUM|NAME`
**without** a leading `|`. Files with a static count of 27 or less (Altium Designer 15 and earlier: A1, A2 and the
first A3 files) write `|ID|ROTX|ROTY|ROTZ|DZ|CHECKSUM|EMBED|NAME` with a leading `|`; a small number of later files
use this order too. The era (§1.4) does not decide the order. Readers MUST accept both orders in every era and MUST
find keys by name. Writers SHOULD use the `EMBED`-first order. Optional `UNICODE`, `UNICODE__NAME`, `TITLE`.

| Key | Type | Meaning |
|---|---|---|
| `EMBED` | bool | always `TRUE` (absent in some A1 records) |
| `MODELSOURCE` | str | always `Undefined` (`TModelSource`); only in the `EMBED`-first order |
| `ID` | GUID (braced) | model id; **not unique**: the same model appears once per distinct orientation/offset, with identical checksum and stream bytes |
| `ROTX`, `ROTY`, `ROTZ` | fixed float `0.000` (rarely Delphi float) | rotation of this instance, degrees |
| `DZ` | integer iu | z offset |
| `CHECKSUM` | signed 32-bit decimal | §6.9.3; absent in rare records. Not trusted on load: Altium Designer 26 rewrites it from the data |
| `NAME` | str | original file name (`.step`, `.stp`, `.sldprt`, `.x_t`, …) |

#### 6.9.2 `Models/<i>`

A zlib stream of the original model file; the zlib header is `78 9C` or `78 DA`, and, rarely, `78 5E` (A6; such streams inflate
normally), so readers MUST accept any valid zlib header. Content: STEP text (`ISO-10303-21;`) in nearly all; also
SolidWorks parts (OLE compound files or the newer container) and Parasolid text, stored as received. Altium Designer
26 embeds a STEP file as a `78 9C` zlib stream that inflates to the original file byte for byte; the record is
`EMBED=TRUE|MODELSOURCE=Undefined|ID={…}|ROTX=0.000|ROTY=0.000|ROTZ=0.000|DZ=0|CHECKSUM=…|NAME=body.step` without a
leading `|`.

#### 6.9.3 Checksum

```
CHECKSUM = ( Σ_{i=0}^{n−1} b[i] · max(i, 1) ) mod 2^32       b = bytes of the decompressed model file
```

Written as a **signed** 32-bit decimal in `Models` and as an **unsigned** decimal in the body key `MODEL.CHECKSUM`
(§6.23). It is not CRC-32 or Adler-32.

Altium Designer 26 verifies it:

* A wrong `Models` `CHECKSUM` is ignored and rewritten with the value computed from `Models/<i>`.
* A wrong body `MODEL.CHECKSUM` (in both body storages) makes the body lose its model **silently**: on save the body
  records lose every `MODELID`/`MODEL.*` key, `Models/<i>` is written empty with the wrong checksum, and the file
  written **stops after `Models`** (about 20 later storages, `FileVersionInfo` included, are missing). NOTE: Altium Designer
  probably matches a body with its embedded model by the checksum it computes from the data. That incomplete file opens without any message; the missing storages are recreated with their defaults,
  the orphan `Models` record is dropped (`Models/Header` 0) and the body becomes an extruded body
  (`MODEL.MODELTYPE=0`, a new `MODELID`, `MODEL.EMBED=FALSE`, empty `MODEL.NAME`, `MODEL.EXTRUDED.MINZ`/`MAXZ` from
  its `STANDOFFHEIGHT`/`OVERALLHEIGHT`). The checksum problem is never reported and the 3D model is lost for good.

Writers MUST write the computed checksum in both places.

#### 6.9.4 Link from component bodies

A body with `MODEL.EMBED=TRUE` refers to exactly one `Models` record: the one with `ID` = `MODELID`, `ROTX/ROTY/ROTZ`
= `MODEL.3D.ROTX/Y/Z`, `DZ` = `MODEL.3D.DZ` (mil text in the body, iu integer in Models) and the same checksum
(unsigned/signed). The tuple is unique per file. Bodies of types 0, 2, 3 (extruded, cylinder, sphere) have no Models
record (`MODEL.EMBED=FALSE`, empty `MODEL.NAME`, `Models` and `ModelsNoEmbed` stay empty). Unreferenced
Models records occur (stale). Altium Designer 26 writes one record and one stream per body it loaded a model
for, not per distinct model: bodies made from one STEP file, even at the same rotation, get one record each and
byte-identical streams, each record with that body's `ID` and orientation, and a re-save keeps them all. Records appear in the reverse order of body creation. A writer MAY share one
record between bodies with the same model and orientation, or write one per body.

#### 6.9.5 `ModelsNoEmbed`

Empty in nearly all files; when used, one record per linked (not embedded) model: `ID`, `ROTX`, `ROTY`, `ROTZ`, `DZ`,
`CHECKSUM`, `EMBED=FALSE`, `NAME`.

### 6.10 `Textures`

Empty in nearly all files. When used: T records `|NAME=<absolute path of an image>` and one stream `Textures/<i>` per
record holding the raw image file (e.g. JPEG). `Header` = count.


### 6.11 Common primitive header

Block 0 of arcs, vias, tracks, fills, texts, regions and bodies, and block 4 (the main block) of pads, start with the
same 13 bytes:

| Offset | Size | Type | Field | Meaning |
|---|---|---|---|---|
| 0 | 1 | u8 | layer | V6 layer byte (§5.7.1); 72 for mechanical layers above 16 |
| 1 | 1 | u8 | flags1 | bit field (§6.11.1) |
| 2 | 1 | u8 | flags2 | 0x02 = keep-out object (tracks, arcs, fills, regions; ASCII `KEEPOUT`); 0x01 = fabrication test point bottom (vias; pads, where it is bit 0x0100 of the u16 flags) (ASCII `TESTPOINT_BOTTOM`); 0 in texts, bodies, board regions. The keep-out flag is an object property, not implied by the layer: a track created on the Keep-Out layer without it has flags2 0 |
| 3 | 2 | u16 | net | `Nets6` index, 0xFFFF = none |
| 5 | 2 | u16 | polygon | `Polygons6` index, 0xFFFF = none, 0xFFFE = plane outline (§5.4). ASCII key `POLYGON` on tracks and arcs: absent for 0xFFFF, `-2` for 0xFFFE, else the index |
| 7 | 2 | u16 | component | `Components6` index, 0xFFFF = free primitive |
| 9 | 2 | u16 | coordinate | 0xFFFF except on tracks and texts owned by a coordinate (in panel and embedded-board designs): 0-based index of the owning `Coordinates6` record |
| 11 | 2 | u16 | dimension | owning `Dimensions6` record (kind 8 only, §6.7.5), 0xFFFF = none |

* Bytes 9–12 are 0xFFFFFFFF in every arc, fill, via, pad, region, body and board region. In pads the four
  bytes are a single always-0xFFFFFFFF field (the pad's union index is elsewhere, §6.16.3).
* Bytes 9–10 and 11–12 vary independently: they are two u16 fields, not a union index.

#### 6.11.1 flags1 bits

ASCII key names as in the ASCII form (Appendix C):

| Bit | ASCII key | Meaning |
|---|---|---|
| 0x01 | `SELECTION` | selected; **not saved**: Altium Designer 26 clears it on save (set in some files) |
| 0x02 | `POLYGONOUTLINE` | polygon outline: on polygon-owned tracks/arcs that form the pour outline |
| 0x04 | `LOCKED`, inverted | set = unlocked; clear = locked |
| 0x08 | `USERROUTED` | user routed; set on every record except teardrops |
| 0x10 | `TEARDROP` | teardrop (tracks, arcs, regions; flags1 0x14 / 0x1C) |
| 0x20 | `TENTINGTOP` | tented top (pads, vias; on tracks only `TENTING=TRUE` is exported) |
| 0x40 | `TENTINGBOTTOM` | tented bottom (pads, vias); ASCII `TENTING` = TRUE when either bit is set |
| 0x80 | `TESTPOINT_TOP` | fabrication test point top (pads, vias, tracks) |

A fabrication test point bottom is flags2 0x01 (§6.11; pads: u16 bit 0x0100). Altium Designer 26 writes test points
locked (top: flags1 0x88; bottom: flags1 0x08 + flags2 0x01). On a top-layer track either test-point side is
stored as 0x80 (`TESTPOINT_TOP`) (NOTE: the side probably follows the track's layer). Assembly test
points are separate bytes (pads 118/119, vias 207/208).

In pads the flags are a **u16** at offsets 1–2 (§6.16.2), with 0x0100 = fabrication test point bottom. Usual values:
0x0C (unlocked, user routed); 0x08 (locked); 0x0E (polygon outline); vias 0x6C (tented both sides). Known values
on tracks: 0x00, 0x04, 0x08, 0x09, 0x0C, 0x0D, 0x0E, 0x14, 0x15, 0x18, 0x1C; arcs 0x08, 0x09, 0x0C, 0x0D, 0x0E, 0x14,
0x15, 0x1C; fills 0x08, 0x0C, 0x0D. NOTE: The bit masks of Altium Designer's scripting interface describe an in-memory
word and do not match these bytes.

### 6.12 `Tracks6` (type 4)

One block per record. Block length by era: 41 (A1, older), 45 (later A1 – A3, adds the V7 layer), 49 (A3 late
– A6, adds the keep-out restriction byte). Writers SHOULD write 49. Field names in capitals are Altium's ASCII keys
(Appendix C). Altium Designer 26 writes 49 and upgrades 41- and 45-byte records by appending the missing fields, the
old bytes kept as a prefix.

| Offset | Size | Type | Field | Meaning |
|---|---|---|---|---|
| 0 | 13 | | header | §6.11 (`LAYER` byte 0, `LOCKED` = flags1 bit 0x04 inverted, `NET` u16 at 3, `COMPONENT` u16 at 7) |
| 13 | 4 | i32 | `X1` | start X |
| 17 | 4 | i32 | `Y1` | start Y |
| 21 | 4 | i32 | `X2` | end X |
| 25 | 4 | i32 | `Y2` | end Y |
| 29 | 4 | i32 | `WIDTH` | ≥ 0 |
| 33 | 2 | u16 | `SUBPOLYINDEX` | sub-polygon index of a polygon-owned track (§7.6); 0 when not polygon-owned; 0 in 41-byte records |
| 35 | 1 | u8 | `SELECTIONMEMORYFLAGS` | selection memories holding the object (NOTE: probably bit *n* = PCB selection memory *n* + 1 of 8); usually 0; any value 0–255 may occur; kept on re-save, ASCII key `SELECTIONMEMORYFLAGS`. Writers write 0 |
| 36 | 4 | u32 | `UNIONINDEX` | union index (§5.5), 0 = none; a full u32 (high word 0x0010 occurs) |
| 40 | 1 | u8 | reserved | 0 |
| 41 | 4 | u32 | `LAYER_V7` | V7 layer id consistent with byte 0 (§5.7.2), except CONNECT on polygon children (§5.7.1); the low byte is the mechanical layer number for `MECHANICAL17` … `36`; length ≥ 45 |
| 45 | 1 | u8 | `KEEPOUTRESTRICTIONS` | only meaningful when flags2 = 2; Σ 1 << `TKeepoutObj`: 0x01 via, 0x02 track, 0x04 copper, 0x08 SMD pad, 0x10 TH pad (A.15); 0x1F = all; 0 = none (flags2 stays 2); length ≥ 49 |
| 46 | 3 | | reserved | 0 |

* Keep-out tracks are on the Keep-Out layer (56) or on signal layers (layer-specific keep-outs). When the
  restriction byte is absent (41/45) and flags2 = 2, all restrictions apply (Altium Designer 26 writes
  0x1F when it upgrades such a track). On re-save Altium also clears the net of some keep-out tracks to 0xFFFF.
* Byte 44 (top byte of the V7 id) is always 0x01; it is not a flag.
* Polygon-owned tracks (hatch lines, pour outline) have net 0xFFFF; their net is the polygon's (§7.6).

### 6.13 `Arcs6` (type 1)

Block length: 52 (A1), 56 (+ V7 layer), 60 (+ keep-out byte). Writers SHOULD write 60. Altium Designer 26
writes 60, upgrading 52/56 by appending.

| Offset | Size | Type | Field | Meaning |
|---|---|---|---|---|
| 0 | 13 | | header | §6.11 |
| 13 | 4 | i32 | `LOCATION.X` | centre X |
| 17 | 4 | i32 | `LOCATION.Y` | centre Y |
| 21 | 4 | i32 | `RADIUS` | **signed**: Altium Designer 26 loads and keeps negative radii, neither clamped nor dropped (ASCII e.g. `RADIUS=-100mil`). Negative values occur in some A5 files: exact negatives on 180° arcs and very large negative radii with very small sweeps. How Altium Designer draws a negative radius is not specified. Writers SHOULD write r > 0 |
| 25 | 8 | f64 | `STARTANGLE` | degrees, [0, 360] |
| 33 | 8 | f64 | `ENDANGLE` | degrees, [0, 360]; sweep counter-clockwise from start; full circle 0 → 360 (§7.2) |
| 41 | 4 | i32 | `WIDTH` | ≥ 0 |
| 45 | 2 | u16 | `SUBPOLYINDEX` | as Tracks6 offset 33 |
| 47 | 1 | u8 | `SELECTIONMEMORYFLAGS` | as Tracks6 offset 35 |
| 48 | 4 | u32 | `UNIONINDEX` | union index. In 52-byte records too the fields at 45 and 48 are `SUBPOLYINDEX` and `UNIONINDEX`: in A1 records with non-zero bytes 44–51 usually only byte 45 is set (polygon-owned arcs with flags 0x0E and a valid polygon index), sometimes only byte 48; Altium Designer 26 keeps zeros there when it upgrades a 52-byte arc |
| 52 | 4 | u32 | `LAYER_V7` | length ≥ 56; CONNECT on polygon children possible (§5.7.1) |
| 56 | 1 | u8 | `KEEPOUTRESTRICTIONS` | as Tracks6 offset 45; length ≥ 60 |
| 57 | 3 | | reserved | 0 |

Polygon-owned arcs have flags1 0x0E (polygon outline) or, in some files, 0x14, and net 0xFFFF.

### 6.14 `Fills6` (type 6)

Block length: 42, 46 (+ V7), 50 (+ keep-out). Writers SHOULD write 50. Altium Designer 26 writes 50,
upgrading 42/46 by appending.

| Offset | Size | Type | Field | Meaning |
|---|---|---|---|---|
| 0 | 13 | | header | §6.11; polygon always 0xFFFF |
| 13 | 4 | i32 | `X1` | corner 1 X (lower left) |
| 17 | 4 | i32 | `Y1` | corner 1 Y |
| 21 | 4 | i32 | `X2` | corner 2 X (upper right); x1 ≤ x2 and y1 ≤ y2 always |
| 25 | 4 | i32 | `Y2` | corner 2 Y |
| 29 | 8 | f64 | `ROTATION` | degrees, [0, 360]; the centre of rotation is not specified (§7.9) |
| 37 | 1 | u8 | reserved | 0 |
| 38 | 4 | u32 | `UNIONINDEX` | union index |
| 42 | 4 | u32 | `LAYER_V7` | length ≥ 46 |
| 46 | 1 | u8 | `KEEPOUTRESTRICTIONS` | as Tracks6 offset 45; length ≥ 50 |
| 47 | 3 | | reserved | 0 |

### 6.15 `Vias6` (type 3)

One block per record. The block has a fixed part and, from the late-A3 era on, a variable tail of sections; its length
varies per record (74 … 1 608 bytes). Writers SHOULD write the A5/A6 layout (e.g. 321 bytes for a
simple via, §8.2).

Altium Designer 26 writes only the full A6 layout: length = 246 + 8 + 9 ×
stack rows + 46 + 8 + 30 × plane-connection rows + 13, i.e. 321 (no rows), 330 (one stack row), 351 (one
plane-connection row), 357 (four stack rows), 618 (33 stack rows). It never writes the shorter lengths of the table
below; it upgrades them on re-save (template block to 42 bytes, plane-connection rows to 30, final block to 9).

| Length | Era | Content |
|---|---|---|
| 74 | A1 (oldest) | offsets 0–73: simple via only |
| 203 | A1 (Summer 09) | + mode + 32 diameters |
| 209 | A2–A3 | + V7 layer + bytes 207–208 |
| 241 | A2–A3 | + per-layer flags 209–240 |
| 246 | A3 | + separate bottom mask flag and value (offsets 241–245); no variable tail |
| 263, 281 | A3 (rare) | 246 + a stack table only (§6.15.3 section 1): 263 = 246 + 8 + 1 row × 9, 281 = 246 + 8 + 3 rows × 9 (NOTE: derived from the lengths; the template block is absent) |
| 291 … 1 608 | A3 – A6 | + variable tail (§6.15.3) |

#### 6.15.1 Fixed part (offsets 0–206)

| Offset | Size | Type | Field | Meaning |
|---|---|---|---|---|
| 0 | 13 | | header | §6.11; layer always 74; polygon 0xFFFF; bytes 9–12 0xFFFFFFFF |
| 13 | 4 | i32 | `X` | centre X |
| 17 | 4 | i32 | `Y` | centre Y |
| 21 | 4 | i32 | `DIAMETER` | land diameter (simple mode); ≥ hole; in full-stack mode the top-layer size |
| 25 | 4 | i32 | `HOLESIZE` | drill diameter; > 0 except in rare vias without a drill (blind or test vias) |
| 29 | 1 | u8 | `STARTLAYER` | V6 layer of one end of the span |
| 30 | 1 | u8 | `ENDLAYER` | V6 layer of the other end; not always greater than start (e.g. 39 → 3); 2 for a blind via Top–Mid 1 |
| 31 | 1 | u8 | `CCS` | cached plane connect style, `TPlaneConnectionStyle` (0 no connect, 1 `Relief`, 2 `Direct`) |
| 32 | 4 | i32 | `CCW` | cached relief conductor width |
| 36 | 2 | i16 | `CEN` | relief entries: 4; rarely 2 or 0 |
| 38 | 4 | i32 | `CAG` | cached relief air gap |
| 42 | 4 | i32 | `CPR` | cached power-plane relief expansion; equals the PlaneConnect rule expansion |
| 46 | 4 | i32 | `CPC` | cached power-plane clearance |
| 50 | 4 | i32 | `CPE` | paste mask expansion; non-zero only with cache state 65 = 2 (rare exceptions) |
| 54 | 4 | i32 | `CSE` | solder mask expansion, top (front); equals the SolderMaskExpansion rule value in rule mode |
| 58 | 1 | u8 | `CPL` | bitmask of the internal planes the via connects to: bit 0 = Internal Plane 1, bit 1 = Internal Plane 2 …, set when the plane or split-plane piece under the via carries the via's net, whatever the connect style. Recomputed on load and save; 0 without a net or outside the plane area; same field as pad offset 94 |
| 59 | 1 | u8 | reserved | 0 |
| 60 | 1 | u8 | `CCSV` | cache state of the plane connect style (`TCacheState`, A.12: 0 invalid, 1 valid from rule, 2 manual); 1 for an object on a plane's net when the board has a plane |
| 61 | 1 | u8 | `CCWV` | cache state of the relief conductor width |
| 62 | 1 | u8 | `CENV` | cache state of the relief entries |
| 63 | 1 | u8 | `CAGV` | cache state of the relief air gap (pad 99 = 1 with `CAGV=1`) |
| 64 | 1 | u8 | `CPRV` | cache state of the power-plane relief expansion (pad 100) |
| 65 | 1 | u8 | `CPEV` | cache state of the paste mask expansion: 2 exactly when a manual paste value is set |
| 66 | 1 | u8 | `CSEV` | cache state of the solder mask expansion = `SOLDERMASKEXPANSIONMODE` (1 `Rule`, 2 `Manual`) |
| 67 | 1 | u8 | `CPCV` | cache state of the power-plane clearance (pad 103; 0 on a board without planes); 0 → 1 in some vias on re-save; "expansion from hole edge" is in the template block flag instead (§6.15.3) |
| 68 | 1 | u8 | `CPLV` | cache state of `CPL`: 1 exactly when the object is on a net and the board has at least one internal plane, independent of `CCSV` (`CCSV` 0 with `CPLV` 1 occurs) |
| 69 | 1 | u8 | `SELECTIONMEMORYFLAGS` | as Tracks6 offset 35 |
| 70 | 4 | u32 | `UNIONINDEX` | union index; byte 72 = 0x10 → via-stitching union, 0x20 → via-shielding union |
| 74 | 1 | u8 | mode | `TPadMode` (A.12): 0 simple, 1 top-middle-bottom, 2 full stack; length ≥ 75 |
| 75 | 128 | i32 × 32 | diameters | per copper layer: [0] top, [1..30] mid 1–30, [31] bottom; in simple mode all equal the diameter (0 for unused mid layers in some records); in mode 1 they carry the top/middle/bottom sizes and the stack table has no rows |
| 203 | 4 | u32 | v7_layer | 0x0103000F (Multi-Layer) |

The cache is a snapshot of what Altium had computed when it saved, not a copy of every rule: with a Relief rule the
via relief width, entries and air gap stay uncached (state 0), and on load Altium recomputes the plane part.
Connect style or relief values stored in the cache record do not
persist (state 0 after save), unlike the mask expansions (state 2). The run 31–68 is the pad/via rule cache; the same run appears in pads at offset + 36 (§6.16.3). Conductor width
comes before air gap: vias with `CCW=8mil`, `CAG=10mil` store 80 000 at 32 and 100 000 at 38.

#### 6.15.2 Tail flags (offsets 207–245)

| Offset | Size | Type | Field | Meaning |
|---|---|---|---|---|
| 207 | 1 | u8 | `ASSYTESTPOINT_TOP` | assembly test point top (1) |
| 208 | 1 | u8 | `ASSYTESTPOINT_BOTTOM` | assembly test point bottom (1) |
| 209 | 32 | u8 × 32 | `REMOVEDPADS` | per copper layer, indexed like the diameters ([0] top, [k] Mid k, [31] bottom), each 0 or 1: the ASCII `REMOVEDPADS` layer list (V7 ids 0x01000001 + k, bottom 0x0100FFFF); non-zero exactly when the stack table has rows; index 0 never set; typical sets {1}, {1,2}, {1–4} (NOTE: probably unused pads removed on inner layers) |
| 241 | 1 | u8 | `CUSE` | separate bottom solder mask: 1 = bottom expansion at 242 used; 0 = linked (bottom = top) |
| 242 | 4 | i32 | `CSB` | solder mask expansion, bottom |

#### 6.15.3 Variable tail (from offset 246)

A sequence of sections; each present section is complete; newer releases append sections:

1. **Stack table**: `u32 count`, `u32 row_size` (9; 0 when count = 0), then `count` rows of
   `{u32 v7_layer, i32 size, u8 flag}`. Rows: 0x01000001 top, 0x0100000N Mid N−1 (0x01000002 Mid 1, 0x01000003 Mid 2, …, 0x0100001F Mid 30), 0x0100FFFF bottom (full-stack and
   top-middle-bottom vias), preceded by a row with id 0x01800004 whose size equals the via diameter when present (§5.7.2).
   Mode-2 vias carry 1–33 rows; many mode-0 vias carry only the 0x01800004 row (rarely a
   copper row 0x0100001F comes first instead). Flag byte 0 or 1: 1 = the via's pad is **removed** on that layer (ASCII
   `REMOVEDPADS`, below). Altium Designer 26: a mode-1 via has
   no rows (its sizes are at 75); a new mode-2 via lists the 0x01800004 base row (the size used for every unlisted
   layer) and then only the layers whose size differs, not in layer order (e.g. 0x01800004, 0x0100FFFF, 0x01000001,
   0x01000002); a re-saved full-stack via keeps its 33 rows (0x01800004, 0x01000001, 0x0100FFFF, 0x0100001F … 0x01000002).
   Rows are in neither layer order nor the order the sizes were set (e.g. base, bottom, Mid 4, Mid 3, Mid 2, top,
   Mid 1): readers MUST NOT assume an order. A via that differs only on inner layers keeps its short table on re-save; one whose top size also differs
   from the base is re-saved with the full 33 rows, unused layers at the base size (NOTE: the trigger is probably
   "top ≠ base"). Altium writes the flag byte as 0 by default; a stored 1 is kept and shows as
   `REMOVEDPADS=SerializeLayerHash.Version=2,ClassName=CustomLayerHash,<V7 id in decimal>=1,` (e.g. `25165828` for
   0x01800004, `16842751` for the bottom layer). A row with id 0x01800006 in place of the
   0x01800004 row is kept with size 0, and a new 0x01800004 row is inserted (the table is re-saved with 33 rows).
2. **Template block**: `u32 len` (33, 41, 42 or 45), then `u8 flag`, `GUID template_id`, `GUID library_id`,
   [`i32 hole_tolerance_positive`, `i32 hole_tolerance_negative`] (len ≥ 41), then `u8 extra` (len 42) or `u32 extra`
   (len 45). `library_id` equals a `PADVIALIBRARY.LIBRARYID` of `PadViaLibrary`/`PadViaLibraryCache`; `template_id` is
   often not found among the cached templates (§6.27). Hole tolerance 0x7FFFFFFF = not set. `extra` is usually 0. Altium Designer 26 always writes len 42; `flag` = 1 when the solder mask expansion is measured
   from the hole edge (ASCII `SOLDERMASKEXPANSIONFROMHOLEEDGE`); the template GUID is **regenerated on every save**,
   shared by vias with the same template (a manual mask expansion or the hole-edge option gives a new template, a
   manual paste expansion does not); the library GUID is kept; offset 33 (block-relative, after the length) is
   `HOLEPOSITIVETOLERANCE` and 37 `HOLENEGATIVETOLERANCE` (+1 / −2 mil stored as 10 000 / 20 000); `extra` = 0.
3. **Plane-connection table** (static ≥ 33): `u32 count`, `u32 row_size` (23, 24, 29 or 30 by era; written even when
   count = 0), then rows of the thermal-relief entry of §6.16.6, whose first field is the **V6 layer**.
   Full-stack vias carry up to 33 rows. Altium Designer 26 writes row size 30.
4. **Final block**: `u32 len` (4, 8 or 9) + bytes; len 9 typically `00000000 00000000 01`. Same structure as the pad's
   extension block (§6.16.5): `u32`, `f32` (propagation delay), `u8 1` (NOTE: field names informative). Altium Designer 26
   writes `09 00 00 00` + 8 × `00` + `01` in every via.

Section presence: static count 27 → stack table + template block (len 33) (some records stop after the stack
count/size); 29 → template len 41; 31–33 → template len 42 and, from 33, sections 3–4; 34 → all four.

#### 6.15.4 Via unique ids

Vias carry no inline unique id and no `UniqueIDPrimitiveInformation` record.

### 6.16 `Pads6` (type 2)

Altium Designer 26 writes `Pads6` grouped by layer (top, bottom, multi-layer: runs of layer byte 1, 32, 74), keeping
the order within a layer; a pad moved to another layer moves to the end of that layer's run.
A file whose pads are already grouped this way keeps its pad order. Vias are not reordered. Readers MUST NOT
rely on pad record indices surviving a save by Altium.

A pad whose X and Y size on its own layer (top: offsets 21/25, bottom: 37/41; multi-layer pads: not specified) are both 0
is dropped silently on load, with `UniqueIDPrimitiveInformation`, `PadViaCacheLibraryLinksSection` and
`PrimitiveGuids` adjusted; one zero dimension, or zeros on other layers, are kept. Such pads occur in some
files. Writers MUST NOT write such a pad.

#### 6.16.1 Record framing

A pad record is `[u8 2]` followed by six blocks:

| Block | Length | Content |
|---|---|---|
| 0 | 1 + *n* | `NAME`: designator, `ps` (ANSI); may be empty |
| 1 | 1 + *n* | `SWAPID_PAD`, `ps`: pad swap id; usually `00` (empty) |
| 2 | 1 + *n* | `ps`: `SWAPID_GATE` (the part swap id) + `\|&\|` + the owner part id (`OwnerPart_ID`) as decimal digits; usually `04 7C 26 7C 30` = `\|&\|0` |
| 3 | 1 + *n* | `SWAPPEDPADNAME`, `ps`; usually `00` (empty); in rare old files equal to the designator |
| 4 | 110 … 296 | main block (§6.16.2–6.16.5) |
| 5 | 0 or ≥ 596 | size-and-shape block (§6.16.7) |

Designators are unique within a component in most but not all components. Blocks 1–3 hold the pad swap id
(`\x01A`), the part swap id + owner part id (`\x05B|&|0`, `\x04|&|2`) and the swapped pad name (`\x02Z9`). The ASCII form writes block 2 literally after `SWAPID_GATE=` (§2.7); ASCII
`GATEID` stays 0. The designator is 8-bit only: Altium Designer 26 stores the best-fit conversion of a Unicode name to
the ANSI code page (`NAME_Ω_1` → `NAME_O_1`) with no twin and no `WideStrings6` entry, in the binary and
the ASCII form, so characters outside the code page are lost on save.

#### 6.16.2 Main block, offsets 0–62 (all lengths)

| Offset | Size | Type | Field | Meaning |
|---|---|---|---|---|
| 0 | 1 | u8 | layer | V6 layer: 1 top, 32 bottom, 74 multi-layer (through-hole), mechanical, overlay, paste, solder, mid layers; agrees with the V7 id at 114 |
| 1 | 2 | u16 | flags | 0x0004 unlocked (clear = locked); 0x0008 user routed; 0x0020 tented top; 0x0040 tented bottom; 0x0080 fabrication test point top; 0x0100 fabrication test point bottom; 0x0001 selected (not saved); 0x0010 meaning not specified. Usual 0x000C. Fabrication test-point pads are always locked (§6.11.1) |
| 3 | 2 | u16 | net | `Nets6` index, 0xFFFF none |
| 5 | 2 | u16 | polygon | always 0xFFFF |
| 7 | 2 | u16 | component | `Components6` index, 0xFFFF free pad |
| 9 | 4 | u32 | reserved | always 0xFFFFFFFF |
| 13 | 4 | i32 | `X` | absolute position X |
| 17 | 4 | i32 | `Y` | absolute position Y |
| 21 | 4 | i32 | `XSIZE` (top) | top X size |
| 25 | 4 | i32 | `YSIZE` (top) | top Y size |
| 29 | 4 | i32 | `XSIZE` (mid) | equals top in simple mode |
| 33 | 4 | i32 | `YSIZE` (mid) | |
| 37 | 4 | i32 | `XSIZE` (bottom) | equals top in simple mode (a few pads keep stale per-side sizes; the mode governs) |
| 41 | 4 | i32 | `YSIZE` (bottom) | |
| 45 | 4 | i32 | `HOLESIZE` | > 0 on nearly all multi-layer pads; some non-multi-layer pads keep a hole size |
| 49 | 1 | u8 | `SHAPE` (top) | `TShape` (A.12): 1 round, 2 rectangular, 3 octagonal; **a rounded rectangle is stored as 1 here** (ASCII `ROUNDEDRECTANGLE` → 1) and as 9 in block 5 (§6.16.7) |
| 50 | 1 | u8 | mid_shape | as 49; differs only in top-middle-bottom pads |
| 51 | 1 | u8 | bottom_shape | as 49 |
| 52 | 8 | f64 | `ROTATION` | degrees, absolute (component rotation included); normally [0, 360), negative values occur (§4.3) |
| 60 | 1 | u8 | `PLATED` | 1 / 0; other non-zero values (116) occur: treat non-zero as plated |
| 61 | 1 | u8 | `DAISYCHAIN` | pad electrical type: 0 `Load`, 1 `Terminator`, 2 `Source` |
| 62 | 1 | u8 | `PADMODE` | `TPadMode` (A.12): 0 simple, 1 top-middle-bottom (local stack), 2 full stack (external stack); mode 2 usually has a block-5 entry table of ≥ 32 entries, but some mode-2 pads have 2, 3 or 4 entries and a few have no block 5 (§6.16.7). Altium Designer 26 writes a mode-1 pad with **no block 5** (its three sizes at 21–41, shapes at 49–51) and a mode-2 pad with the base entry plus the differing layers |

#### 6.16.3 Main block, offsets 63–125 (lengths ≥ 110 / 114 / 120 / 125)

Offsets 67–104 are the rule cache, stored packed, with the `CPL` byte and a zero byte (94–95) between the values and
the cache-state bytes. The same run appears in vias at offset − 36 (§6.15.1). ASCII key names: Appendix C.

| Offset | Size | Type | Field | Meaning |
|---|---|---|---|---|
| 63 | 4 | | reserved | 0 |
| 67 | 1 | u8 | `CCS` | cached plane connection style, `TPlaneConnectionStyle` (A.12): 0 no connect, 1 relief, 2 direct (ASCII `Relief` → 1, `Direct` → 2) |
| 68 | 4 | i32 | `CCW` | relief conductor width (pads with `CCW=27.5591mil`, `CAG=10mil` store 275 591 at 68, 100 000 at 74) |
| 72 | 2 | i16 | `CEN` | relief entries: 4; rarely 2 or 0 |
| 74 | 4 | i32 | `CAG` | relief air gap |
| 78 | 4 | i32 | `CPR` | power-plane relief expansion |
| 82 | 4 | i32 | `CPC` | power-plane clearance |
| 86 | 4 | i32 | `CPE` | paste mask expansion = `PASTEMASKEXPANSION_MANUAL` in manual mode; value for the mode at 101; "no opening" values §6.16.8 |
| 90 | 4 | i32 | `CSE` | solder mask expansion, top; in rule mode the rule result |
| 94 | 1 | u8 | `CPL` | bitmask of the internal planes the pad connects to, as via offset 58; recomputed on load and save |
| 95 | 1 | u8 | reserved | mostly 0 (0 in new Altium Designer 26 pads); a stale 1 is kept on re-save, with no ASCII key, but is cleared when the pad's cache states are refreshed. No visible meaning; writers write 0 |
| 96 | 1 | u8 | `CCSV` | cache state (`TCacheState`, A.12) of the plane connect style; separate from 104 (they differ in a pad on a plane's net whose style is not cached) |
| 97 | 1 | u8 | `CCWV` | cache state of the relief conductor width (NOTE: assignment by field order). When Altium Designer 26 re-opens and saves a board it sets the cache states 96–104 of plane-connected pads to 1, overwriting stored values |
| 98 | 1 | u8 | `CENV` | cache state of the relief entries (NOTE: assignment by field order, as 97) |
| 99 | 1 | u8 | `CAGV` | cache state of the relief air gap: 1 in a default-rule pad with `CAGV=1`, `CAG=10mil` |
| 100 | 1 | u8 | `CPRV` | cache state of the power-plane relief expansion: 1 exactly in the pads with `CPRV=1` |
| 101 | 1 | u8 | `CPEV` = `PASTEMASKEXPANSIONMODE` | 0 none, 1 rule, 2 manual (`TMaskExpansionMode`, same numbers as `TCacheState`); with 0 the value at 86 is 0 (some pads keep a stale value) |
| 102 | 1 | u8 | `CSEV` = `SOLDERMASKEXPANSIONMODE` | as 101 |
| 103 | 1 | u8 | `CPCV` | cache state of the power-plane clearance; Altium Designer 26 sets it to 1 on some new pads (a cache artefact) |
| 104 | 1 | u8 | `CPLV` | cache state of `CPL`: 1 exactly when the pad is on a net and the board has an internal plane |
| 105 | 1 | u8 | `SELECTIONMEMORYFLAGS` | as Tracks6 offset 35 |
| 106 | 4 | u32 | `UNIONINDEX` | union index (§5.5), 0 = none |
| 110 | 2 | i16 | `PADJUMPERID` | 0 = not a jumper; otherwise the jumper id (pads with the same id are connected as a jumper) |
| 112 | 2 | | reserved | 0 |
| 114 | 4 | u32 | v7_layer | V7 id consistent with byte 0 (multi-layer 0x0103000F) |
| 118 | 1 | u8 | `ASSYTESTPOINT_TOP` | assembly test point top, 0/1 |
| 119 | 1 | u8 | `ASSYTESTPOINT_BOTTOM` | assembly test point bottom, 0/1 |
| 120 | 1 | u8 | `CUSE` | separate bottom solder mask: 1 = bottom expansion at 121 used; 0 = linked (121 = 90 then). Not a custom-shape flag. Altium Designer 26 reads it so: with 0 the value at 121 is ignored and rewritten as the top value (90); with 1 it is used. A writer that sets 1 gets the value at 121 on the bottom side |
| 121 | 4 | i32 | `CSB` | solder mask expansion, bottom (ASCII `CSE` carries the top value; the two are usually equal) |
| 125 | 1 | u8 | `SOLDERMASKEXPANSIONFROMHOLEEDGE` | 1: solder mask expansion measured from the hole edge |

Length 120 ends after offset 119; length 125 after 124.

#### 6.16.4 Main block, offsets 126–171 (lengths ≥ 158 / 170 / 171)

| Offset | Size | Type | Field | Meaning |
|---|---|---|---|---|
| 126 | 16 | GUID | template_id | pad/via template id; version-4 GUID; found as `TEMPLATE.TEMPLATEID` in `PadViaLibraryCache` where the cache holds templates; shared by all pads of one template. Altium Designer 26 **regenerates it on every save**; pads with an identical stack share it whatever their rotation and layer, a non-plated or different-hole pad gets another |
| 142 | 16 | GUID | library_id | equals `PADVIALIBRARY.LIBRARYID` of `PadViaLibrary(Cache)`; for new pads the `PadViaLibraryCache` `LIBRARYID` |
| 158 | 4 | i32 | pad_to_die_length | usually 0 (NOTE: field name informative) |
| 162 | 4 | i32 | `HOLEPOSITIVETOLERANCE` | 0x7FFFFFFF = unset; +3 mil stored as 30 000 |
| 166 | 4 | i32 | `HOLENEGATIVETOLERANCE` | 0x7FFFFFFF = unset; −4 mil stored as 40 000 (magnitude) |
| 170 | 1 | u8 | reserved | usually 0; other values occur, mostly in A3/A4 171-byte blocks; stale: Altium Designer 26 clears non-zero values on re-save, when it upgrades the blocks and on new pads. Writers write 0 |
| 171 | 1 | u8 | extension present | 1 in every block ≥ 180 |

#### 6.16.5 Main block extension (lengths ≥ 180)

Lengths ≥ 180 are 176 + *N* (+ 4 + *K* × stride). *N* is a property of the file, set by the release that saved it,
not of the footprint's origin: in a file with static count 34 every pad has the same *N*, and files with static
count 33 have *N* = 4. Known values of *N* are 4, 8, 9, 10, 18 and 26, in the order in which successive releases
introduced them. Known main-block lengths: 110, 114, 120, 125, 158, 170, 171, 180, 184, 185, 186, 194, 202, 207,
211–213, 221, 222, 227, 228, 236, 256, 258, 288, 296 (e.g. 296 = 176 + 26 + 4 + 3 × 30); the list is open-ended and
the framing rule decodes every one.

| Offset | Size | Type | Field | Meaning |
|---|---|---|---|---|
| 172 | 4 | u32 | N | extension length in bytes from 176: 4, 8, 9, 10, 18, 26; Altium Designer 26 always writes 26 (main block 202, or 236 with one thermal entry) |
| 176 | 4 | u32 | K | thermal-relief entry count: 0, 1, 2, 3 |
| 180 | 4 | f32 | pad_to_die_delay | single precision; equals the f64 at 194 where present; N ≥ 8 (NOTE: field name informative) |
| 184 | 1 | u8 | reserved/unknown | 1 in pads with N ≥ 9; same constant as byte 8 of the via final block (§6.15.3) |
| 185 | 1 | u8 | paste_flags | usually 3; also 0, 1, 5, 7, 27 (NOTE: the bits probably mean 0x01 flag saved, 0x02 paste enabled, 0x04 use percentage, 0x08/0x10 top/bottom paste of a through-hole pad); N ≥ 10. Altium Designer 26 writes 3 for SMD pads (top or bottom) and 1 for through-hole pads, independent of the paste expansion mode; 3 also for a through-hole pad with a manual paste expansion and bottom paste disabled (ASCII `CPEE=TRUE`); 0 in old pads becomes 3 or 1 on re-save. Altium Designer 26 ignores this byte on load: whatever its bits, an SMD pad still reads `PasteMaskEnabled` TRUE and the byte is re-saved as 3 or 1 with no ASCII change; a through-hole pad with `CPEE=TRUE` and byte 1 is re-saved without `CPEE`. The byte is derived from the pad on save, not stored state. Writers SHOULD write 3 (SMD) or 1 (through-hole) |
| 186 | 8 | f64 | paste_percent | known values: 0.0, −100.0, 3.0; N ≥ 18. Altium Designer 26 ignores it on load and writes 0.0. Writers SHOULD write 0.0 |
| 194 | 8 | f64 | pad_to_die_delay | seconds; N = 26 (NOTE: field name informative) |
| 176 + N | 4 | u32 | stride | thermal entry size: 23, 24, 29, 30; only if K > 0 |
| 180 + N | K × stride | | thermal-relief entries | §6.16.6; the block ends exactly after the last entry |

The via's final block (§6.15.3) has the same 4/8/9-byte content as the first bytes of this extension; in the pad the
first u32 is the thermal entry count, in the via it is not.

#### 6.16.6 Thermal-relief entry (pads and vias)

A u32 layer followed by the thermal-relief fields; a 23-byte stride = 4 + 1 + 1 + 4 + 4 + 1 + 4 + 4. Altium Designer
26 writes stride 30 in pads and vias (upgrading 23/24); the ASCII key names are
`THERMALPROFILE…1` for the first row and `THERMALPROFILESCOUNT` = number of rows.

| Offset | Size | Type | Field | Meaning |
|---|---|---|---|---|
| 0 | 4 | u32 | `THERMALPROFILELAYER1` | **V6 layer**: 0 (`UNKNOWN` = all; usual), or a layer such as 1, 2, 3, 32 (`BOTTOM`), 74 (multi-layer) |
| 4 | 1 | u8 | defined_type | 1 (`TThermalReliefDefinedType`; NOTE: probably 0 rule, 1 user, 2 default); ASCII `THERMALPROFILEDEFINEDTYPE1=User type profile` |
| 5 | 1 | u8 | `THERMALPROFILECONNECTSTYLE1` | `TPlaneConnectStyle` (A.12): **0 `Relief`, 1 `Direct`**; NOTE: 2 is probably no connect |
| 6 | 4 | i32 | `THERMALPROFILEAIRGAPWIDTH1` | air gap (10 mil → 100 000) |
| 10 | 4 | i32 | `THERMALPROFILECONDUCTORWIDTH1` | conductor width (20 mil → 200 000) |
| 14 | 1 | u8 | `THERMALPROFILEROTATION1` | `TPolygonReliefAngle` (A.7): 0 45° (`45 Angle`), 1 90° (`90 Angle`); usually 1. Altium Designer 26 re-saves 2 (0°) as 1 and 3 (135°) as 0, i.e. folded onto the equivalent four-spoke angle |
| 15 | 4 | u32 | `THERMALPROFILEENTRIES1` | spokes: 4, 2 |
| 19 | 4 | i32 | `THERMALPROFILEEXPANSION1` | expansion |
| 23 | 1 | u8 | reserved | stride ≥ 24; 0 in every row of Altium Designer 26 output; a stored 1 is kept byte-identical with no ASCII key |
| 24 | 4 | i32 | reserved | stride ≥ 29; 150 000 (15 mil, `F0 49 02 00`) typical; other values are kept with no ASCII key or other effect |
| 28 | 1 | u8 | reserved | stride ≥ 29; 0; a stored 1 is kept, no ASCII key |
| 29 | 1 | u8 | reserved | stride 30; 0; a stored 1 is kept, no ASCII key |

Note: the two style enumerations differ — the cache byte (pad 67, via 31) uses `TPlaneConnectionStyle` (0 no connect,
1 relief, 2 direct), the thermal entry uses `TPlaneConnectStyle` (0 relief, 1 direct, 2 no connect).

#### 6.16.7 Size-and-shape block (block 5)

Length 0 for most pads; 596 or 628 in older files (Altium Designer 7 – 14), 651 and longer from Altium Designer 15.
Every length ≥ 628 is 636 + 15 × entry count (e.g. 651, 666, 681, 696, 711, 876, 1 086, 1 131); the set is
open-ended. When
present it holds: every rounded-rectangle pad (the only place shape 9 is kept), every square or slot hole, every pad
with a copper offset, and every full-stack pad whose layers differ. Top-middle-bottom pads in older files whose
layers differ usually have block 5 too, but Altium Designer 26 writes a new top-middle-bottom pad without
block 5, its sizes and shapes being in the main block; readers MUST take mode-1 sizes from the main block when
block 5 is absent.

Altium Designer 26 writes block 5 only as 0 or ≥ 651 bytes: on re-save 596/628/681 become 651, 696 becomes
1 146, 1 116 becomes 1 131, and 651, 666, 711, 1 131, 1 146 are kept. A pad whose drill type is not 0 but that has no
block 5 loses the drill type in the binary file (the ASCII form keeps `DRILLTYPE`; `DrillManager` lists it as 0).
A drill type given in block 5 is read (the pad shows `DRILLTYPE=2`), but Altium does not write block 5 for the
drill type alone: the binary re-save drops block 5 and with it the drill type (an ASCII save before the reopen
still shows it), so it is lost at the next reopen; a slot pad written without block 5 loads as a round hole of the
slot width. `DrillManager` does not carry the pad drill type (§6.39).

| Offset | Size | Type | Field | Meaning |
|---|---|---|---|---|
| 0 | 116 | i32 × 29 | inner_x_sizes | X size per inner layer (Mid 2 … Mid 30); equal to the mid size except in full-stack pads |
| 116 | 116 | i32 × 29 | inner_y_sizes | Y size per inner layer |
| 232 | 29 | u8 × 29 | inner_shapes | shape per inner layer |
| 261 | 1 | u8 | `DRILLTYPE` | 0 (usual), 1, 2, 3 (`TDrillType`, A.12) |
| 262 | 1 | u8 | `HOLETYPE` | `TExtendedHoleType` (A.12): 0 round, 1 square, 2 slot; leftovers on SMD pads occur |
| 263 | 4 | i32 | `HOLEWIDTH` | slot length (> hole size, which is the slot width); 0 on leftovers (a 70 mil slot stores 700 000) |
| 267 | 8 | f64 | `HOLEROTATION` | degrees (30 for a rotated slot or square hole) |
| 275 | 128 | i32 × 32 | `PADXOFFSET0` … `PADXOFFSET31` | copper offset X from the hole, per copper layer ([0] top … [31] bottom); setting the top offset in Altium Designer sets all 32 |
| 403 | 128 | i32 × 32 | `PADYOFFSET0` … `PADYOFFSET31` (key names informative) | copper offset Y per layer |
| 531 | 1 | u8 | `OVERRIDEWITHV6_6SHAPES` | `TRUE` ⇔ rounded rectangle: normally 1 exactly when some entry of 532 is 9, with rare exceptions in both directions. Readers take the shape from 532; writers set 1 exactly when an entry is 9 |
| 532 | 32 | u8 × 32 | `TOPLAYERSHAPE` … | per-layer shape: 9 = rounded rectangle, otherwise **1** whatever the base shape (also for a rectangular layer of a full-stack pad) |
| 564 | 32 | u8 × 32 | `TOPLAYERCRPCT`, `MIDLAYER<n>CRPCT`, `BOTTOMLAYERCRPCT` | per-layer corner radius in %; uniform across lanes except in rare pads (per-layer rounding); exact radius in `CornerRadiusChamfer` (§6.17.4) |
| 596 | 32 | u8 × 32 | `REMOVEDPADS` | per copper layer ([0] top, [k] Mid k, [31] bottom), each 0 or 1: the ASCII `REMOVEDPADS` layer list (V7 ids 0x01000001 + k, bottom 0x0100FFFF), as via offset 209. Usually all 0; values only 0 and 1, also on SMD pads |
| 628 | 4 | u32 | entry_count | mode-2 pads usually ≥ 32 (full table), 1–5 in some (partial table, see below); other counts occur |
| 632 | 4 | u32 | entry_stride | 15 |
| 636 | count × 15 | | stack entries | below; the block ends exactly after them |

Stack entry (15 bytes):

| Offset | Size | Type | Field | Meaning |
|---|---|---|---|---|
| 0 | 4 | u32 | v7_layer | first entry 0x01800004 (in imported designs also 0x01000001 or 0x01800006); copper ids; 0x01800006 (some pads, second); paste/solder ids 0x01030008–0x0103000B |
| 4 | 1 | u8 | shape | `TShape` (1, 2, 3, 9, 0) |
| 5 | 4 | i32 | x_size | |
| 9 | 4 | i32 | y_size | |
| 13 | 1 | u8 | corner_radius | % |
| 14 | 1 | u8 | removed | 1 = the pad is **removed** on this layer: a 1 is kept and shows as ASCII `REMOVEDPADS=SerializeLayerHash.Version=2,ClassName=CustomLayerHash,<V7 id in decimal>=1,` (also for the 0x01800004 entry: `25165828=1`); usually 0; 1 occurs in copper entries of mode-2 pads |

Entry sets: simple pad → 1 entry (0x01800004 = top size and shape, shape 9 kept); top-middle-bottom → 3
(0x01800004 = mid size, then top, bottom); full stack → 32 copper entries + 0x01800004 (+ 0x01800006, + paste/solder
entries); simple pad with custom mask shapes → 0x01800004 + paste/solder entries matching `CustomMaskShapes`.

Altium Designer 26:

* 0x01800004 is the base size and shape used for every layer the table does not list (§5.7.2).
* A new full-stack pad on a six-layer board has, for example, 3 entries: 0x01800004 (base 60 × 60 round), 0x01000003
  (Mid 2, 44 × 46 rect) and 0x01000004 (Mid 3, 52 × 52): the base plus only the layers that differ.
* On re-save of existing pads it normalises the table: a simple pad gets 1 entry (3 → 1), a 596/628 block gets count 1,
  stride 15 and 1 entry, a missing 0x01800004 entry is inserted (60 × 60, 50 %), and a mode-2 pad with 4 entries can be
  expanded to the full table of 34, in the order 0x01800004, [0x01800006], 0x01000002, 0x01000001, 0x0100FFFF,
  0x01000003 … 0x0100001F.
* New full-stack pads on an 18-layer board: no difference → 1 entry (651 bytes); Mid 5 → 2 (666);
  Mid 5 and Mid 6 → 3 (681); Mid 1–16 → 17 (891); bottom only → 2 (666). The table is always the base entry plus
  exactly the layers that differ, and a re-save keeps it unchanged.
* So Altium accepts 1–5 entries and either form. New pads are not expanded the way an existing pad with 4 entries
  is expanded to 34; for vias the analogous expansion happens when the top size differs from the base
* Editing a pad with a partial table (e.g. the 3 entries 0x01800004, 0x01000001, 0x0100FFFF): a plain re-save keeps
  every table as it is; a new top X size changes the existing 0x01000001 entry (count stays 3); a Mid 1 size adds one
  entry 0x01000002, written right after 0x01800004 (count 4, 696 bytes), the position it has in the full table. So an
  edit adds exactly the layer it sets and does not expand a partial table to the full form. When an existing pad is
  expanded to the full table is not specified (§6.15.3, §10). Writers SHOULD write 1 entry for a simple pad and, for a
  full stack, the base entry plus the differing layers.

Full and partial tables: the full table is the older form. Full-stack pads of eras A3 and A4 have 33 entries in the
order 0x01800004, 0x0100001F, 0x0100001E … 0x01000003, 0x0100FFFF, 0x01000002, 0x01000001; A5 and A6 files write
33–37 entries in the order 0x01800004, [0x01800006], 0x01000002, 0x01000001, 0x0100FFFF, 0x01000003 …; some A5 files
keep the older order and imported designs may have others. Partial tables (1–5 entries) occur only in files whose
`FileVersionInfo` lists `Release 20.0` or later; one file may mix both forms. Whether a table is full does not depend
on whether the top size equals the base entry. NOTE: The full table probably marks a pad written, or last edited, by
an older release.

#### 6.16.8 Mask "no opening" values

−999 989 999 and −999 990 000 at offset 86 (paste) or 90/121 (solder), with the mask mode manual, mean "this pad
makes no opening of its own on that layer". Pads whose openings are drawn by separate primitives (custom masks,
§6.17) use them. Both mean no paste opening (the linked templates hold `TEMPLATE.PAD.USEPASTE=FALSE`,
`PASTEMASKEXPANSION=-99999mil`). Altium Designer 26 does not keep the stored value: it
re-saves −999 990 000 on through-hole pads whichever paste value was given. SMD pads
and solder values keep the value given, unless the pad is linked to a `PadViaLibraryCache` template, which supplies
it (−999 989 999 in SMD templates). Readers MUST treat both alike; writers SHOULD use the
one matching the pad kind (−999 990 000 is exactly −99 999 mil; NOTE: −999 989 999 is probably the same value rounded through mm).

#### 6.16.9 Pad unique ids

Pads carry no inline unique id; `UniqueIDPrimitiveInformation` holds one per pad (§6.28).

### 6.17 Pad side storages

T-family storages keyed by `PRIMITIVEINDEX` = 0-based index into `Pads6`; `Header` = record count except where noted.
In a `.PcbLib` the same data are stored per footprint, indexed by record index (`PCBLIB-FORMAT.md` §7.6).

#### 6.17.1 `CustomShapes`

* Records `|PRIMITIVEINDEX=n`: the pad has custom copper.
* The pad itself is a round anchor: 1 mil (10 000 × 10 000 iu) for an SMD pad; for a through-hole pad the hole
  size + 1 mil (a 30 mil hole gives 31 mil).
* Its copper is drawn by `Regions6` records with `PADINDEX = n + 1` (**one-based**), same net; a multi-layer custom
  pad has one region per copper layer. Every CustomShapes pad has at least one such region.
* Some records add per-layer data `S<i>.LAYER`, `S<i>.XSIZE`, `S<i>.YSIZE` (iu), `S<i>.SHAPEKIND`,
  `S<i>.CPS.BLCE`, `S<i>.CPS.BRCE`, `S<i>.CPS.TRCE`, `S<i>.CPS.TLCE` (per-corner enable flags: bottom-left …
  top-left), `S<i>.CPS.CS` (NOTE: probably the original shape kept with a custom pad).
* The ASCII form writes the custom shape inline in the pad record: `S0.LAYER`, `S0.VERTEXCOUNT`, `S0.VX<i>`/`S0.VY<i>`
  and the `SPM0.*` mask keys. Some custom pads made in Altium Designer 26 are
  exported without them, as the plain round anchor with `SOLDERMASKEXPANSION_MANUAL=0mil` whatever the binary value;
  which pads get the inline keys is not specified.
* In the user interface the top and bottom solder expansions of a custom pad are linked in every stack mode (offset
  120 = 0). A stored 120 = 1 with its own value at 121 is kept by a re-save, as on other pads (§6.16.3).
* Altium Designer 26 writes the storage only when a pad has custom copper and renumbers `PRIMITIVEINDEX` with the
  pads.

#### 6.17.2 `CustomMaskShapes`

`|PRIMITIVEINDEX=n|SPM<k>.LAYER=<TOPPASTE|BOTTOMPASTE|TOPSOLDER|BOTTOMSOLDER>|SPM<k>.SHAPE=<ROUND|RECTANGLE|
ROUNDEDRECTANGLE|CUSTOM>|SPM<k>.XSIZE=<iu>|SPM<k>.YSIZE=<iu>[|SPM<k>.CRPCT=<%>]`, *k* from 0, paste layers before
solder layers. `SHAPE=CUSTOM`: the opening is drawn by other primitives (§6.17.3) and the pad has the "no opening"
value on that layer (§6.16.8). NOTE: `ROUND` with `XSIZE=0` on a paste layer probably means no paste. Ordinary pads with
per-layer mask shapes are listed too, and their block-5 entries repeat the mask entries.

#### 6.17.3 `SharedUnion`

A5+. T records in groups: an **owner record** followed by its hidden primitives.

* Owner record: `|PRIMITIVEINDEX=n|OBJECTID=Pad[|PRIMITIVESCOUNT=c|REF0INDEX=i|REF0OBJID=<Arc|Region|Track|Fill>|…]
  [|HIDDENPRIMITIVESCOUNT=h]`. `OBJECTID` is always `Pad`; `REF<k>INDEX` is a 0-based index into the
  storage named by `REF<k>OBJID`; `PRIMITIVESCOUNT` = number of REF pairs. `PRIMITIVESCOUNT` and the REF
  pairs are optional: owners with hidden primitives only, or with neither, occur.
* Referenced objects: regions, arcs, tracks and fills.
* Each owner is followed by exactly `HIDDENPRIMITIVESCOUNT` records that are whole primitives in text form:
  `PRIMITIVEOBJECTID` 1 (arc: `LOCATION.X`, `LOCATION.Y`, `RADIUS`, `STARTANGLE`, `ENDANGLE`, `WIDTH`), 4 (track:
  `X1`, `Y1`, `X2`, `Y2`, `WIDTH`) or 11 (shape-based region: `KIND`, `MAINCONTOURVERTEXCOUNT`, `HOLECOUNT`,
  `ISSHAPEBASED`, `ARCRESOLUTION`, vertex list `VX`/`VY`/`CX`/`CY`/`SA`/`EA`/`R`), with the key names of the ASCII
  primitive records.
* `Header` = number of owner records; number of records = owners + Σ `HIDDENPRIMITIVESCOUNT`.
* Meaning: SharedUnion holds a pad's custom **mask and paste** shapes, not copper extensions. The referenced primitives lie on the paste and solder layers (V6 35–38; occasionally
  Top Overlay, never copper), belong to the owner pad's component and usually have no net; the hidden primitives lie
  on Top Paste, Bottom Paste and Bottom Solder. Owner pads are on layer 1, 32 or 74.
* `SHAREDUNIONOWNER` and `SHAREDUNIONINDEX` in the ASCII pad records have no binary field in `Pads6`: they are derived
  from these owner records.

#### 6.17.4 `CornerRadiusChamfer`

`|SCR<k>.LAYER=TOP|SCR<k>.CRSIZE=<iu>|PRIMITIVEINDEX=n`: exact corner radius of a rounded-rectangle pad; the block-5
percentage (§6.16.7) is a rounded copy (r ≈ % × min(X, Y) / 200). NOTE: A key `SCR<k>.CRPCTEX` (exact percentage)
may also occur.

#### 6.17.5 `CustomReliefs`

`PRIMITIVEINDEX`, `OBJECTID=Pad`, `LAYERTORELIEF<i>LAYER`, `LAYERTORELIEF<i>CR<j>_PARAM`, `LAYERTORELIEF<i>CR<j>_INDEX`:
custom thermal reliefs (the meaning of the parameters is not specified).

### 6.18 `Texts6` (type 5)

#### 6.18.1 Framing

Record = `u8 5` + block 1 + block 2. `Header` = record count. Block-1 length is the writer's era; every file uses one
length for all its texts:

| Block-1 length | Adds | FVI static count | Saving releases (`VER` of the newest `FileVersionInfo` entry) |
|---|---|---|---|
| 123 | base fields 0–122 | 1 | 6.3 |
| 226 | 123–225: text box, justification, barcode block | 8, 10, 11, 15 | 6.8 – Winter 09 |
| 230 | 226–229: V7 layer | 18–27 | Summer 09 – Release 15 |
| 232 | 230–231: frame flag, border space type | 27–29 | Release 15 – 16.0 |
| 240 | 232–239: two reserved i32 | 31, 33 | 17.0 – 19.0 (A3–A5) |
| 244 | 240–243: snap-point flag, advance snapping, pad | 34 | 20.0 only |
| 252 | 244–251: snap point | 34 | 20.0 – 26.4 |

The length follows the saving release, not the static count alone: 244 and 252 share
static count 34. A 137-byte block 1 occurs only in files modified by other software (§2.10). The bytes added at 244 are `ADVANCESNAPPING` (240) and three
reserved bytes (241–243, cleared by Altium Designer 26 on save), those added at 252 the justified point (§10). Readers MUST accept any block-1 length ≥ 123, read the fields that fit and ignore extra bytes.
Writers SHOULD write 252. Altium Designer 26 writes 252 and upgrades shorter records by appending; in records shorter
than 252 it also rewrites bytes 111–114 (200 000 → 0) and 133–136 (20 000 → 0) and recomputes the box at 124/128.
The stale bytes after the NUL of the two font names change on every save.

#### 6.18.2 Block 1

| Offset | Size | Type | Field | Meaning |
|---|---|---|---|---|
| 0 | 1 | u8 | layer | V6 layer (§5.7.1); overlays dominate |
| 1 | 1 | u8 | flags1 | 0x0C, 0x08, rarely 0x0D/0x09 (§6.11.1); bit 0x01 (selected) is cleared on save |
| 2 | 1 | u8 | flags2 | 0 |
| 3 | 2 | u16 | net | 0xFFFF |
| 5 | 2 | u16 | polygon | 0xFFFF |
| 7 | 2 | u16 | component | owning component index, 0xFFFF free text |
| 9 | 2 | u16 | coordinate | 0xFFFF except a coordinate's own text: 0-based `Coordinates6` index (§6.34) |
| 11 | 2 | u16 | dimension | 0xFFFF except texts of kind-8 dimensions (§6.7.5): 0-based `Dimensions6` index |
| 13 | 4 | i32 | `X` | reference point X (§7.8) |
| 17 | 4 | i32 | `Y` | reference point Y |
| 21 | 4 | i32 | `HEIGHT` | text height |
| 25 | 2 | u16 | `FONT` | stroke font: 1 Default (`DEFAULT`), 2 Sans Serif (`SANSSERIF`), 3 Serif (`SERIF`) |
| 27 | 8 | f64 | `ROTATION` | degrees, normally [0, 360]; 360.0 occurs and means 0 (Altium Designer 26 rewrites it as 0); negative values occur (§4.3) |
| 35 | 1 | u8 | `MIRROR` | 0/1 |
| 36 | 4 | i32 | `WIDTH` | stroke-font line width |
| 40 | 1 | u8 | is_comment | 1 = the owning component's Comment text |
| 41 | 1 | u8 | is_designator | 1 = the owning component's Designator text; never together with 40 |
| 42 | 1 | u8 | `SELECTIONMEMORYFLAGS` | as Tracks6 offset 35; usually 0. It is **not** a character set; a text's character set is not stored |
| 43 | 1 | u8 | `USETTFONTS` | 1 = TrueType; 0 for stroke **and barcode** texts |
| 44 | 1 | u8 | `BOLD` | TrueType bold |
| 45 | 1 | u8 | `ITALIC` | TrueType italic |
| 46 | 64 | UTF-16LE | `FONTNAME` | TrueType font name, fixed field (§4.11), stale bytes after the NUL; `Arial` default even for stroke texts |
| 110 | 1 | u8 | `INVERTED` | TrueType text cut out of a rectangle |
| 111 | 4 | i32 | `INVERTEDTTTEXTBORDER` = `TEXTBORDERMARGIN` | margin around inverted text (margin-mode border); both ASCII keys hold this one field |
| 115 | 4 | u32 | widestring_index | index of the text's entry in `WideStrings6` (§6.20); renumbered by Altium when texts are reordered |
| 119 | 4 | i32 | `UNIONINDEX` | union index; for component texts usually equal to the component's `UNIONINDEX` |
| 123 | 1 | u8 | `USEINVERTEDRECTANGLE` | normally equals `INVERTED`; set automatically with `INVERTED` |
| 124 | 4 | i32 | `INVRECTWIDTH` | text-box width; in 252-byte records set for every text (computed box); a frame keeps its set size; 0 for barcodes; older eras 0 unless framed or inverted |
| 128 | 4 | i32 | `INVRECTHEIGHT` | text-box height (stroke texts: about height + 2 × width) |
| 132 | 1 | u8 | `TTFINVERTEDTEXTJUSTIFY` (justification) | 1–9: 1 top-left, 2 middle-left, 3 bottom-left, 4 top-centre, 5 middle-centre, 6 bottom-centre, 7 top-right, 8 middle-right, 9 bottom-right (`TTextAutoposition` numbering, A.13) |
| 133 | 4 | i32 | `TTFOFFSETFROMINVERTEDRECT` = `TEXTBORDEROFFSET` | offset from the inverted rectangle (offset-mode border). On a stroke text it shows as `TEXTBORDEROFFSET`; with `BORDERSPACETYPE` 1 it also grows the text box by the offset |
| 137 | 4 | i32 | `BARCODEFULLWIDTH` | default 1050 mil |
| 141 | 4 | i32 | `BARCODEFULLHEIGHT` | default 210 mil |
| 145 | 4 | i32 | `BARCODEXMARGIN` | default 20 mil |
| 149 | 4 | i32 | `BARCODEYMARGIN` | default 20 mil |
| 153 | 4 | i32 | `BARCODEMINWIDTH` | minimum bar width |
| 157 | 1 | u8 | `BARCODEKIND` | `TBarcodeKind` (A.13): 0 Code 39, 1 Code 128, 2 QR, 3 DataMatrix |
| 158 | 1 | u8 | `BARCODERENDERMODE` | 0 by minimum width (Altium recomputes the full size), 1 by full width (keeps the size, computes the minimum width); 1 on new texts |
| 159 | 1 | u8 | `BARCODEINVERTED` | 1 on new texts |
| 160 | 1 | u8 | `TEXTKIND` | `TTextKind` (A.13): 0 stroke, 1 TrueType, 2 barcode |
| 161 | 64 | UTF-16LE | `BARCODEFONTNAME` | fixed field like 46 |
| 225 | 1 | u8 | `BARCODESHOWTEXT` | 1 on new texts |
| 226 | 4 | u32 | `LAYER_V7` | V7 id; readers MUST prefer it (mechanical > 16 have byte 72) |
| 230 | 1 | u8 | `MULTILINE` (frame) | 1 = text frame (multi-line box); every string with CR LF is framed, most framed texts are single-line; the ASCII key is written only when 1. A frame always word-wraps: there is no separate word-wrap field |
| 231 | 1 | u8 | `BORDERSPACETYPE` | `TTextBorderSpaceType`: 0 margin (111 used), 1 offset (133 used); the ASCII key is written only when 1 |
| 232 | 4 | i32 | reserved | always INT32_MIN (0x80000000) |
| 236 | 4 | i32 | reserved | always INT32_MIN |
| 240 | 1 | u8 | `ADVANCESNAPPING` | 1 = the text is positioned by the justified snap point 244/248 (§7.8); always 0 in 244-byte records. With 0 Altium Designer 26 places the text at its x,y, ignores 244/248 and rewrites them with x,y on save |
| 241 | 1 | u8 | reserved | always 0, for both snapping states; a non-zero value is cleared on save, no ASCII key |
| 242 | 2 | | reserved | 0; non-zero values are cleared on save |
| 244 | 4 | i32 | `JUSTIFICATIONCENETERX` (sic) | justified point of the text box; the ASCII keys are written only when `ADVANCESNAPPING=TRUE` |
| 248 | 4 | i32 | `JUSTIFICATIONCENETERY` (sic) | |

Barcode fields (137–225) hold defaults or last-used values on every text of era ≥ 226; they are meaningful only when
`TEXTKIND` = 2. Altium sizes QR and DataMatrix barcodes 1050 × 1050 mil. Bold, italic and the
font name are stored as set. In the ASCII form a stroke frame's `INVRECTWIDTH`/`INVRECTHEIGHT` can differ from
binary 124/128, and inverted texts omit `TEXTBORDERMARGIN`/`TEXTBORDEROFFSET`; ASCII `X1`…`Y2` is the text's
bounding rectangle.

#### 6.18.3 Block 2: ANSI copy

`ps` (ASCII key `TEXT`): u8 *n* + *n* bytes, no NUL (*n* = block length − 1). The bytes are the `WideStrings6` string converted to the
ANSI code page (best-fit; `?` for unmappable characters) and cut to 255 bytes (on cp1252: Ω → `O`, Cyrillic and
CJK → `?`, one `?` per UTF-16 code unit of a non-BMP character, so 16 code units give 16 bytes). Readers SHOULD use
`WideStrings6` and fall back to block 2 only when the index is missing. Writers SHOULD write both.

Altium Designer 26: with block 2 empty in every text the strings still load from `WideStrings6`; with a
`WideStrings6` entry missing the text loads from block 2. So `WideStrings6` is primary and block 2 the fallback;
Altium rewrites both on save. An embedded NUL code unit is kept in `WideStrings6` and block 2 but dropped from the
ASCII `WIDESTRING`.

#### 6.18.4 Designator and comment texts

* A component's designator and comment are `Texts6` records with `component` = its index and `is_designator` (41) /
  `is_comment` (40) set. Every component has exactly one of each.
* The stored string is the resolved value (`R2`, `10k`), not `.Designator`/`.Comment`.
* Visibility is not in the text record: Components6 `NAMEON` / `COMMENTON` control it; hidden texts are still stored.
* Other component-owned texts (40 and 41 clear) are the footprint's own strings (e.g. an assembly-layer
  `.Designator`).
* Designators of top-side components are mostly on Top Overlay (33), of bottom-side components on Bottom Overlay (34).
* Altium Designer 26 recomputes the position of some component texts on re-save (small moves). The ASCII form
  marks them `COMMENT=True` / `DESIGNATOR=True`.

### 6.19 `Texts` (legacy warning storage)

In every A1–A6 file `Texts/Header` = 3 and `Texts/Data` holds exactly three `Texts6`-format records (same block-1
length as `Texts6`), on Top Layer, stroke font 1, at (1000, 1000), (1000, 940), (1000, 880) mil, heights 20 / 40 /
40 mil, stroke widths 4 / 8 / 8 mil, `widestring_index` 0xFFFFFFFF, component 0xFFFF, with block-2 strings:

1. `This is a version 6.0 file and cannot be read correctly into this version of the software.`
2. `Close this file immediately without saving.`
3. `Saving this file will result in loss of data.`

They are a warning for software that reads the pre-6.0 `Texts` storage. Readers of 6.0 files MUST ignore this
storage. Writers SHOULD write it. In P5 files (§2.8) `Texts` holds the real texts.

Altium Designer 26 writes it in every file (`Header` 3, 252-byte blocks; the font-name tail after the NUL
holds stale memory, so the bytes differ between saves), but does not need it: a file without `Texts` loads without
loss and is re-saved with it.

### 6.20 `WideStrings6`

Family W (§3.5): entries `u32 index`, `u32 nbytes`, UTF-16LE text with a terminating NUL code unit (`nbytes` counts
it). **An empty string is `nbytes` = 2 with no data bytes.** `Header` = number of entries; indices run 0, 1, 2 … in
stream order. The text is UTF-16 with surrogate pairs for non-BMP characters (a string of 16 code units ending in U+1F600 has `nbytes` 0x22 =
(16 + 1) × 2 and stores the character as `3D D8 00 DE`).

* Each `Texts6` record refers to one entry by `widestring_index`; no entry is used by two texts.
* The other entries are the display strings of dimensions (`40.00 mm`, `11,21 Inches`, the second with the suffix
  ` Inches`): their number usually equals the `Dimensions6` record count (NOTE: baseline dimensions probably contribute
  several strings each). `Dimensions6` has no index key, so the only link is the order.
* **Dimension strings are a cache.** Altium Designer 26 does not read them: it builds each dimension's label from its
  keys (§6.7.8) on load, and on save rewrites the table with one entry per dimension. Stored strings that differ from
  the labels, a table with no entries, and a table with an extra empty entry first all give the same labels, and the
  extra entry is dropped. Readers SHOULD build the label themselves and use the stored string at most as a
  fallback.
* Order as Altium Designer 26 writes it: indices are given out in the board's internal object order, which
  interleaves texts and dimensions. Among the entries no `Texts6` record refers to, ascending index order is
  `Dimensions6` order, skipping dimensions without text (centre kind 7); a kind-8 dimension's text is an ordinary
  `Texts6` record (§6.7.5).
* Older writers did not always keep that order: in some files the unreferenced entries hold the right strings in
  another order, though usually they match the dimensions one to one. An entry with no `Texts6` record and no
  dimension shifts the order by one. Another reason to build the label (§6.7.8).
* Multi-line strings contain CR LF inside one entry.
* Altium rebuilds the table on save, also after an entry is removed or a dimension suffix changes.

### 6.21 `EmbeddedFonts6`

Family EF. `Header` = number of fonts. Per font:

| Field | Type | Meaning |
|---|---|---|
| full name | `ws` | e.g. `Arial Bold` (stale bytes after a NUL inside the length occur) |
| family | `ws` | e.g. `Arial` |
| style | `ws` | `Regular`, `Bold`, `Bold Italic`, `Italic`, localised names, or empty |
| bold | u8 | 1 for bold faces |
| italic | u8 | 1 for italic faces |
| charset | u8 | 1 (DEFAULT_CHARSET) |
| n | u32 | byte length of the payload |
| payload | n bytes | zlib stream (`78 9C` or `78 DA`) of the complete font file: TrueType (`00 01 00 00`) or, rarely, OpenType-CFF (`OTTO`) |

* **A string of length 2 is empty and is followed by no bytes** (§4.11); empty strings occur. After the third
  string come exactly three flag bytes. With these two rules the stream is consumed exactly, with the font count equal
  to `Header`, in every file with fonts, including P5 files with `EmbeddedFonts`; files without fonts have `Header` 0
  and an empty `Data`.
* Known flag triples (bold, italic, charset): (0,0,1) (usual), (1,0,1), (1,1,1), (0,1,1).
* Most files embed Arial Regular even without TrueType text; one record per face used. NOTE: Embedding probably
  follows a user preference. Altium Designer 26 re-embeds the fonts on every save (an empty storage may gain fonts).
* Boards saved by Altium Designer 26 with its default settings embed only **Arial Regular**
  (bold 0, italic 0, charset 1), whatever TrueType fonts the texts use; the faces actually used are stored as outlines in
  `LettersGeometry` (§6.40). Without TrueType text a save may add the Arial record or keep the storage
  empty.
  A text's character set is not stored anywhere (no `Texts6` byte, no ASCII key).

### 6.22 `Regions6` and `ShapeBasedRegions6` (type 11)

#### 6.22.1 Framing and pairing

* Each storage holds records `[u8 11][u32 len][block]` (one block); `Header` = record count.
* The two storages have the same record count, and record *i* of one is the same object as record *i* of the other:
  same header bytes, same property text, same holes. Exception: in some old files the shape-based
  storage is present but empty (`Header` 0); readers MUST then use the plain storage alone. The plain storage holds the outline with arcs flattened into
  straight segments; the shape-based storage holds the exact outline (lines and true arcs) (§7.4).
* `ComponentBodies6` / `ShapeBasedComponentBodies6` (type 12, §6.23) pair the same way. `BoardRegions` (§6.24) has
  no shape-based twin.
* **Which copy Altium reads**: `ISSHAPEBASED` decides. With `FALSE` Altium Designer 26 reads `Regions6` and
  regenerates `ShapeBasedRegions6` from it; with `TRUE` it reads `ShapeBasedRegions6` and regenerates `Regions6`. An
  edit to the copy not read is discarded on save. Altium writes both copies with identical headers and properties.
  Writers MUST write the copy selected by `ISSHAPEBASED` accurately and SHOULD write the other consistently.
* Trailing bytes after a region's vertex data are accepted and dropped on save.

#### 6.22.2 Region block (common to the five region-like storages)

| Offset | Size | Type | Field | Meaning |
|---|---|---|---|---|
| 0 | 1 | u8 | layer | V6 layer byte (§5.7.1); 75 = connect layer occurs; mechanical > 16 clamped to 72 (`V7_LAYER` key holds the real layer); 0 on layers without a V6 number; on pour pieces the authoritative copper layer when `V7_LAYER=CONNECT` (§5.7.1) |
| 1 | 1 | u8 | flags1 | 0x0C normal; 0x08 locked (0x04 clear); 0x10 teardrop region; 0x01 selected (not saved by Altium Designer 26) |
| 2 | 1 | u8 | flags2 | 2 = keep-out region, else 0; always 0 in bodies and board regions |
| 3 | 2 | u16 | net | `Nets6` index, 0xFFFF none; always 0xFFFF in bodies, board regions **and pour pieces** (the piece's net is its polygon's `NET`, §7.6) |
| 5 | 2 | u16 | polygon | `Polygons6` index of the poured polygon the region belongs to, 0xFFFF none (§7.6) |
| 7 | 2 | u16 | component | `Components6` index, 0xFFFF none |
| 9 | 4 | | reserved | always FF FF FF FF |
| 13 | 1 | u8 | `SELECTIONMEMORYFLAGS` | as Tracks6 offset 35, in regions and bodies alike: bit *n* = selection memory *n* (memory 0 → 0x01, 7 → 0x80, 3 → 0x08, 1 and 2 → 0x06). Usually 0; 0 in every region and body made by Altium Designer 26, whether locked or selected. A board-outline region with 3 and no ASCII key occurs |
| 14 | 2 | u16 | hole_count | number of hole contours after the outline; 0 in bodies; 0 in board regions except some rigid-flex board regions |
| 16 | 2 | | reserved | 0 |
| 18 | 4 | u32 | L | byte length of the property text including its NUL |
| 22 | L | text | properties | `KEY=VALUE\|KEY=VALUE…` + NUL, **no leading `\|`**; ANSI code page |
| 22 + L | | | vertex data | §6.22.3 / §6.22.4 |

#### 6.22.3 Plain vertex data (`Regions6`, `ComponentBodies6`, `BoardRegions`)

`u32 n`, then `n` × (`f64 x`, `f64 y`) in iu, then for each of `hole_count` holes `u32 m`, `m` × (`f64 x`, `f64 y`).

* The outline is not closed by a repeated vertex (a repeated first vertex is then a real duplicate);
  hole contours are never closed.
* Coordinates are doubles and may be fractional (polygon pour pieces, teardrops); bodies are usually integral.
* Arcs are approximated by chords within `ARCRESOLUTION`.

#### 6.22.4 Shape-based vertex data (`ShapeBasedRegions6`, `ShapeBasedComponentBodies6`)

`u32 n`, then **n + 1** segments of 37 bytes (the last closes the outline), then holes exactly as in §6.22.3 (holes
have no shape-based form). Segment:

| Offset | Size | Type | Field | Meaning |
|---|---|---|---|---|
| 0 | 1 | u8 | kind | `TPolySegmentType` (A.15): 0 line, 1 arc |
| 1 | 4 | i32 | vx | vertex X |
| 5 | 4 | i32 | vy | vertex Y |
| 9 | 4 | i32 | cx | arc centre X; 0 for a line |
| 13 | 4 | i32 | cy | arc centre Y; 0 for a line |
| 17 | 4 | i32 | r | arc radius; 0 for a line |
| 21 | 8 | f64 | a1 | arc start angle, degrees; 0 for a line |
| 29 | 8 | f64 | a2 | arc end angle, degrees; 0 for a line |

* Segment *i* runs from V*i* to V*i*+1; arc semantics §7.4.
* For an arc segment Altium computes the flattened outline from the centre, radius and angles, not from the stored
  vertex, and keeps a stored vertex verbatim even when it does not lie on the arc.
* Closing segment (index *n*): kind 0 at the position of segment 0. When segment 0 is an arc, the closing segment
  usually copies its centre, radius and angles; readers MUST use only its position.
* Writers MUST write zero centre, radius and angles for line segments.

Trailing bytes: some records of eras A1, A5 and A6 (all region-like storages, including
`ComponentBodies6` and `BoardRegions`) carry after the last hole a copy of the shape-based vertex data (`u32 n` +
(n + 1) × 37 bytes; tail lengths 189, 226, 818, 1 262 … = 4 + 37 × (n + 1)). This is a normal Altium-written variant,
not an error. Readers MUST ignore bytes after the last hole; writers SHOULD NOT write them. Altium Designer 26 writes
no trailing bytes on regions and board regions it creates, accepts them on load and drops them on save.
Short 4-byte tails with arbitrary values (0, 0x88000000, 0xF0BDD83F …) occur too (A5); they are dropped on
re-save as well and have no ASCII key, so they carry nothing Altium keeps.
Which files have them: some A1 files (`VER` 6.3), where every region record has them, and some A5/A6
files, many of them rigid-flex (`ISFLEX=TRUE`, `RIGIDFLEX`); other rigid-flex files have none, so
rigid-flex alone does not decide it. In a file that has them, all `BoardRegions` and `ComponentBodies6` records carry
them, while polygon pour pieces do not. Why they are written is not specified (§10).

Closing segment: it repeats segment 0's position, with rare exceptions; line segments have zero centre,
radius and angles, except in rare records (stale arc fields).

In some A1 files pour-piece pairs differ: the shape-based copy has layer byte 75 and `V7_LAYER=CONNECT`, the plain
record the real layer; readers SHOULD take the layer from the plain record in that era.

#### 6.22.5 Region properties

Key order: `V7_LAYER`, `NAME`, `KIND`, `SUBPOLYINDEX`, `UNIONINDEX`, `ARCRESOLUTION`, `ISSHAPEBASED`, `CAVITYHEIGHT`;
board cut-outs insert `LAYER`, `KEEPOUT`, `ISBOARDCUTOUT` after `NAME`; keep-outs append `KEEPOUTRESTRICTIONS`;
custom-pad copper appends `PADINDEX`. Older files lack `CAVITYHEIGHT`, the oldest also `V7_LAYER`.

| Key | Values | Meaning |
|---|---|---|
| `V7_LAYER` | layer token (`TOP`, `MID1`, `BOTTOM`, `MECHANICAL13`, `PLANE2`, `MULTILAYER`, `CONNECT`, `MECHANICAL64530` …) | full layer; authoritative for mechanical > 16 and when the layer byte is 0; `CONNECT` on some pour pieces, where the layer byte holds the copper layer (§5.7.1) |
| `NAME` | `" "` (one space) usually | region name |
| `KIND` | 0, 1, 2, 4 | `TRegionKind` (A.15): 0 copper, 1 polygon cut-out, 2 named region (rare), 4 cavity (rare, with `CAVITYHEIGHT`); 3 board cut-out is never stored (written as 0 + `ISBOARDCUTOUT`). Altium Designer 26 writes kinds 2 (with its `NAME`) and 4 (with `CAVITYHEIGHT`) as set, and a kind-3 region as layer 56, `KIND=0`, `ISBOARDCUTOUT=TRUE`, `KEEPOUT=TRUE`, `V7_LAYER=MULTILAYER`. In the board editor's user interface the Kind drop-down offers only Copper, Polygon Cutout and Board Cutout; Cavity is offered only in the PCB Library Editor, and a placed footprint's cavity region is saved with `KIND=4`, its `CAVITYHEIGHT` and the component index; named regions (2) cannot be drawn there |
| `ISBOARDCUTOUT` | `TRUE` | board cut-out: with `KIND=0`, layer byte 56, `V7_LAYER=MULTILAYER`, `LAYER=KEEPOUT`, `KEEPOUT=TRUE`, flags2 0 (some cut-outs deviate, mostly in imported designs) |
| `LAYER`, `KEEPOUT` | `KEEPOUT` / `TRUE` | only with `ISBOARDCUTOUT` (legacy description of a cut-out as a keep-out) |
| `SUBPOLYINDEX` | −1 free; ≥ 0 pour pieces | index of the piece inside its polygon (§7.6); stale values ≥ 0 occur in component regions without a polygon; readers MUST ignore them |
| `UNIONINDEX` | int | union (§5.5), 0 none |
| `ARCRESOLUTION` | `0.5mil` (usual), `0.5118mil`, others | not specified (probably: maximum chord deviation of the plain outline) |
| `ISSHAPEBASED` | bool | TRUE ⇔ the outline has at least one arc segment (some TRUE without arcs); selects the copy Altium reads (§6.22.1). The ASCII form writes `TRUE` (with `MAINCONTOURVERTEXCOUNT`) for all-line outlines whose binary says `FALSE` |
| `CAVITYHEIGHT` | `0mil` except on a `KIND=4` cavity region (e.g. `19.685mil`) | cavity depth |
| `KEEPOUTRESTRICTIONS` | 31, 23, 24, 7 … | keep-out regions only: bit mask over `TKeepoutObj` (bit 0 via, 1 track, 2 copper, 3 SMD pad, 4 TH pad; 31 all); missing on old keep-outs = all |
| `PADINDEX` | int | **one-based** `Pads6` index of the custom pad whose copper this region draws (§6.17.1); in a `.PcbLib` footprint the one-based record index of the pad among all records of the footprint (`PCBLIB-FORMAT.md` §7.6) |

#### 6.22.6 Region categories

| Category | Recognised by |
|---|---|
| polygon pour piece | polygon ≠ 0xFFFF, `KIND=0`, header net 0xFFFF (the net is the polygon's `NET`), layer byte = polygon layer |
| polygon cut-out | `KIND=1` (no polygon index, no net; rare exceptions in imported designs) |
| cavity | `KIND=4`, `CAVITYHEIGHT` > 0 |
| board cut-out | `KIND=0`, `ISBOARDCUTOUT=TRUE`, layer byte 56 |
| keep-out region | flags2 = 2 (copper, keep-out or other layers) |
| teardrop | flags1 & 0x10, `KIND=0`, copper layer, no polygon (§6.11.1) |
| custom pad copper | `PADINDEX` present |
| component region | component ≠ 0xFFFF |
| named region | `KIND=2` |

### 6.23 `ComponentBodies6` and `ShapeBasedComponentBodies6` (type 12)

Region block (§6.22.2) with a mechanical layer, net and polygon 0xFFFF, hole count 0; the outline is the body's 2D
projection (4 vertices for a box; arcs for round bodies). Pairing as §6.22.1.

Keys, in order: `V7_LAYER`, `NAME`, `KIND`, `SUBPOLYINDEX`, `UNIONINDEX`, `ARCRESOLUTION`, `ISSHAPEBASED`,
`CAVITYHEIGHT`, `STANDOFFHEIGHT`, `OVERALLHEIGHT`, `BODYPROJECTION`, `ARCRESOLUTION` (again), `BODYCOLOR3D`,
`BODYOPACITY3D`, [`BODYOVERRIDECOLOR`], `IDENTIFIER`, `TEXTURE`, `TEXTURECENTERX`, `TEXTURECENTERY`, `TEXTURESIZEX`,
`TEXTURESIZEY`, `TEXTUREROTATION`, `MODELID`, `MODEL.CHECKSUM`, `MODEL.EMBED`, [`MODEL.NAME`], `MODEL.2D.X`,
`MODEL.2D.Y`, `MODEL.2D.ROTATION`, `MODEL.3D.ROTX`, `MODEL.3D.ROTY`, `MODEL.3D.ROTZ`, `MODEL.3D.DZ`,
[`MODEL.SNAPCOUNT`, `MODEL.S<i>X`, `MODEL.S<i>Y`, `MODEL.S<i>Z` …], `MODEL.MODELTYPE`, then one of
`MODEL.MODELSOURCE` | `MODEL.EXTRUDED.MINZ`, `MODEL.EXTRUDED.MAXZ` | `MODEL.CYLINDER.RADIUS`, `MODEL.CYLINDER.HEIGHT` |
`MODEL.SPHERE.RADIUS`.

| Key | Values | Meaning |
|---|---|---|
| region keys | `KIND=0`, `SUBPOLYINDEX=-1`, `NAME= `, `CAVITYHEIGHT=0mil` | inherited from the region object |
| `ARCRESOLUTION` | written twice, same value (once in some A6 files) | readers MUST accept the duplicate and its absence |
| `STANDOFFHEIGHT`, `OVERALLHEIGHT` | length; standoff may be negative | body bottom and top above the board surface; a sphere of radius *r* gets `STANDOFFHEIGHT=-r`, `OVERALLHEIGHT=r`; a STEP body's `OVERALLHEIGHT` is the model top |
| `BODYPROJECTION` | 0, 1 | `TBoardSide` (A.15): 0 top, 1 bottom |
| `BODYCOLOR3D` | decimal COLORREF (`0x00BBGGRR`, low byte red) integer (§4.12) | 3D colour |
| `BODYOPACITY3D` | `1.000`, `0.500`, `0.000` (3 decimals) | 0 transparent … 1 opaque |
| `BODYOVERRIDECOLOR` | `TRUE` | not specified (probably: the colour overrides the model's own colours) |
| `IDENTIFIER`, `TEXTURE` | empty or a character-code list (§4.8) | body identifier; texture file path |
| `TEXTURECENTERX`/`Y`, `TEXTURESIZEX`/`Y`, `TEXTUREROTATION` | length / Delphi float | texture mapping |
| `MODEL.MODELTYPE` | 0, 1, 2, 3; absent in many older bodies | `T3DModelType` (A.15): 0 extruded (`EXTRUDED.MINZ`/`MAXZ`), 1 generic model file (`MODELSOURCE`), 2 cylinder (`CYLINDER.RADIUS`/`HEIGHT`), 3 sphere (`SPHERE.RADIUS`) |
| `MODELID` | GUID | type 1 with `MODEL.EMBED=TRUE`: the `ID` of a `Models` record (§6.9.4); other types: an id found nowhere else (identical extruded models share one `MODELID` and `MODEL.CHECKSUM`) |
| `MODEL.CHECKSUM` | unsigned decimal | `Models` `CHECKSUM` modulo 2³² (§6.9.3); for an embedded model it MUST be the checksum of the data, or Altium drops the model (§6.9.3) |
| `MODEL.EMBED` | bool | model stored in the file |
| `MODEL.NAME` | str | model file name |
| `MODEL.2D.X`, `MODEL.2D.Y`, `MODEL.2D.ROTATION` | length, degrees | model origin and rotation on the board |
| `MODEL.3D.ROTX`/`Y`/`Z`, `MODEL.3D.DZ` | degrees, length | model orientation and Z offset |
| `MODEL.SNAPCOUNT`, `MODEL.S<i>X/Y/Z` | count, points | 3D snap points |
| `MODEL.MODELSOURCE` | `Undefined` (truncated forms `Undefin`, `Undefine` occur); **absent in A1–A3 files** | `TModelSource` |

When a cylinder or sphere model is assigned to a body, Altium Designer replaces the body outline by a 4-point square of
± radius about `MODEL.2D.X/Y`. On re-save Altium adds property keys to old body records, keeping the binary prefix. A
body is listed twice in `PrimitiveGuids`, once per body storage.

### 6.24 `BoardRegions` (A2+)

Layer-stack regions of the board (one per area of a rigid-flex board). Records `[u8 11][u32 len][block]`, `Header` =
record count; always at least one record.

* Block: region block (§6.22.2) with layer byte 56, flags1 0x0C (0x08 locked; also 0x0D), flags2 0,
  net/polygon/component 0xFFFF, hole count 0 (rigid-flex board regions with holes occur),
  then plain vertex data (§6.22.3).
* Keys: `V7_LAYER=MULTILAYER`, `NAME`, `LAYER=KEEPOUT`, `KEEPOUT=TRUE`, `ISBOARDCUTOUT=TRUE`, `KIND=0`,
  `SUBPOLYINDEX=-1`, `UNIONINDEX=0`, `ARCRESOLUTION=0.5mil`, `ISSHAPEBASED`, `CAVITYHEIGHT=0mil`,
  `OBJECTKIND=BoardRegion`, `BENDINGLINECOUNT`, [`BENDINGLINE<i>`], `LOCKED3D`, `LAYERSTACKID`; some records add
  `KEEPOUTRESTRIC=0` (sic, truncated name; regions use `KEEPOUTRESTRICTIONS`).
* `NAME`: `Default Layer Stack Region`, `Layer Stack Region 1`, or user names on rigid-flex boards.
* `LAYERSTACKID`: GUID of a substack (`V9_SUBSTACK<s>_ID` or `LAYERSUBSTACK_V8_<s>ID`, §6.1.6). Missing in some
  records; readers MUST then use the primary (first) substack.
* `LOCKED3D=TRUE`: NOTE: probably the region that stays fixed when the board is folded in 3D. A flex region cannot be
  3D-locked; when a region is made flex it gets `LOCKED3D=FALSE` and a first bending
  line, and the rigid region keeps `LOCKED3D=TRUE`.
* The outline is the polygonised board shape (arcs approximated by points); Board6 keeps the exact outline with arcs
  (§6.1.4). It equals the Board6 vertex set for boards without arcs.
* `ISSHAPEBASED=TRUE` occurs; no exact outline is stored here (except the trailing copy of §6.22.4).
* A new board of Altium Designer 26 has one record: `NAME=Default Layer Stack Region`, `OBJECTKIND=BoardRegion`,
  `BENDINGLINECOUNT=0`, `LOCKED3D=TRUE`, `LAYERSTACKID={GUID}`, outline 1000–7000 × 1000–5000 mil. The ASCII
  form exports it as a `Region` record; reopening that ASCII file turns it into a real cut-out region (§2.7).

Bending lines: `BENDINGLINE<i>=angle;radius;foldindex;x1;y1;x2;y2`.

| Field | Example | Meaning |
|---|---|---|
| angle | `-9E1`, `1.8E2` | bend angle, degrees, Delphi shortest float form; the sign is kept as entered (90 → `9E1`, −45 → `-4.5E1`) |
| radius | `1181102` (3 mm) | bend radius, iu; the default bending line has 787 402 (2 mm) |
| foldindex | 0, 1, 2 … | NOTE: probably the fold order (bends fold in the order of their fold index) |
| x1;y1;x2;y2 | iu | bend-line end points, on the region outline, **relative to the lower-left corner of the region's own bounding box** (not of the board): bending lines end exactly on their region's outline in this frame, not in absolute or board-relative coordinates |

### 6.25 `Connections6`

Ratsnest lines. Family LB: records `[u32 len][block]`, **no type byte**; `Header` = record count.
Block length 43
(A1 late onward) or 31 (oldest; only in some A1 files). Altium Designer 26 writes 43 and upgrades 31-byte records by
appending bytes 31–42. For the pads of one net it writes the records of a spanning tree with flags1 0x0C on
layer 75.

| Offset | Size | Type | Field | Meaning |
|---|---|---|---|---|
| 0 | 1 | u8 | layer | 75 (connect layer); also 74 |
| 1 | 1 | u8 | flags1 | 0x0C (also 0x00, 0x0D) |
| 2 | 1 | u8 | flags2 | 0 |
| 3 | 2 | u16 | net | `Nets6` index |
| 5 | 2 | u16 | polygon | 0xFFFF |
| 7 | 2 | u16 | component | 0xFFFF |
| 9 | 4 | | reserved | FF FF FF FF |
| 13 | 4 | i32 | x1 | end 1 X |
| 17 | 4 | i32 | y1 | end 1 Y |
| 21 | 4 | i32 | x2 | end 2 X |
| 25 | 4 | i32 | y2 | end 2 Y; zero-length lines occur |
| 29 | 1 | u8 | layer1 | V6 layer of end 1; a through-hole end takes the other end's layer |
| 30 | 1 | u8 | layer2 | V6 layer of end 2 |
| 31 | 4 | u32 | v7_layer | V7 id of the connection: 0x01030010 (CONNECT) = `10 00 03 01`; `0F 00 03 01` (Multi-Layer) in some files |
| 35 | 4 | u32 | v7_layer1 | V7 id of end 1 (0x01000001 Top, 0x0100FFFF Bottom, 0x0103000F multi-layer, mid layers 0x0100000N; 0 for layer 0) |
| 39 | 4 | u32 | v7_layer2 | V7 id of end 2 |

Bytes 35–42 are the two u32 V7 ids (`FF FF 00 01` for Bottom, `0F 00 03 01` for multi-layer). Where a connection
mode (ratsnest or broken-net marker) is stored is not specified. An empty `Connections6` is accepted by Altium Designer 26, which does not rebuild the ratsnest on open: the
board then has no connection objects and is saved with an empty storage. Writers MAY write it empty.

### 6.26 Unions: `UnionNames`, `SmartUnions`, `UnionFeatures`

#### 6.26.1 `UnionNames` (A3+)

Family UN: `u32 count`, then `count` × (`u32 union_index`, `u32 nbytes` (including the 2-byte NUL), UTF-16LE name).
`Header` = 1 when Data is non-empty; an empty list is Data = 4 zero bytes with `Header` = 1 or an empty Data with
`Header` = 0. Entries are not sorted. Names: `Unions <n>` (ordinary unions), `Interactive Length Tunings <n>`,
`Interactive Diffpair Length Tunings <n>`, `Via Stitchings`, `Via Shieldings`, `Layer Stack Tables`, `Rectangles`,
`Drill Tables`, `Imported graphics`, `Smart Pastes`, `Copper Theiving` (sic), user names. A union index set on
primitives without creating a union (e.g. by a script) has no entry here (nor in `SmartUnions`).

#### 6.26.2 `SmartUnions` (A2+)

T records, one per union with behaviour; `Header` = count. Keys: object prefix with `UNIONINDEX`, `X1`, `Y1`, `X2`,
`Y2` (bounding box), `ROTATION`, `UNIONTYPE`, `FUNIONINDEX` (normally = `UNIONINDEX`), `X1`, `Y1` again,
`PLACEHOLDERX`, `PLACEHOLDERY`, `PRIMITIVESLOCKED`, `ALIGNMENT`, `MIRROR`, then type-specific keys:

| `UNIONTYPE` | UnionNames name | Type-specific keys |
|---|---|---|
| 1 | `Drill Tables` (or `Unions`) | `FROMDOTLEGEND`, `LINEWIDTH`, `IMPERIALPREC`, `METRICPREC`, `PRIMARYUNITS`, `COLUMNCOUNT`, `COLUMNTYPE#n`, `COLUMNCAPTION#n`, `COLUMNVISIBLE#n`, `SORTED#n` …, `ADVANCEMODE` (always `FALSE`); `COLUMNTYPE` numbers as `DrillManager` `FIELDS` (§6.39) |
| 2 | `Via Stitchings` | `STEP`, `STAGGER`, `NETNAME`, `VIAPADCLEARANCE`, `PULLBACK`, `OFFSETX`, `OFFSETY`, then an embedded via property set (`DIAMETER`, `HOLESIZE`, `STARTLAYER`, `ENDLAYER` …) |
| 3 | `Layer Stack Tables` (or `Unions`) | `COLUMNCOUNT`, `COLUMN#n=[]NAME{…}[]WIDTH{…}[]COLUMNTYPE{…}`, `ADVANCEMODE` (always `FALSE`) |
| 4 | `Interactive Length Tunings` (or `Interactive Diffpair Length Tunings`) | `SX`, `SY`, `EX`, `EY`, `ISSHAPEBASED`, `MAINCONTOURVERTEXCOUNT`, vertex list `KIND<i>`… (§7.3), `CENTRALLINE*`, `TRACETUNING*`, `MODE`, `SAWTOOTH*`, `MINAMPLITUDE` … |
| 5 | `Imported graphics` | `XORIGINSIZE`, `YORIGINSIZE`, `OLEXSIZE`, `OLEYSIZE`, `OLEDATAPART<n>` = hex text of a zlib stream |
| 6 | `Via Shieldings` | as 2 |
| 7 | `Unions` | `SIZEX`, `SIZEY`, `TEXTX`, `TEXTY`, `TEXTSIZEX`, `TEXTSIZEY`, then a full copy of the `TEXT.*` properties of a TrueType text; the member is the `Texts6` record with the same union index: a text-frame union |
| 8 | `Interactive Diffpair Length Tunings` | as 4 + `OTHERNETNAME`, `TUNEDOBJECTDIFFPAIR`, `LINEOTHER<i>.*` |
| 9 | `Rectangles` | `CORNERMODE`, `LINEWIDTH` (iu), `CHAMFERFILLETSIZE`, `HOLDASPECTRATIO` |

The high word of the union index is a type tag: 0x10 for `UNIONTYPE` 2 (via stitching; usually),
0x20 for `UNIONTYPE` 6 (via shielding), 0 for every other type; such indices often have no UnionNames
entry. Many smart unions have no `UnionNames` entry at all; the type is then known only
from `UNIONTYPE`. Altium Designer 26 adds `CHECKRULESINSIDESTITCHING` and `USEDIMPROVEDREBUILD` when it
re-saves old records.

#### 6.26.3 `UnionFeatures` (A5+, feature-dependent)

Family IDT: records `[u32 union id][u32 len][text]`; `Header` = record count. Every
union id is in `UnionNames`. The only known key is `DEADCOPPER=TRUE`, on unions named `Imported graphics <n>` or
`Unions` (NOTE: probably unions whose copper may stay unconnected).

### 6.27 Pad and via templates

#### 6.27.1 `PadViaLibrary`, `PadViaLibraryCache` (A3+)

Family PVL. Data = one plain T record (the library header) followed by `n` tagged template records
`[u8 tag][u32 len][text]`; `Header` = `n` (usually 0).

* Library header keys: `PADVIALIBRARY.LIBRARYID` (GUID), `PADVIALIBRARY.LIBRARYNAME=<Local>`,
  `PADVIALIBRARY.DISPLAYUNITS=1`.
* Tag 2 = pad template (`TEMPLATE.PAD.*` keys), tag 3 = via template (`TEMPLATE.VIA.*`).
* Template keys: [`TEMPLATE.EXTERNALLINK.LIBRARYID`, `TEMPLATE.EXTERNALLINK.TEMPLATEID`], `TEMPLATE.LIBRARYID`, `TEMPLATE.TEMPLATEID`, `TEMPLATE.REVISIONID`, `TEMPLATE.TEMPLATENAME`
  (e.g. `v35h15m0mx0`, `r60_40m68_48`), `TEMPLATE.TEMPLATEDESCRIPTION`, `TEMPLATE.INTERNAL`, `TEMPLATE.REMOVEUNUSED`,
  `TEMPLATE.HASHVERSION`, `TEMPLATE.HASH` (8 hex digits), `TEMPLATE.DYNAMICNAME`, `TEMPLATE.TOLERANCE.POSITIVE`,
  `TEMPLATE.TOLERANCE.NEGATIVE`, then geometry: pad `TEMPLATE.PAD.MODE`, `.HOLESIZE`, `.HOLETYPE`,
  `.STACKDATA.COUNT`, `.STACKDATA<i>.LAYER` (V7 id as decimal), `.SHAPE`, `.SIZEX`, `.SIZEY`, `.CRPCT`,
  `.CONNECTSTYLE`, `.CUSTOMSHAPE.*` …; via `TEMPLATE.VIA.HOLESIZE`, `.STACKDATA<i>.DIAMETER`, tenting, mask expansion,
  and in some via templates `STRUCTURETYPE`, `FEATURESCOUNT`, `TYPE<i>`, `SIDE<i>`, `MATERIAL<i>` (§6.31).
* Roles: `PadViaLibrary` holds the document's own (local) templates (usually none), `PadViaLibraryCache` the
  templates of external libraries used by pads and vias. Template records can be large (hundreds of kB).
* Altium Designer 26 rebuilds `PadViaLibraryCache` on every save: an A5 131-byte placeholder with
  `Header` 0 is replaced by the template records in use. Templates of new pads carry names such as `c203h76` (NOTE: probably circle 203,
  hole 76, in 0.01 mm) or `r203_305h76_178r102`, `TEMPLATE.HASHVERSION=1.12.1.2.3.4` and
  `TEMPLATE.PAD.STACKDATA0.*` keys; the cache's `LIBRARYID` is the library GUID of new pads (§6.16.4).
* `PadViaLibrary` holds templates (`Header` > 0) in some files of eras A3–A6 (`LIBRARYNAME=<Local>`);
  `PadViaLibraryLinks` may then be non-empty. Template names may be user-chosen or generated (`c152hn76`,
  `v60h30m0mx0`). These templates form the board's local pad and via library.
* Templates from an external pad/via library (`.PvLib`), as Altium Designer 26 writes them:
  * Adding a library template to the board's local library writes one tagged entry (tag 2) to
    `PadViaLibrary` (`Header` 0 → 1): a copy of the library template with a **new** `TEMPLATE.TEMPLATEID`,
    `TEMPLATE.LIBRARYID` = the board's own `PADVIALIBRARY.LIBRARYID`, `TEMPLATE.INTERNAL=TRUE`, and two keys in front,
    `TEMPLATE.EXTERNALLINK.LIBRARYID` and `TEMPLATE.EXTERNALLINK.TEMPLATEID`, holding the `.PvLib`'s library id and the
    library template's id. Name, `HASH`, `HASHVERSION` and geometry keys are copied. `PadViaLibraryCache`,
    `PadViaLibraryLinks` and `PadViaCacheLibraryLinksSection` are unchanged.
  * Placing a pad from a library template adds such an entry for that template too,
    one `PadViaLibraryLinks` record for the new pad pointing to the entry's new `TEMPLATEID` (§6.27.2), and a
    `PadViaCacheLibraryLinksSection` entry with flag 1 (§6.27.3).
  * Unlinking the pad from its library removes the pad's `PadViaLibraryLinks` record and sets
    its `PadViaCacheLibraryLinksSection` flag to 0 with a cache template index; the `PadViaLibrary` entries, with their
    `EXTERNALLINK` keys and `INTERNAL=TRUE`, stay as they were, and the template keeps its name.
  * So `PadViaLibrary` entries are the board's copies of external-library templates; `TEMPLATE.EXTERNALLINK.*` names
    their source.
* Removing a non-empty `PadViaLibraryCache` while `PadViaCacheLibraryLinksSection` points into it makes Altium
  Designer 26 skip every primitive storage silently (pads, tracks, texts, bodies, wide strings; classes, rules, board
  and `BoardRegions` are kept), and a re-save writes them empty. Files with neither storage,
  or with a cache and no links, load normally, and the re-save rebuilds both. Writers MUST keep the cache and the links consistent
  or omit both. NOTE: The trigger is probably the links pointing into a missing cache.

#### 6.27.2 `PadViaLibraryLinks` (A3+)

T records: `PRIMITIVEINDEX`, `PRIMITIVEOBJECTID` (`Pad`/`Via`), `TEMPLATELINK.LIBRARYID`, `TEMPLATELINK.TEMPLATEID`;
index into `Pads6`/`Vias6`. The template id is found among the `PadViaLibrary` templates (not the cache). Altium
Designer 26 writes a record for each pad placed from an external pad/via library and removes it when the pad is
unlinked (§6.27.1).

#### 6.27.3 `PadViaCacheLibraryLinksSection` (late A5+)

Family F10: `Header` × 10-byte entries.

| Offset | Size | Type | Field | Meaning |
|---|---|---|---|---|
| 0 | 1 | u8 | flag | 0; 1 exactly for the primitives listed in `PadViaLibraryLinks` (a pad placed from an external library: 1; after unlinking: 0) |
| 1 | 4 | u32 | primitive index | 0-based `Pads6` or `Vias6` index |
| 5 | 1 | u8 | object type | 2 pad, 3 via (`TObjectId`, A.9) |
| 6 | 4 | u32 | template index | flag 0: 0-based index of a `PadViaLibraryCache` template record. Flag 1: NOTE: probably the 0-based index of the pad's template among the `PadViaLibrary` entries |

Pad entries come first, then via entries; per type the indices run 0 … count−1. `Header` = `Pads6` + `Vias6` counts
(some files without pads or vias have an empty stream). NOTE: It probably links each pad and via to the cached
template it was placed from. Altium Designer 26 writes one entry per pad (`[0][pad index][2][template index]`)
and the storage in every file. It also writes one via entry `[0][0][3][template index]` per counterhole,
**before** the pad entries, with primitive index 0 (§6.44).

### 6.28 `UniqueIDPrimitiveInformation` (A3+)

T records with exactly `PRIMITIVEINDEX`, `PRIMITIVEOBJECTID`, `UNIQUEID`, in that order; `Header` = count.

* `PRIMITIVEOBJECTID` is always `Pad`: one record for every pad, in increasing index order.
* `UNIQUEID` is 8 capital letters; it comes from the footprint, so it repeats across components with the same
  footprint and is unique only within a component.
* Altium Designer 26 adds a record only for pads; bodies, regions, tracks and texts add nothing, so the
  storage holds `Pad` records only.

### 6.29 `PrimitiveParameters` (A3+, static entry 31)

Groups: a group header record followed by `COUNT` parameter records. `Header` = number of group headers.

| Group header key | Type | Meaning |
|---|---|---|
| `PRIMITIVEID` | 8 letters | `UNIQUEID` of the owning component |
| `ID` | `Component#<n>` | component index (absent in older files) |
| `APPURTENANCE` | `System`, `Footprint`, absent | `TParameterAppurtenance` (A.14) |
| `VARIANTGUID` | `''`, `System`, `Footprint`, a GUID without braces, `System<GUID>`, `Footprint<GUID>` | variant the group belongs to: the GUID is the `UniqueId` of a `[ProjectVariant<n>]` section of the project file, upper case |
| `COUNT` | int | number of parameter records that follow |

Usual sequence per component: `APPURTENANCE=Footprint` (`COUNT=0`), `APPURTENANCE=System` (`COUNT=0`), then
`VARIANTGUID=''` with the component's parameters. Variants add the same three groups per component and variant:
`Footprint<GUID>` and `System<GUID>` (with the matching `APPURTENANCE`, usually `COUNT=0`), then `<GUID>`
with the component's parameters, each either `NAME` + `ISINHERITED=TRUE` without `VALUE` (the base value applies) or
`NAME` + `VALUE` (the variant's value, possibly equal to the base value; alternate parts add names the base group
lacks). Groups occur for fitted, not-fitted and alternate-part components alike, and
for components the variant does not list. Many boards of variant projects have no such groups: the not-fitted state
itself is not stored in the PcbDoc at all, only in the project (`Variation<n>=…|UniqueId=\<sheet>\<part>|Kind=1`,
matched to `Components6` `SOURCEUNIQUEID`). When Altium writes variant groups is not specified (NOTE: probably when
variant parameter values are transferred to the PCB). They occur in files whose newest `FileVersionInfo` entry is
`Release 17.0` or later. Parameter record: `NAME`, `VALUE`,
[`ISINHERITED`], [`UNICODE=EXISTS`, `UNICODE__NAME`, `UNICODE__VALUE`], [`ISIMPORTED=TRUE`] (last). Altium Designer 26
adds the `APPURTENANCE` groups and `ID` keys missing from old files when it re-saves them.

### 6.30 `ExtendedPrimitiveInformation` (A2+)

Mask expansion of free copper primitives. T records: `PRIMITIVEINDEX`, `PRIMITIVEOBJECTID` (`Fill`, `Track`,
`Region`, `Arc`; never `Pad` in PcbDoc), `TYPE=Mask`, `SOLDERMASKEXPANSIONMODE` (`None`/`Rule`/`Manual`),
[`SOLDERMASKEXPANSION_MANUAL`] (length), `PASTEMASKEXPANSIONMODE`, [`PASTEMASKEXPANSION_MANUAL`]. Index into the named
storage.

### 6.31 `ViaStructures`, `ViaStructureManager` (feature-dependent)

* Altium Designer 26 keeps both storages on re-save; `ViaStructureManager` may grow from 1
  to 2 records.
* `ViaStructures`: T records `PRIMITIVEINDEX` (into `Vias6`), `VIASTRUCTUREINDEX` (known value 0).
* `ViaStructureManager`: one or two records `STRUCTURETYPE` (12 or 2; `TViaStructureType`, A.17), `FEATURESCOUNT=5`,
  `TYPE<i>` 0–4 (`TViaStructureFeatureType`), `SIDE<i>=2` (`TViaStructureFeatureSide`: both), `MATERIAL<i>=`.
  NOTE: These are probably the definitions that `VIASTRUCTUREINDEX` selects.
* `ViaInstancing`: binary prototype/instance grouping of vias (§6.41); not written by Altium Designer 26.

### 6.32 Option storages

One T record each. `Header` = 1 in A1–A5, **0 in A6** although the record is present (§3.6). Altium Designer 26
writes 0 and reads the record whether `Header` is 0 or 1.
On re-save `REPORTFILENAME` changes and A1 `Design Rule Checker Options6` records gain 7 keys.

| Storage | Keys |
|---|---|
| `Advanced Placer Options6` | `RECORD=AdvancedPlacerOptions`, `PLACELARGECLEAR`, `PLACESMALLCLEAR`, `PLACEUSEROTATION`, `PLACEUSELAYERSWAP`, `PLACEBYPASSNET1`, `PLACEBYPASSNET2`, `PLACEUSEADVANCEDPLACE`, `PLACEUSEGROUPING` |
| `Design Rule Checker Options6` | `RECORD=DesignRuleCheckerOptions`, `DOMAKEDRCFILE`, `DOMAKEDRCERRORLIST`, `DOSUBNETDETAILS`, `REPORTFILENAME` (may hold a local path), `EXTERNALNETLISTFILENAME`, `CHECKEXTERNALNETLIST`, `MAXVIOLATIONCOUNT`, `REPORTDRILLEDSMTPADS`, `REPORTINVALIDMULTILAYERPADS`, `RULESETTOCHECK`, `ONLINERULESETTOCHECK` (NOTE: probably comma lists of rule kind numbers), `INTERNALPLANEWARNINGS`, `VERIFYSHORTINGCOPPER`, (A2+) `REPORTBROKENPLANES`, `REPORTDEADCOPPER`, `DEADCOPPERMINAREA`, `REPORTSTARVEDTHERMALS`, `MINSTARVEDCOPPERPERCENT`, `REPORTSTRADLINGHOLES`, `REPORTHOLESINVOIDS`, [`INCLUDEPCBHEALTH`] |
| `Pin Swap Options6` | `RECORD=PinSwapOptions`, `QUIET`, `APPROXIMATEPINPOSITIONS`, `ALLOWPARTIALLYROUTEDCONNECTIONS`, `VIAPENALTYSTATE`, `CROSSOVERRATIO`, `VIAPENALTYVALUE`, `IGNORENETS`, `IGNORENETCLASSES`, `IGNORECOMPONENTS`, `IGNOREDIFFERENTIALPAIRS`, `HEURISTICNAME`, `HEURISTICONOFFSTATE`, `HEURISTICWEIGHTVALUE` |

### 6.33 Violations

#### 6.33.1 `T<Kind>Violation` storages (A1 late+)

One storage per violation class, named after the class and cut to 31 characters (`TClearanceViolation`,
`TSilkToSolderMaskClearanceViola`); present only when the document holds violations of that class. `Header` = count.

Keys: object prefix, `RULEINDEX` (`Rules6` record index), `PRIM1ID`, `PRIM1INDEX`, [`PRIM2ID`, `PRIM2INDEX`] (object
word + index into that object's storage), `DESCRIPTION` (Messages panel text), `INVOLVEDPRIMCOUNT`, then
class-specific geometry: `LOCATION1.X/Y`, `LOCATION2.X/Y`, `LOCATION.X/Y` + `CIRCLERADIUS`, `VIOLATION.X/Y`,
`FX1`/`FY1`/`FX2`/`FY2`, `P<i>.X/Y/Z`, `POLY<i>.CONTOUR<j>.VX<k>` …, `LAYERCOUNT`/`LAYER<i>`, `ACUTEANGLE`,
`PRIMHELPID`/`PRIMHELPINDEX`, `ISHOLECLEARANCEVIOLATION`.

Object words: `Track`, `Pad`, `Via`, `Text`, `Net`, `Arc`, `Component`, `PolyRegion` (NOTE: probably a pour piece), `Board`
(index 0), `Rule`, `ComponentBody`, `Fill`, `Poly`, `DifferentialPair`, `NoObject`, `Daisy_MidDriven`. Stale
references occur (a `Poly` index in a file without polygons).

Writers that reorder rules or primitives MUST rewrite or drop these storages. Altium Designer 26 renumbers
`PRIM<n>INDEX` when it reorders primitives, removes the storage of a violation class that no longer occurs, and adds
`INVOLVEDPRIMCOUNT` and `KEEPOUT` to old records.

#### 6.33.2 `WaivedViolations` (A3+, static entry 33)

T records: `RULEINDEX`, `PRIM1KIND`, `PRIM1INDEX`, `PRIM2KIND`, `PRIM2INDEX` (object words as above), [`UNICODE`],
`CREATEDAT` (ISO 8601 UTC with milliseconds), `AUTHORID` (GUID without braces), `AUTHORTITLE` (a person's name),
[`UNICODE__AUTHORTITLE`], `SOURCE` (`Portal`, `Vault`), `COMMENT`. `Header` = count. `AUTHORTITLE` is personal data.

#### 6.33.3 `Violations6` (A1 only) and P5 `Violations`

Family F276: records `[u32 272][272-byte entry]`. A FileVersionInfo
message says they are not loaded; Altium Designer 26 removes the storage on re-save. Readers MAY skip it.

| Offset (after the length) | Size | Type | Field | Meaning |
|---|---|---|---|---|
| 0 | 2 | u16 | kind 1 | `TObjectId` of the first object |
| 2 | 4 | u32 | index 1 | index in that object's storage; 0xFFFFFFFF with kind 0 |
| 6 | 2 | u16 | kind 2 | `TObjectId` of the second object; 16 = rule |
| 8 | 4 | u32 | index 2 | |
| 12 | 4 | u32 | rule index | 0-based `Rules6` index |
| 16 | 1 + 255 | ShortString | description | violation text; the bytes after the string are stale memory |

The `Violations` storage of PCB 5.0 files (§2.8) has the same layout.

### 6.34 `Coordinates6`

Coordinate markers; usually empty. Keys: object prefix with `PRIMITIVELOCK`, `X`, `Y`, `SIZE`,
`LINEWIDTH`, `TEXTHEIGHT`, `TEXTWIDTH`, `FONT`, `STYLE` (`Brackets`), `ROTATION`, `USETTFONTS`, `BOLD`, `ITALIC`,
`FONTNAME`. The coordinate's text
(e.g. `0,0 (mil)`) is a `Texts6` record with header bytes 9–10 = the coordinate's index; its cross lines are not stored
as tracks. Owned texts are not exported to the ASCII form.

### 6.35 `EmbeddedBoards6`

Embedded board arrays (panels): each record places `ROWCOUNT` × `COLCOUNT` copies of another PcbDoc, the child
board, into this document.

Keys, in stored order: object prefix (§6.0.2; `LAYER` is the array object's own layer, `LAYER_V7` for
mechanical layers above 16), `X1`, `Y1`, `X2`, `Y2`, `ROTATION`, `ISVIEWPORT`, `VIEWPORTX1`, `VIEWPORTY1`,
`VIEWPORTX2`, `VIEWPORTY2`, `VIEWPORTSCALE`, `VIEWPORTVISIBLE`, `VIEWPORTTITLE`, `FONTNAME`, `FONTSIZE` (iu),
`FONTCOLOR`, `VISIBLELAYERS`, [`TRANSMITLAYERS`], `DOCUMENTPATH` [+ `UNICODE__DOCUMENTPATH`, §4.7], `X`, `Y`,
`ROWSPACING`, `COLSPACING`, `ROWCOUNT`, `COLCOUNT`, `MIRROR`, `ORIGINMODE` (`TEmbeddedBoardOriginMode`, A.17). The
viewport and font keys are missing from some old records.

| Key | Meaning |
|---|---|
| `X`, `Y` | the array's location: where the reference point (below) of copy (0, 0) lands; also the pivot of `ROTATION` and the mirror line of `MIRROR`. Altium Designer 26 draws a small red cross there |
| `ORIGINMODE` | the child board's reference point: **1** = lower-left corner of the bounding box of the child's board outline (`Board6` outline, §6.1.4); **0** = the child's user origin (`Board6` `ORIGINX`, `ORIGINY`, §6.1.3). Child objects outside the outline do not move the mode-1 reference point (they are drawn, outside the copy) |
| `COLSPACING`, `ROWSPACING` | pitch, reference point to reference point, between columns (local X) and rows (local Y); not the gap between boards (column and row margins, i.e. the gaps between boards, are not stored) |
| `COLCOUNT`, `ROWCOUNT` | number of columns and rows; columns run along local +X, rows along local +Y, copy (0, 0) at the reference point |
| `MIRROR` | `TRUE`: the whole array is mirrored in X (local x → −x) before the rotation, so it extends to the left of `X`. In the editor display the child's layers are not swapped: top-layer objects keep the top-layer colour |
| `ROTATION` | degrees, counter-clockwise, any angle; rotates the whole array rigidly about (`X`, `Y`), after the mirror: copies are not rotated about their own centres |
| `X1`, `Y1`, `X2`, `Y2` | cached extent of the array **before rotation** (after the mirror), in panel coordinates (formula below). Recomputed from the child on load and written on save; kept as stored when the child cannot be loaded. The rotated box (this rectangle rotated about (`X`, `Y`)) is not stored |
| `DOCUMENTPATH` | path of the child PcbDoc, relative to the folder of this document (`<name>.PcbDoc`, `..\<folder>\<name>.PcbDoc`); absolute paths occur. Altium Designer 26 resolves it against the panel's folder, and re-saves an absolute path that points into that folder as the bare file name. A child that cannot be found is drawn as the text `No source` at (`X`, `Y`) with the cross; the record is kept unchanged |
| `TRANSMITLAYERS` | which child layers are drawn: `SerializeLayerHash.Version=2,ClassName=TLayerToBoolean,<V7 id>=0,…` (decimal V7 ids, §5.7.2); a layer listed with 0 is not shown in any copy, layers not listed are. Missing in most records (= all layers). Example: `16908289=0` (Mechanical 1 off) |
| `VISIBLELAYERS` | a layer-set string in the `Board6` `TOGGLELAYERS.SET` syntax (`Signal.All~0_Signal.Include~SerializeLayerHash…,16777217=1_Mechanical.All~0_…`, groups Signal, Mechanical, Internal, Standard, Dielectric; `All~-1` = whole group). It has **no** effect on what Altium Designer 26 draws (every layer is drawn whatever it lists); it is kept on save, with `=0` entries dropped. Readers SHOULD ignore it and use `TRANSMITLAYERS` |
| `ISVIEWPORT` and `VIEWPORT…` | see viewports below |
| `FONTNAME`, `FONTSIZE`, `FONTCOLOR` | font of the viewport title; `FONTSIZE` in iu (usually 500000 = 50 mil), `FONTCOLOR` a colour number (§4.12; usually 16777215) |

**Placement**. Let *ref* be the reference point chosen by `ORIGINMODE`, *s* = −1 when `MIRROR=TRUE` and +1
otherwise, and *R* the rotation by `ROTATION` counter-clockwise. A point *p* of the child board, in child coordinates,
appears in copy (*i*, *j*) (row *i* = 0 … `ROWCOUNT` − 1, column *j* = 0 … `COLCOUNT` − 1) at

    l = p − ref + (j · COLSPACING, i · ROWSPACING)
    panel point = (X, Y) + R · (s · l.x, l.y)

Every child primitive is drawn this way, including the board shape and objects outside the board outline; angles of
child objects add `ROTATION` (and are reflected when mirrored). This holds for both `ORIGINMODE` values, with or
without mirror, for any rotation.

**Extent**. With (*bx1*, *by1*)–(*bx2*, *by2*) the bounding box of the child's board outline, the stored
rectangle is

    x from X + s·(bx1 − ref.x)  to  X + s·(bx2 − ref.x + (COLCOUNT − 1) · COLSPACING)   (ordered, smaller first)
    y from Y + by1 − ref.y      to  Y + by2 − ref.y + (ROWCOUNT − 1) · ROWSPACING

It reproduces `X1`…`Y2` exactly, except for stale rectangles of children whose outline changed
after the panel was saved. So the stored rectangle is never rotated: a reader that draws it as the array's outline MUST rotate it
about (`X`, `Y`) by `ROTATION`.

**Viewports** (`ISVIEWPORT=TRUE`). A viewport array shows the child rectangle
`VIEWPORTX1`,`VIEWPORTY1`–`VIEWPORTX2`,`VIEWPORTY2` (child coordinates) magnified by `VIEWPORTSCALE`, in place of the
whole board: the extent formula above holds with the viewport rectangle as the box, the viewport's lower-left corner as
*ref* (`ORIGINMODE` is 1 in viewports) and each copy (*bx2* − *bx1*) × `VIEWPORTSCALE` by (*by2* − *by1*) ×
`VIEWPORTSCALE` in size. A viewport usually shows a part of its own document, `DOCUMENTPATH` naming the file
itself. Altium Designer 26 draws a viewport in the PCB editor only as a dashed frame of the extent with a short text
centred under it (NOTE: probably `VIEWPORTTITLE` in the title font); the child content is not drawn. How the content
is placed is not specified (NOTE: probably by the formula with the scale applied about *ref*). `VIEWPORTVISIBLE` is
`TRUE`.

Readers that cannot open the child file SHOULD draw the stored rectangle (rotated) as an empty frame. Writers SHOULD
write `X1`…`Y2` from the extent formula (Altium Designer 26 recomputes them anyway when the child is found).

### 6.36 `ConstraintManager` (A5+, static entry 34)

Family ONE, `Header` = 1. Data = `[u32 nbytes][UTF-16LE text]`; the text is base64 of a zlib stream. Inflated it is
usually empty, otherwise an XML document whose root is `ConstraintDocument` (namespace
`http://altium.com/ns/ConstraintManager2`, `SerializerVersion="1.0"`) with constraint sets, scope expressions, a
clearance matrix and advanced rules (rule items carry the rule `UNIQUEID` and name).

### 6.37 `LayerKindMapping` (A4+)

Family ONE, `Header` = 1:

| Offset | Size | Type | Field | Meaning |
|---|---|---|---|---|
| 0 | 4 | u32 | nbytes | byte length of the version string incl. NUL: 8 |
| 4 | 8 | UTF-16LE | version | `1.0` + NUL |
| 12 | 4 | u32 | stamp | 0 when count = 0. Altium Designer 26 ignores the stored value: when it reads the mapping it writes a value that depends only on the set of entries (not on their order, the layer names, which mechanical layers are enabled, the `MECHKIND` keys or the rest of the board), e.g. 0x5B00F52C for (57, 15), 0xC78C9AAA for (58, 30), 0xC9D690F5 for (57, 4), 0xBDFDB674 for (58, 15); when it has to create the storage it writes a different value each time, and the next re-save brings back the fixed value. Older releases may write other values for the same entries (e.g. 0x1AE548CF for (58, 30)), which Altium Designer 26 replaces. So one mapping can occur with more than one value. How the value is computed is not specified; it is not a CRC of the entry bytes. Readers ignore it; writers MAY write 0 |
| 16 | 4 | u32 | count | 0 … 20 |
| 20 | 8 × count | (u32, u32) | entries | (layer, kind): layer = V6 number 57–72 for Mechanical 1–16, `0x04000000 \| n` for Mechanical *n* ≥ 17; kind = `TMechanicalLayerKind` (A.5) |

Entries are not necessarily sorted; Altium Designer 26 writes them in layer order in a board (not in a `.PcbLib`,
`PCBLIB-FORMAT.md` §6.7) and drops an entry of kind 0. They
normally equal the Board6 `MECHKIND` values of the V9 cache (§6.1.6.3); some files have entries and no `MECHKIND`
keys. When they disagree, the mapping wins: Altium Designer 26 rewrites
`MECHKIND` from it, restores removed `MECHKIND` keys from it, and uses `MECHKIND` only when the mapping is empty or
the storage is missing; an entry for a disabled mechanical layer is dropped. In a `.PcbLib` the mapping governs in the same
way (`PCBLIB-FORMAT.md` §9.2). Altium Designer 26 writes
the storage in every file; setting layer kinds in
the layer stack adds one entry per kind, e.g. (57, 15) for Mechanical 1 = Dimensions, (0x04000014, 18) for
Mechanical 20 = Fab Notes, (71, 11) and (72, 12) for a courtyard pair on Mechanical 15/16.

### 6.38 `PrimitiveGuids` (late A5+, all A6)

Family F24: `Header` × 24-byte entries; `Data` length = 24 × `Header`.

| Offset | Size | Type | Field | Meaning |
|---|---|---|---|---|
| 0 | 4 | u32 | a | object code: high byte = storage, low byte = object type (below) |
| 4 | 4 | u32 | b | **record index in that storage**; it keeps counting across different `a` within one storage (rules, dimensions) |
| 8 | 16 | GUID | guid | binary GUID; kept byte-identical on re-save when the storage is present; new GUIDs are created when the storage is missing |

Codes written by Altium Designer 26:

| a | Objects |
|---|---|
| 0x0053, 0x0054, 0x1D62, 0x2016 | one entry each on every board (meaning not specified) |
| 0x0116 | classes (`Classes6`) |
| 0x0208 | nets |
| 0x040A | polygons |
| 0x05xx | dimensions; low byte = 10 + dimension kind (0x0511 kind 7 … 0x0514 kind 10) |
| 0x0615 | coordinates |
| 0x0807 | connections |
| 0x09xx | rules (low byte varies with the rule) |
| 0x0D01 | arcs |
| 0x0E02 | pads |
| 0x1004 | tracks |
| 0x1105 | texts |
| 0x1359 / 0x1459 | `Regions6` / `ShapeBasedRegions6` |
| 0x155A / 0x165A | `ComponentBodies6` / `ShapeBasedComponentBodies6` (a body appears once per storage) |

The low byte equals the object type for arcs (1), pads (2), tracks (4), texts (5), connections (7), nets (8) and
polygons (10); whether the high and low bytes have a meaning beyond the codes listed is not specified. A blank board
has 53 entries (0x0053, 0x0054, 14 classes, 35 rules, 0x1D62, 0x2016). `b` is not an index within a run of equal
`a`. Readers MAY ignore the storage. A file without `PrimitiveGuids` loads normally and gets the storage with new
GUIDs on save.

### 6.39 `DrillManager` (A5+, feature-dependent)

Family DM. Hole-tool grouping cache; `Header` = 1; the layout below consumes every stream.

| Part | Type | Field | Meaning |
|---|---|---|---|
| start | i32 | marker | −1 |
| | u32 | n | groups in the main list |
| group × n | | group | see below |
| | u32 | S | sub-lists: usually 0, sometimes 1 |
| sub-list × S | i32 | key | known value 0 |
| | u32 + groups | n2 groups | as the main list |

Group = `u32 len` + one text record (§3.2, with NUL), then `u32 m` + `m` × u32 `Pads6` indices, then `u32 k` + `k` ×
u32 `Vias6` indices. Text keys:

| Key | Values | Meaning |
|---|---|---|
| `HOLEMARK` | text | not specified (probably: drill symbol) |
| `LAYERPAIR` | 0, 1, 2 | not specified (probably: drill pair) |
| `OBJECTID` | `Pad`, `Via` | object kind of the group |
| `TOOLSIZE`, `TOOLLENGTH` | length | not specified (probably: hole size and slot length) |
| `HOLETYPE` | 0, 1, 2 | `TExtendedHoleType`: round, square, slot (A.12) |
| `SHAPE` | `ROUND`, `RECTANGLE`, `ROUNDEDRECTANGLE`, `OCTAGONAL` | pad shape |
| `PLATED` | `TRUE`/`FALSE` | |
| `TEMPLATENAME`, `TEMPLATEDESCRIPTION` | text | pad/via template (§6.27) |
| `HOLEPOSITIVETOLERANCE`, `HOLENEGATIVETOLERANCE` | length; `214748.3647mil` = unset | |
| `DRILLTYPE` | 0, 1, 3 | 3 = counterhole group; pads are listed with 0 whatever their own drill type |
| `VIASTRUCTURETYPE` | 0, 1, 2, 4, 12 | `TViaStructureType` (A.17) |
| `VIASTRUCTUREDESCRIPTION`, `VIAFEATUREDESCRIPTION` | text | |
| `COUNTERHOLEDEPTH`, `COUNTERHOLEANGLE` | length, angle | counterhole group (§6.44): `COUNTERHOLEANGLE` is copied from the entry's `Ang` |
| `FIELDS` | list of numbers 0–15 | the drill-table columns that distinguish the group; 16 numbers like the 16 `COLUMNTYPE` numbers of a `SmartUnions` drill table (`UNIONTYPE` 1, §6.26.2), but numbered differently (below). The `COLUMNTYPE` numbers are: 0 Symbol, 1 Count, 2 Hole Size, 3 Hole Length, 4 Routed Path Length, 5 Plated, 6 Hole Type, 7 user captions (e.g. Description, Drill Layers, Tolerance), 8 Drill Layer Pair, 9 Via/Pad, 10 Pad Shape, 11 Template, 12 Description, 13 Hole Tolerance, 14 Hole Tolerance (+), 15 Hole Tolerance (−). Some groups leave numbers out (e.g. {6, 7}, {7}, {5, 7}, {4, 7}). The lists are computed from the pads on every save: a number is left out when the group's members differ in a property that does not split the group. Pads differing in pad shape leave out 6 and 7; in pad size or copper offset, 7; a counterhole angle of 90 removes 15. Plating, hole type, slot and hole tolerance split the group; drill type and rotation neither split nor remove. The `FIELDS` numbering is not the `COLUMNTYPE` numbering: 7 is left out exactly when the group's members differ in template, so a different pad size or offset, which changes the template name, removes 7; 6 is left out only when the members differ in top-layer shape (groups with mixed round and rectangular pads may keep it); 4 is left out in via groups whose vias differ in layer span and in some counterhole groups. So 4, 6 and 7 behave as *drill layer pair*, *pad shape* and *template*, which are `COLUMNTYPE` 8, 10 and 11. Number 5 is left out exactly in the pad groups that also list vias (stale groups that list nothing may lack it too), and Altium Designer 26 recomputes it so on re-save; so 5 behaves as *Via/Pad*, `COLUMNTYPE` 9. These four numbers are each `COLUMNTYPE` − 4. NOTE: The whole list is probably numbered `COLUMNTYPE` (n + 4) mod 16. Hiding drill-table columns does not change them: every group of new boards lists 0–15 whatever columns are shown; the drill table's own `SmartUnions` record lists only the shown columns (default 12: types 0, 1, 2, 5, 6, 8, 9, 10, 11, 12, 14, 15; hiding one removes its entry and renumbers `COLUMNTYPE#n`). A panel's `DrillManager` that belongs to none of its own pads is dropped on re-save |

Pad indices are unique and in range; the via lists normally cover every via exactly once.
The storage is recomputable (NOTE: probably the drill table's hole-size grouping); readers MAY ignore it. Altium
Designer 26 creates it when the board gets its first hole and rebuilds it on every save, creating it where the input
lacked it; it lists a pad whose drill type was lost for want of block 5 (§6.16.7) with `DRILLTYPE=0`. Template names
there look like `c203h76o25_13`. A file without `DrillManager` loads normally and gets it rebuilt
byte-identical. Each counterhole adds a via-type group with `DRILLTYPE=3`, a via list of
zeros (`0,0,0,0` for four counterholes), `TOOLSIZE` and `COUNTERHOLEDEPTH` (§6.44).

### 6.40 `LettersGeometry` (A5+, feature-dependent)

Family LG. Cache of the outline geometry of TrueType text glyphs, one group per font instance; `Header` = number of
groups. The layout below consumes every `Data` and `PrimIndexes` stream.

`Data` = `Header` × group:

| Part | Size | Type | Field | Meaning |
|---|---|---|---|---|
| group | 4 | u32 | nglyphs | glyphs in this group |
| | … | glyph × nglyphs | glyphs | sorted by character |
| | 4 | u32 | m | number of referencing texts |
| | 4 × m | u32 × m | text indices | 0-based `Texts6` indices, sorted ascending |

Glyph:

| Offset | Size | Type | Field | Meaning |
|---|---|---|---|---|
| 0 | 2 | u16 | char | UTF-16 code unit |
| 2 | 4 | i32 | left | left side bearing: usually the outline's minimum x |
| 6 | 4 | i32 | zero | always 0 |
| 10 | 4 | u32 | advance | advance width in iu at the text's height |
| 14 | 8 | u64 | len | byte length of the body |
| 22 | len | body | outline | see below |

Body: `u32` = `len` − 4, `u32 ncontours`, `ncontours` × u32 contour flags (1 = hole, counter-clockwise; 0 = outer
contour, clockwise), then per contour `u32 npts` + `npts` × (f64 x, f64 y): polygon points in iu relative to the glyph
origin (baseline, pen position), y up; curves are already flattened. The glyph is placed by the text's own
position, rotation and mirror (§7.8).

* A group's referenced texts share font name, bold, italic and height (except in stale groups).
  Its glyph set is the set of characters of the texts' underlying and converted strings, plus occasional leftovers.
  Normally every TrueType text of a file is referenced.
* Stream `PrimIndexes` (same storage): per group, in `Data` order, `u32 n` + `n` × (`u32 object type`, `u32 index`)
  for non-text users of the group (known object type: 13, dimension, with a `Dimensions6` index),
  then `u32 m` + `m` × u32 (m = 0 usually, else 1). Usually `Header` × 8 zero bytes. The value of a
  one-element second list is the index of a `Texts6` text that is not in that group or out of range;
  Altium Designer 26 computes and writes such a value itself (e.g. from group 1 to a text of
  group 0) and recomputes it on every save, restoring a changed value or an emptied list. Its meaning is not specified; writers MAY write m = 0. The value may name a text of another group, a text in no
  group, a text of the group itself, or no text at all (a value beyond the `Texts6` count); it is not an index into
  `Components6`, `Polygons6` or `Nets6`.
* The storage is a cache that can be rebuilt from the texts and fonts. Readers MAY ignore it. Altium Designer 26
  creates it (`Data`, `Header`, `PrimIndexes`) with the first TrueType text, creates it on re-save in files whose input
  lacked it, and rebuilds it when glyphs change (a changed dimension suffix can add a group). A
  removed `LettersGeometry` is rebuilt, not necessarily with the same size (same `Header` and
  `PrimIndexes`).

### 6.41 `ViaInstancing` (A6, feature-dependent)

Family VI. Groups `Vias6` records by identical prototype via; `Header` = number of prototypes. Per
prototype:

| Part | Size | Type | Field | Meaning |
|---|---|---|---|---|
| prototype | 1 + 4 + L | `u8 3`, `u32 L`, block | prototype via | a full `Vias6` primitive record (e.g. L = 321, 330, 351); equal to its instances' records in bytes 21–30 and from byte 74 on |
| | 4 | u32 | n | number of instances |
| instance × n | 4 | u32 | via index | 0-based `Vias6` index |
| | 4 | u32 | 0x40 | constant 64 |
| | 21 | bytes | via[0:21] | the via's block bytes 0–20 (layer, flags, net, …, X, Y) |
| | 43 | bytes | via[31:74] | the via's block bytes 31–73 (connection fields … union index) |
| | 4 | u32 | c | plane-connection table rows (e.g. 0 or 1) |
| | 4 | u32 | row size | 30; present only if c > 0 |
| | c × 30 | rows | plane table | as in the via block (§6.15) |
| | 4 | u32 | 9 | length of the next part |
| | 9 | bytes | final part | as the via block's last 9 bytes |
| | 4 | u32 | 0 | |

The stream ends with `u32 0`. The instances cover every via exactly once. `Vias6` still holds every
via in full, so readers MAY ignore the storage (NOTE: probably a cache for fast via handling). Altium Designer 26 does not
write it: on re-save it drops the storage without loss. Writers SHOULD NOT write it.

### 6.42 `RegionHoles` (A6, feature-dependent)

NOTE: Probably the arc-exact holes of polygon-pour pieces, which `Regions6` stores only as polygons. `Header`
= number of entries.

| Part | Type | Field | Meaning |
|---|---|---|---|
| start | u32 | n | entries (= `Header`) |
| entry | u32 | region index | 0-based `Regions6` index, not sorted; every region with holes once |
| | u32 | nholes | = the region's `HOLECOUNT` |
| hole × nholes | u32 | nseg | segments of the hole |
| | (nseg + 1) × 37 B | vertices | shape-based vertex (§6.22.4); the last repeats the first |
| end | u32 | 0 | |

Readers MAY ignore it.

### 6.43 `RuleAdditionalData` (A5, feature-dependent)

`Header` = 1. One record: `u32` rule index (0-based `Rules6` index; a `Clearance` rule), `u32` byte
length, UTF-16LE text = base64 of a zlib stream. Inflated: `Arc=Arc|Arc=Track|…|Hole=Text`, a list of
`ObjectKind=ObjectKind` pairs, NOTE: probably the enabled cells of the clearance rule's object-kind matrix.
Altium Designer 26 writes no `RuleAdditionalData` for the default clearance rule of a new board, nor after matrix
cells are edited or a second clearance rule is added; when it writes one is not specified (§10). It keeps an existing
one, with `Rules6`, byte for byte. The rule index is the first `Clearance` rule in `Rules6` order, and the pair list
is symmetric: either exactly the ordered pairs that have a non-zero value in that rule's `OBJECTCLEARANCES` (hole
pairs, listed with 0, are absent), or, when `OBJECTCLEARANCES` is empty, all 100 pairs except Hole–Hole, Hole–Via
and Via–Hole. The storage occurs in files whose newest `FileVersionInfo` entry is `Release 23.10`. NOTE: It was
probably written only by Altium Designer 23 and early releases of Altium Designer 24.

### 6.44 Counterholes (A5+, feature-dependent)

#### 6.44.1 `CounterHolesSection`

Family CH, `Header` = 0:

| Part | Type | Field | Meaning |
|---|---|---|---|
| start | u32 | version | 1 |
| | u32 | n | counterhole definitions |
| entry × n | u32 | nbytes | of the JSON, including the NUL |
| | UTF-16LE | JSON | e.g. `{"Dir": 0, "Diam": "88.74mil", "Depth": "6.2mil", "Ang": 90, "Mat": 1}` |
| | u32 | id | 0 … n−1, in any order |

JSON keys: `Dir` = direction (`TCounterHoleDirection`: 0 top to bottom, 1 bottom to top), `Diam` = diameter,
`Depth` = depth, `Ang` = angle (90 with countersinks, 0 with counterbores), `Mat` = material (NOTE:
`TCounterHoleMaterial`, probably 1 = copper plated). The counterhole type (bore or sink) is not stored anywhere
in the file: Altium Designer 26 writes `Ang` 0 for a counterbore and the countersink angle (90) for a countersink,
with the countersink `Depth` computed as (`Diam`/2)/tan(`Ang`/2) (78.74 mil at 90° → 39.37 mil), so the type follows
from `Ang` (0 = counterbore). `Ang` is a plain parameter: any value is kept
exactly as given and copied to the `DrillManager` counterhole group's `COUNTERHOLEANGLE`.

Altium Designer 26 models each counterhole as a via-type object (`TObjectId` 3, Multi-Layer) that is not stored in
`Vias6`: it appears as a via entry `[0][0][3][template]` per counterhole at the start
of `PadViaCacheLibraryLinksSection` (§6.27.3), and in a `DrillManager` via group with `DRILLTYPE=3` and a via list of
zeros (§6.39).

#### 6.44.2 Storage with an empty name

Family CHP: an OLE directory entry with a zero-length name holding `Header` (0) and `Data`; present exactly when
`CounterHolesSection` is.

| Part | Type | Field | Meaning |
|---|---|---|---|
| start | u32 | version | 1 |
| | u32 | n | pads with counterholes |
| entry × n | u32 | pad index | 0-based `Pads6` index |
| | u32 | k | counterholes on this pad: 1 or 2 (top and bottom side) |
| | k × u32 | ids | `CounterHolesSection` ids |

Writers of counterholes MUST emit both storages, including the empty name: with this storage under another name
or missing, Altium Designer 26 drops every counterhole on load and writes neither storage back,
and the `DrillManager` counterhole group and the counterhole link entries disappear. Altium
Designer 26 keeps both storages, the empty name included, on re-save.

### 6.45 `SimbeorCacheSection`, `SimberianCacheSection` (A5)

Family T, one record despite `Header` 0; A5 only. Some files hold an empty record (`01 00 00 00 00`,
length 1, a lone NUL). Keys: `VERSION=1.0`, `PROJECTCOUNT`, per project *n* `LAYERn`, `LAYERSTACKn` (GUID),
`IMPEDANCEPROFILEn`, `DELAYn` (seconds), `TRACEWIDTHn` (iu), `TRACEGAPn` (iu), `ISDIFFPAIRn`, `PROJECTINDEXn`;
`RESULTCOUNT`. NOTE: Probably a cache of field-solver impedance and delay results. The two names are alternatives:
a file has at most one of them. They occur only in late A5 files (NOTE: probably written by Altium Designer 25, the
later releases using the name `SimbeorCacheSection`). Altium Designer 26 drops the storage on re-save, under either
name and whether empty or filled. Readers MAY ignore both.

### 6.46 Other storages

| Storage | Content |
|---|---|
| `Embeddeds6` | always empty; written by Altium Designer 26 in every file |
| `PinPairsSection` (A3+) | always empty; written by Altium Designer 26 in every file |
| `NewRules6` (A6) | rules of kinds 67–69 (§6.6.8) |

Rooms have no storage: a room is a `Rules6` rule (§6.6.6). There is no storage for bending lines (§2.3).

## 7. Geometry semantics

### 7.1 Coordinate system

* All positions are absolute board coordinates in iu (1/10 000 mil, §4.2), X to the right, Y up (mathematical
  orientation). The user origin (`Board6` `ORIGINX`/`ORIGINY`) is a display offset only; stored coordinates are not
  relative to it.
* Angles are degrees, counter-clockwise positive, 0° along +X.
* Typical boards lie well inside the coordinate range; copper primitives lie inside the board outline's bounding box
  with few exceptions.

### 7.2 Arcs (`Arcs6`)

* The arc is the counter-clockwise sweep from `start_angle` to `end_angle` around (`cx`, `cy`) with radius
  `radius`; a sweep with `end_angle` < `start_angle` wraps through 0°.
* A full circle is stored as 0 → 360.
* `width` is the stroke width, centred on the circle.
* End points: (cx + r cos a, cy + r sin a) for a = start and end angle.

### 7.3 Vertex lists in text records

Used by the Board6 outline (§6.1.4), `Polygons6` (§6.5), room rules (§6.6.6), SmartUnions length tunings (§6.26.2),
SharedUnion hidden regions (§6.17.3) and violation polygons (§6.33.1):

| Key | Meaning |
|---|---|
| `KIND<i>` | 0 line vertex, 1 arc vertex (`TPolySegmentType`); an out-of-range value (7 in `Polygons6`) is loaded and written back unchanged, without a range check |
| `VX<i>`, `VY<i>` | vertex (length) |
| `CX<i>`, `CY<i>` | arc centre (length); stale on line vertices |
| `SA<i>`, `EA<i>` | arc start/end angle, Delphi float degrees |
| `R<i>` | arc radius (length) |

* Segment *i* runs from vertex *i* to vertex *i* + 1; a `KIND<i>=1` vertex starts an arc about (`CX<i>`, `CY<i>`)
  with radius `R<i>`, with the vertex on the circle. Readers MUST ignore `CX`/`CY`/`R`/`SA`/`EA` on `KIND 0`
  vertices.
* The board outline repeats the first vertex as the last; polygon outlines in `Polygons6` follow the same rule in
  most files. Readers SHOULD treat the list as closed whether or not the last vertex repeats the first.
* Arc direction in region and board-outline lists follows the same rule as §7.4. NOTE: The other lists probably
  follow it too.

### 7.4 Region outlines

* A region is the area inside its outline minus its holes; outlines and holes are implicitly closed.
* Plain storage: straight segments only; arcs flattened within `ARCRESOLUTION`. Doubles keep sub-iu precision.
  Flattening rule: with sweep *s* and θ = 2·acos(1 − `ARCRESOLUTION` / r), the number of
  steps is N = 4·⌈*s* / (4θ)⌉; the points lie at half steps, so the arc becomes N + 1 segments whose first and last
  segments are half as long. Region arcs have N + 1 segments, some N + 2; the board outline's `BoardRegions` copy has N + 1 segments for most arcs at
  0.5 mil resolution. Readers MUST NOT rely on an exact point
  count.
* Shape-based storage: exact. For an arc segment *i* (kind 1) the end points are V*i* and V*i*+1, both on the circle
  (C, r) to within a few iu. V*i* lies at angle a1 or a2 and V*i*+1 at the other: the arc is the counter-clockwise
  sweep a1 → a2, so the outline traverses it counter-clockwise when V*i* is at a1 and clockwise when V*i* is at a2.
  The flattened points of the plain copy lie on the counter-clockwise sweep a1 → a2 whichever end the outline
  enters at, with very rare exceptions.
* Readers SHOULD use V*i* and V*i*+1 as the arc ends (not points recomputed from the angles) and C, r for the bulge.
* Readers SHOULD take the outline from the shape-based storage and the holes from either (they are identical), and
  pair records by index. Altium Designer 26 reads the storage named by `ISSHAPEBASED` and regenerates the other (§6.22).
* Writers MUST write both storages with identical headers and properties; `ISSHAPEBASED=TRUE` exactly when the
  outline has an arc.

### 7.5 Pads

* (x, y) is the hole centre and the pad reference point; `rotation` is absolute and rotates the copper shapes, the
  per-layer offsets and the hole (with the extra `hole_rotation`; how the two combine is not specified).
* Copper on a layer: shape and size from the top/mid/bottom fields (main block) or the per-layer arrays (block 5,
  §6.16.7), offset by the per-layer copper offset (`x_offset`, `y_offset`) from the hole centre (NOTE: probably in the
  pad's rotated frame).
* Rounded rectangles: shape 9 in block 5 with a corner radius of `corner_radius` % of half the smaller side
  (r = % × min(X, Y) / 200); exact radius in `CornerRadiusChamfer` when present.
* Octagon: shape 3; the chamfer size is not stored (NOTE: probably a fixed fraction of the smaller side).
* Holes: round of diameter `hole_size`; square of side `hole_size`; slot of width `hole_size` and length
  `slot_length`, rotated by `hole_rotation`.
* Mask and paste openings: the copper shape grown by the expansion of the active mode (§6.16.3) unless a custom mask
  shape applies (§6.17.2); "no opening" values §6.16.8. The manual value (`…_MANUAL`, binary offsets 86/90/121) is
  used only in manual mode (`…EXPANSIONMODE=Manual`, cache state 2); in rule mode the `SolderMaskExpansion` /
  `PasteMaskExpansion` rule applies, including its tenting flags (§6.6.4), and the manual value is a stale leftover
  that readers MUST ignore. A manual expansion that shrinks the shape to nothing or less (size + 2 ×
  expansion ≤ 0 in either direction) gives no opening (NOTE: this is the geometric reading; −99 999 mil is the
  marker Altium itself uses for "no opening", §6.16.8).
* Custom pads: the copper is the union of the `PADINDEX` regions (§6.17.1); the pad's own 1-mil anchor is part of it.

### 7.6 Polygon pours

Children are linked by the polygon u16 at header offset 5.

| Polygon | Children |
|---|---|
| `POLYGONTYPE=Polygon`, `HATCHSTYLE=Solid`, poured | `Regions6` records only (`KIND=0`), one region per piece, with holes |
| solid, not poured | none |
| shelved (`SHELVED=TRUE`) | usually the pieces of the last pour, kept, with the CONNECT V7 id (below); otherwise none |
| hatched (`90Degree`, `45Degree`, `Horizontal`, `Vertical`) | `Tracks6` (hatch lines and outline) and usually `Arcs6` (round corners around pads); no regions |
| `HATCHSTYLE=None` (outline only) | none, or tracks and arcs |
| `POLYGONTYPE=Split Plane` | none stored; but Altium Designer 26, opening a board with internal planes, creates split-plane polygons together with region objects and four 40 mil plane outline tracks per plane. They are created once, where missing; a later open keeps the same objects. There is one split-plane polygon per piece of the plane (a plane cut in two by split lines gets two). Its vertices are the piece's outline, pulled back from the board edge (e.g. 20.1 mil) and from the split lines (e.g. 10.1 mil for a 20 mil split-line width), with arcs flattened into vertices. The polygon has no regions and no children (`Regions6` unchanged). Split lines are free tracks (polygon 0xFFFF) on the plane layer, while the outline tracks carry 0xFFFE |

* All pieces of one polygon share its layer and union index. The net is the polygon's: pour-piece regions and
  polygon-owned tracks and arcs often carry net 0xFFFF in their header, so readers MUST take the net from the
  polygon (§5.3). Altium Designer 26 writes 0xFFFF for every child of a fresh pour, even when the polygon has a net.
  In some files their V7 layer field reads CONNECT (0x01030010) while the V6 byte holds the copper
  layer; the V6 byte then wins (§5.7.1). CONNECT marks the children of a **shelved** polygon: usually every child of a shelved
  polygon carries it, no child of an unshelved polygon does, and no polygon mixes the two (some old files have shelved
  polygons without it). A fresh pour by Altium Designer 26 writes the copper layer's V7 id; Altium Designer 26 keeps a
  stored CONNECT id when it saves without a repour. When Altium Designer 26 shelves a polygon, its regions, tracks and
  arcs get V7 0x01030010 with the copper layer kept in the V6 byte, and the polygon gets `SHELVED=TRUE`,
  `RESTORELAYER` and `RESTORENET`; restoring writes the copper V7 id back, keeps `RESTORELAYER`/`RESTORENET` and sets
  `COPPERINVALIDATE=TRUE`. `SUBPOLYINDEX` (regions) / `subpoly` (tracks, arcs) values are unique per
  polygon, usually 0 … *k* − 1, with gaps in some; record order need not follow them. After a rebuild by Altium
  Designer 26 they run 0 … *k* − 1.
  Without a repour Altium Designer 26 keeps them as stored, duplicates, gaps and values ≥ *k* included; readers MUST NOT rely on them being dense or unique.
* Child order: the polygon-owned tracks of one polygon are usually stored contiguously; outline tracks (flags1 0x02) and hatch tracks are interleaved, not outline first; `SUBPOLYINDEX` is
  often unsorted within a group. Readers MUST NOT assume an order within a polygon's children.
* Polygon-owned tracks and arcs with flags1 bit 0x02 form the pour outline (hatch lines flags1 0x0C, outline
  tracks 0x0E).
* Pour pieces have fractional plain-storage coordinates (computed geometry).
* Polygon cut-outs (`KIND=1` regions) carry no polygon index.
* Writers that change a polygon's outline SHOULD either recompute its children or remove them and mark the polygon
  for repour (NOTE: Altium Designer probably repours on demand).

### 7.7 Internal planes

* NOTE: Plane layers are negative: copper fills the whole layer except where objects (tracks, arcs, fills, regions)
  are drawn on it.
* Tracks and arcs with polygon index 0xFFFE on plane layers (V6 39–54) form the plane pull-back boundary; their
  width is normally 2 × `PLANE<n>PULLBACK` (§5.4).
* `PLANE<n>NETNAME` gives the plane net (§6.1.5); `(Multiple Nets)` marks a split plane, whose split lines are free
  tracks on the plane layer (§5.4).

### 7.8 Texts

* (x, y) (offsets 13/17) is the reference point: the bottom-left corner of the first line's glyph box in the text's
  own frame (rotated by `rotation`, mirrored in local X when `mirror` = 1).
* With byte 240 (`ADVANCESNAPPING`) = 1 the text is positioned by its justified point: the snap point (244/248) is
  one of the nine points of the box `INVRECTWIDTH` × `INVRECTHEIGHT` selected by the justification (132) (§6.18.2). Transforming (x, y) − snap into the
  text frame and adding the justification offset (column 0, w/2, w; row h, h/2, 0 for top/middle/bottom) gives the
  glyph corner's offset from the box's bottom-left: (stroke_width, stroke_width) for most stroke texts, (0, 0) for
  most TrueType texts. NOTE: So the box is probably the glyph extent grown by one stroke width on each side for stroke text.
* With byte 240 = 0, the snap point usually equals (x, y). Altium Designer 26 then places the text at (x, y), ignores
  244/248 and rewrites them with (x, y) on save.
* With byte 240 = 1 Altium Designer 26 places the text by its snap point and ignores the stored (x, y). On load
  (x, y) = snap − R·o + R·g, with R the rotation, o the justification offset (column 0, w/2, w; row h, h/2, 0 for
  top/middle/bottom, w × h = `INVRECTWIDTH` × `INVRECTHEIGHT` as stored) and g the reference point's offset from the
  box's bottom-left corner, both in the text frame with X negated when mirrored. g is (stroke width, stroke width +
  descent) for stroke text (descent 0 unless the string has descenders: 19.994 mil for "gyp" at height 60 mil) and
  (0, d) for TrueType text, d set by the font and glyphs.
* Writers SHOULD clear byte 240 and give (x, y); a writer that sets byte 240 MUST give a
  consistent snap point and box, because they decide the position.
* Rotation 360.0 means 0. Multi-line strings (CR LF) are framed texts (`frame` = 1).
* Inverted text: the rectangle `INVRECTWIDTH` × `INVRECTHEIGHT` is filled and the glyphs cut out, with margin
  `INVERTEDTTTEXTBORDER` (border space type 0) or offset `TTFOFFSETFROMINVERTEDRECT` (type 1).
* TrueType glyph outlines may be cached in `LettersGeometry` (§6.40); the cache is not needed to draw the text.

### 7.9 Fills

A fill is the rectangle (x1, y1)–(x2, y2) (x1 ≤ x2, y1 ≤ y2) rotated by `rotation`. The centre of rotation is not
specified (NOTE: probably the rectangle centre).

### 7.10 Vias

A via is a land of `diameter` (or the per-layer diameter, §6.15.1) on every copper layer from `start_layer` to
`end_layer` (inclusive, in stack order; the two may be given in either order), with a plated hole of `hole`.

Solder-mask opening: as for pads (§7.5), from the active mode (`SOLDERMASKEXPANSIONMODE`, offset 66; separate bottom
value when offset 241 = 1). The ASCII `SOLDERMASKEXPANSION_MANUAL=-1000mil` occurs only
with `SOLDERMASKEXPANSIONMODE=Rule`: it is not a tenting marker, and the rule decides the opening. A via is tented on a side when the solder-mask rule that applies says so (`ISTENTINGTOP`,
`ISTENTINGBOTTOM`, §6.6.4) or when a manual expansion leaves no opening (§7.5).

### 7.11 Component children

There is no component-relative coordinate system. A component's pads, tracks, arcs, fills, texts, regions and bodies
are stored at absolute positions and with absolute rotations (component rotation included). Components6 `X`, `Y`,
`ROTATION` and `LAYER` (`TOP`/`BOTTOM`) describe the footprint placement only. A writer that moves or rotates a
component MUST transform all its children; a bottom-side component's children are already on bottom layers (NOTE:
their geometry is probably already mirrored as well).

## 8. Writer checklist

### 8.1 Minimum file

A writer SHOULD produce era A5 (static FileVersionInfo count 34) or A6:

1. CFB container, version 3, 512-byte sectors (§2.1). Directory order, timestamps, root CLSID and sector layout are
   not checked by Altium Designer 26.
2. `FileHeader` (truncated UTF-16 form, §2.4) and a 75-byte `FileHeaderSix` with a fresh random GUID (§2.5).
   `FileHeaderSix` is **required**: without it Altium Designer 26 rejects the file ("File type not recognised.");
   24- and 32-byte forms are accepted, and the form of `FileHeader` is then not checked.
3. `FileVersionInfo` with the 34 static entries copied verbatim (§2.6) and dynamic entries only for features used. A
   short or empty list loads but triggers Altium's "File in Previous Format" report.
4. Every storage that is always present, empty ones as `Header` = 0 and a 0-byte `Data` (§3.1): `Board6`, the three
   option storages, `Classes6`, `Nets6`, `Components6`, `Polygons6`, `Dimensions6`, `Coordinates6`,
   `EmbeddedBoards6`, `Connections6`, `Rules6`, `FromTos6`, `DifferentialPairs6`, `Embeddeds6`, `Arcs6`, `Pads6`,
   `Vias6`, `Tracks6`, `Texts6`, `Fills6`, `Regions6`, `ComponentBodies6`, `ShapeBasedRegions6`,
   `ShapeBasedComponentBodies6`, `WideStrings6`, `EmbeddedFonts6`, `Texts`.
5. The A2–A5 additions: `Models`, `ModelsNoEmbed`, `Textures`, `BoardRegions`, `ExtendedPrimitiveInformation`,
   `SmartUnions`, `UniqueIDPrimitiveInformation`, `PadViaLibrary`, `PadViaLibraryCache`, `PadViaLibraryLinks`,
   `PinPairsSection`, `SignalClasses`, `UnionNames`, `PrimitiveParameters`, `WaivedViolations`, `LayerKindMapping`,
   `ConstraintManager`; for A6 also `PrimitiveGuids`.
6. Non-empty minimum content: one `Board6` record with all layer families (§6.1) and an outline; the built-in classes
   (§6.3); one `BoardRegions` record whose `LAYERSTACKID` names the substack (§6.24); the default rule set (§6.6.7);
   the three warning records in `Texts` (§6.19); the option records (§6.32); the library header records of
   `PadViaLibrary` and `PadViaLibraryCache` (§6.27); `UnionNames` as 4 zero bytes with `Header` = 1;
   `ConstraintManager` and `LayerKindMapping` single records.
7. `Header` values as in §3.6; storage timestamps set to the save time (§2.2). Every record storage's `Header` MUST
   equal its record count: Altium Designer 26 reads a storage with `Header` 0 as empty, without any message;
   `Board6` and the option storages are read regardless (write 1 and 0 as Altium does). Empty optional storages may
   be omitted.
8. `Board6` with the V9 layer-stack keys (§6.1.6); Altium Designer 26 regenerates the V6/V7/V8 tables from them,
   but writers SHOULD write all four for other readers. A `Board6` without layer tables raises an error and
   gets a default stack.

### 8.2 Per-object essentials

* Header bytes: 0xFFFF for unused net/polygon/component, FFFF FFFF at 9–12 (§6.11); flags1 0x0C for unlocked
  user-routed primitives (vias 0x6C when tented both sides).
* V7 layer field consistent with the V6 byte; V6 byte 72 for mechanical > 16 (§5.7).
* Polygon children: polygon index set; net as the polygon's (Altium itself often writes 0xFFFF, §7.6).
* Keep-out restriction byte only with flags2 = 2.
* Tracks 49, arcs 60, fills 50 bytes; texts 252-byte block 1 with 232/236 = INT32_MIN.
* Vias: fill the 32 diameters with the diameter in simple mode; cache-state bytes 0/1/2; tail as A5/A6 (321 bytes:
  stack table with 0 rows, template block of length 42, plane-connection table with count 0 and row size 30, final
  block `09000000 00000000 00000000 01`).
* Pads: six blocks; blocks 1–3 as `00`, `04 7C 26 7C 30`, `00`; main block of a length used by current files (202 =
  176 + 26 with K = 0 is common); block 5 when any shape is a rounded rectangle, any hole is square or slotted, a copper
  offset is set or the stack has differing layers; one `UniqueIDPrimitiveInformation` record per pad. Never a pad of
  size 0 × 0 on its own layer (dropped on load, §6.16); pads grouped by layer (top, bottom, multi-layer) as Altium
  writes them; byte 120 = 1 only for a real separate bottom expansion (§6.16.3).
* Texts: one `WideStrings6` entry per text (plus one per dimension text); block 2 = best-fit ANSI copy ≤ 255 bytes;
  set `USETTFONTS` and `TEXTKIND` consistently (barcode: 0 and 2).
* Regions and bodies: both storages, identical headers and properties (§7.4). Altium Designer 26 reads the region
  storage selected by `ISSHAPEBASED` and regenerates the other, so that one MUST be accurate; the other SHOULD
  match it for other readers (for arcs, the flattened outline must follow the arc parameters).
* Texts: the `WideStrings6` entry is what Altium reads; block 2 is only the fallback when the entry is missing.
  The `Texts` warning storage is optional. Clear byte 240 and give (x, y) (§7.8).
* Rules: the u16 kind and `RULEKIND` MUST agree; a mismatch corrupts the rule or silently drops every primitive of
  the document (§6.6.2). Dimensions: write `DIMENSIONKIND` equal to the u16 kind (only the u16 is read).
  Rule lengths in `mm` are read; `mil` is what Altium writes.
* Dimensions: write `TEXTPREFIXUNIV`/`TEXTSUFFIXUNIV` correctly (Altium reads the prefix and suffix only from them); write the 8-bit forms (space as 0xFF) and their twins as Altium does, for other readers (§6.7.6).
* `Connections6` may be empty: Altium Designer 26 does not rebuild it on open.
* Components: exactly one designator and one comment text each (§6.18.4); children at absolute positions (§7.11).
* Models: one `Models` record per (model, orientation, DZ) at least (one per body is also valid, §6.9.4), `Models/<i>` = zlib of the original file, `CHECKSUM` per
  §6.9.3 (signed in Models, unsigned in bodies). The body `MODEL.CHECKSUM` MUST match the decompressed model: on a
  mismatch Altium Designer 26 loses the model and its data and writes an incomplete file on the next save.
* Polygon `NAME` as a character-code list (§4.8).
* Rules: common keys in the order of §6.6.1; `PRIORITY` contiguous 1 … n per kind; unique `NAME`; `UNIQUEID` 8 random
  capital letters; lengths as `<number>mil`.

### 8.3 Formatting, key order and defaults

* Property records: `[u32 byte length][|KEY=VALUE…|NUL]`, length including the NUL (§3.2); 8-bit text in the ANSI
  code page with `UNICODE=EXISTS` twins for non-ASCII values (§4.7).
* Unicode (§4.5, §4.7, §6.20): every Unicode list (`UNICODE__K`, `…UNIV`, polygon `NAME`, ASCII
  `WIDESTRING`) holds decimal UTF-16 code units, non-BMP characters as surrogate pairs; `WideStrings6` holds UTF-16LE
  with surrogate pairs. The 8-bit form is the best fit into the code page (`?` for unmappable characters, one per
  surrogate). Write twins as Altium does: rules whenever the name is non-ASCII; nets, classes, component strings and
  dimensions when the 8-bit form has a byte above 127; dimensions always with the `…UNIV` lists. The 8-bit value
  MUST be the best-fit ANSI conversion of the full string (as long as the twin in UTF-16 units) and the twin MUST
  hold the full string, with `UNICODE=EXISTS` first and last: Altium ignores a twin without the marker or one whose
  length differs from the 8-bit value (§4.7). Give every text a
  `WideStrings6` entry, or non-code-page characters are lost. Pad designators are 8-bit only: characters outside the
  code page cannot be stored (§6.16.1).
* Keep Altium's key order per storage (§4.10, §6) and write every key Altium writes, with its default value (§4.6).
* Lengths `<n>mil` with up to 4 decimals (§4.2); Delphi floats where Altium uses them (§4.3); booleans `TRUE`/`FALSE`.
* Board6: CR-joined lines, each continuation line starting with `RECORD=Board` (§6.1.1).

### 8.4 Editing an existing file

* Altium Designer 26 itself reads records of any older length and upgrades them on save by appending the fields of
  its own era, keeping the old bytes as a prefix (§3.4); it adds the keys of its era to property records with
  default values and drops keys it no longer uses (§4.6), rebuilds the caches `PadViaLibraryCache`,
  `DrillManager`, `LettersGeometry` and `PrimitiveGuids`, drops `Violations6` and `ViaInstancing`, and writes the
  option storages with `Header` 0 (§6.27–§6.41). A writer that edits an old file MAY keep its era, or upgrade it the
  same way.
* Preserve unknown storages, unknown keys, reserved bytes and unknown tails byte for byte.
* Keep record order: other records refer to primitives and objects by position (§5.1). Inserting or deleting a
  record requires renumbering every reference to its storage: header indices, `PADINDEX`, `PRIMITIVEINDEX` tables,
  `SharedUnion`, violations, `RULEINDEX`, dimension references.
* Keep pairs consistent: `Regions6`/`ShapeBasedRegions6`, `ComponentBodies6`/`ShapeBasedComponentBodies6`, `Texts6`
  ↔ `WideStrings6`, bodies ↔ `Models`.
* Drop or rewrite `T…Violation` storages after changes that invalidate them.
* Caches indexed by primitive position (`LettersGeometry`, `ViaInstancing`, `DrillManager`, `PadViaCacheLibraryLinksSection`,
  `PrimitiveGuids`, `RegionHoles`) MUST be updated or removed when records are inserted, deleted or reordered
  (§6.38–§6.42); Altium Designer 26 creates `PadViaLibraryCache`, `DrillManager` and `LettersGeometry` where an input lacked them and regenerates `PrimitiveGuids`. Removing a non-empty `LettersGeometry`, `PrimitiveGuids` or `DrillManager` is safe (rebuilt; GUIDs then new), but removing a non-empty `PadViaLibraryCache` while `PadViaCacheLibraryLinksSection` points into it loses every primitive (§6.27.1). Removing both is safe.
* Counterholes: keep `CounterHolesSection` and the empty-name storage together (§6.44).

### 8.5 What Altium Designer 26 tolerates on load

How Altium Designer 26 handles files that deviate from what it writes. "Accepted" means the file
loads without loss unless stated.

| Deviation | Result |
|---|---|
| no `FileHeaderSix` | **rejected** ("File type not recognised.") |
| `FileHeaderSix` identification text changed (`XYZ 6.0 …`, `PCB 9.9 …`) | **rejected** ("File type not recognised."), empty board (§2.5) |
| `FileHeaderSix` f64 changed | ignored, rewritten 5.01 |
| 24- or 32-byte `FileHeaderSix`; ShortString `FileHeader`; non-zero root CLSID | accepted |
| directory in alphabetical order, zero timestamps | accepted |
| empty optional storages missing; `Texts` missing | accepted |
| `FileVersionInfo` short, empty or missing | accepted; short or empty gives the "File in Previous Format" report, missing gives none |
| `Header` 0 in record storages | storage read as **empty**, no message |
| `Header` smaller / larger than the records present | the first `Header` records read, the rest dropped / all records read and `Header` corrected on save; no message (§3.1) |
| `Header` 0 or 1 in option storages; `Board6` `Header` | ignored (records read) |
| `Board6` with line 1 only | "Catastrophic failure" message, default layer stack; the stored `BoardRegions` outline is kept (§6.1) |
| `Board6` with V9 keys only | accepted; V6/V7/V8 regenerated |
| `Board6` with V6 keys only | substacks and mechanical layers 17–32 lost |
| `Board6` (V9 only) without `V9_CACHE_*` | non-stack layers (mechanical, keep-out, drill) dropped (§6.1.6) |
| `Board6` (V9 only) without `V9_STACK_LAYER*` | stack lost silently, primitives keep their layers |
| `Board6` (V9 only) without master stack/substack keys | "Catastrophic failure", new master stack without substack |
| `Rules6` missing | new-board rule set (`SolderMaskExpansion` 0 mil) (§6.6.7) |
| `Rules6` `Header` 0 | new-board set with `SolderMaskExpansion` 4 mil appended last |
| rule of kind 67/68 in `Rules6`; `NewRules6` missing or moved | read; written back to `NewRules6` (§6.6.8) |
| rule of kind 69 (`ZAxisClearance`), in either storage | **lost** on every load, no message (§6.6.8) |
| truncated last key or value (§4.9) | tolerated; a truncated value gives the default (`JUMPERSVISIBLE=TR` → `FALSE`), a truncated key name is dropped and re-added with its default |
| rule u16 kind ≠ `RULEKIND` | rule corrupted, or the whole document content silently lost (§6.6.2) |
| dimension u16 kind ≠ `DIMENSIONKIND` | u16 wins |
| dimension u16 kind out of range (99) | "Catastrophic failure" in `Dimensions6`; all dimensions lost, the rest loaded; Altium then does not save in place (§6.7) |
| unknown `POLYGONTYPE` name | loaded as a split plane, pour keys dropped (§6.5) |
| polygon vertex `KIND` out of range (7) | kept verbatim (§7.3) |
| class `KIND` out of range (99) | class kept with empty name, no members, `KIND=0` (§6.3.1) |
| rule lengths in `mm` | read |
| region `ISSHAPEBASED` disagreeing with the storages; trailing bytes after region data | the selected storage is read, the other regenerated; trailing bytes dropped |
| text without block 2 (WideStrings6 present); text without WideStrings6 entry | WideStrings6 used; block 2 used |
| text byte 240 = 0 with a stale snap point | x, y used, snap point rewritten |
| text byte 240 = 1 with a moved snap point | text placed by the snap point, x, y recomputed (§7.8) |
| dimension `TEXTSUFFIX`/`UNICODE__TEXTSUFFIX` changed | ignored, rebuilt from `TEXTSUFFIXUNIV` |
| dimension `TEXTPREFIX`/twin changed; `TEXTPREFIXUNIV` missing | ignored, rebuilt from `TEXTPREFIXUNIV`; without it the 8-bit value is read and `TEXTPREFIXUNIV` derived (§6.7.6) |
| component string 8-bit value or twin changed | 8-bit value read, twin rebuilt |
| net, class-member or rule twin of another length than the 8-bit value, or without `UNICODE=EXISTS` | 8-bit value read; twin dropped or rebuilt from it on save |
| twin of the same length as the 8-bit value, whatever the content (also non-BMP) | twin read; 8-bit value rewritten as its best fit on save |
| plain-text polygon `NAME` | read, re-saved as a code list |
| empty `Connections6` | accepted, not rebuilt |
| body `MODEL.CHECKSUM` wrong | model and data lost; the next save is incomplete |
| incomplete file after a body checksum mismatch | opens without message; missing storages recreated; the body becomes extruded, its model is lost (§6.9.3) |
| `PadViaLibraryCache` removed (links section present) | **all primitives lost silently** (§6.27.1) |
| `LettersGeometry`, `PrimitiveGuids`, `DrillManager` removed | rebuilt (`PrimitiveGuids` with new GUIDs) |
| counterhole pad storage renamed or missing | counterholes dropped (§6.44.2) |
| pad with size 0 × 0 on its own layer | pad dropped silently (§6.16) |
| pad byte 120 = 0 with a value at 121 | 121 ignored, rewritten as the top expansion (§6.16.3) |
| pad drill type in block 5 on a pad that needs no block 5; slot without block 5 | drill type read, then lost on save; slot loads as a round hole (§6.16.7) |
| either "no opening" paste value on a pad | read as no paste; rewritten by pad kind (§6.16.8) |
| negative arc radius | loaded and kept (§6.13) |
| ASCII PcbDoc | read lossily (§2.7) |

Simbeor caches are dropped on re-save (§6.45).

## 9. Reader checklist

1. Open the CFB container; read `FileHeader`, `FileHeaderSix` and `FileVersionInfo`; detect the era (§1.4). Detect
   ASCII and P5 files and handle them separately (§2.7, §2.8).
2. For each storage parse `Data` until consumed; use `Header` only as a hint (§3.6). Note that Altium itself treats
   a record storage with `Header` 0 as empty (§8.5); a reader that wants to show what Altium shows MAY do the same.
3. Text records: accept a missing leading `|`, a missing NUL, a truncated last key (§4.9), repeated keys (last wins
   unless the storage defines otherwise), `UNICODE__` twins (§4.7), character-code lists (§4.8), locale decimal
   separators in `VERSION`, `DATE`, `TIME`. Use a twin instead of the 8-bit value when the `UNICODE=EXISTS`
   marker is present and the twin's length in UTF-16 units equals the 8-bit length, as Altium does (§4.7); for dimension prefixes and suffixes take the `…UNIV` lists, else map 0xFF to a space (§6.7.6). Decode
   all lists as UTF-16 code units with surrogate pairs.
4. Lengths: `mil` (and `mm`, `in`), plain integers in iu where §6 says so; Delphi floats; supply era defaults for
   missing keys.
5. Primitive records: accept every block length listed in §6 and any longer one (read known fields, skip the rest).
6. Layers: apply the rule of §5.7.1 (V7 id or `V7_LAYER` first, except a CONNECT V7 id on a polygon child, where the
   V6 byte wins); accept rigid-flex V7 layers without a V6 byte.
7. Resolve references by position (§5.2); treat 0xFFFF as none and 0xFFFE (polygon) as plane outline; tolerate
   out-of-range indices (stale references occur in violations, `FromTos6` and union indices); take the net of a
   polygon child from its polygon (§7.6).
8. Texts: string from `WideStrings6` by index (empty-string rule, §6.20), else block 2; layer from the V7 id when
   block 1 ≥ 230 bytes; kind from byte 160 (≥ 226) else byte 43; visibility of designator/comment from Components6.
9. Regions: shape-based outline with plain holes; ignore trailing bytes (§6.22); accept an empty shape-based storage
   in old files; treat outlines as closed (§7.4). Altium reads the storage named by `ISSHAPEBASED` (§6.22); when the
   two disagree, that one is authoritative.
10. Pads: rounded-rectangle shape and per-layer data from block 5 when present; ignore unknown entries. A pad without
    block 5 has a round hole and the base shapes on all layers (§6.16.7).
11. Ignore `Texts` in 6.0 files (§6.19), `Violations6`, the caches of §6.38–§6.45, and storages not listed in §6.
12. Angles: accept negative values and values ≥ 360 and reduce them mod 360 (§4.3); booleans: treat any non-zero
    byte as true (§4.4).
13. zlib streams (models, fonts, `ConstraintManager`): accept any valid zlib header (§6.9).
14. Create the built-in classes when a file lacks them (§6.3.1).
15. Rules: read `NewRules6` as well as `Rules6` (A6, §6.6.8); take the kind from the u16 and check it against
    `RULEKIND`.
16. `Connections6`: bytes 31–42 are three u32 V7 layer ids (§6.25); an empty storage is valid.
17. Dimensions: the u16 kind is authoritative (§6.7).

## 10. Unresolved aspects

The following aspects are not determined by this specification.

| Topic | What is undetermined | Section |
|---|---|---|
| Storage order of `NewRules6` | The position of `NewRules6` in the storage write order | §2.2, §6.6.8 |
| 8-bit text on other code pages | The 8-bit form is a best-fit conversion into the ANSI code page and is read with the loading machine's code page; the behaviour on other single-byte and on double-byte code pages | §4.5 |
| Twin length on double-byte code pages | Whether the twin length check (§4.7) counts bytes or characters on a double-byte code page, where one character can be two bytes | §4.7 |
| Key order | Whether the key order of a record matters on load | §4.10 |
| Rigid-flex substack `TYPE` | What the value 0 of `V9_SUBSTACK<s>_TYPE` changes when Altium Designer loads it | §6.1.6.1 |
| Rule defaults after an empty `Rules6` | Why the fanout priorities are reversed after a load with every `Header` 0, and where the 4 mil `SolderMaskExpansion` value comes from | §6.6.7 |
| Kind-69 rules | Why a kind-69 rule is lost on every load, and whether other releases keep it | §6.6.4, §6.6.8 |
| Dimension references | `ANCHOR` values and placement keys of dimensions that reference pads and tracks | §6.7.3 |
| Radial-diameter dimension drawing | How a kind-10 dimension is drawn with Outside arrows, with the elbow inside the circle, and with `ANGLESTEP` 0 | §6.7.7 |
| Dimension extension gaps and layouts | Where the extension pick gap counts from on pads, vias, the board outline and other referenced objects; layouts of flipped text and TrueType text | §6.7.7 |
| Viewport arrays | Where the scaled content of an embedded-board viewport (`ISVIEWPORT`) is drawn, and whether outputs such as Gerber and print draw it | §6.35 |
| Negative arc radii | How Altium Designer draws an arc with a negative radius | §6.13 |
| Via template GUID | Meaning of the first GUID of the via template block (regenerated on save) | §6.15.3 |
| Pad block-5 entry counts | When Altium Designer expands an existing partial stack table to the full table | §6.16.7 |
| Zero-size multi-layer pads | Whether a multi-layer pad whose sizes are 0 is dropped on load as an SMD pad is | §6.16 |
| Region trailing bytes | Why some files carry a copy of the shape-based vertex data after the holes | §6.22.4 |
| Text-frame unions | What creates union type 7 | §5.5, §6.26.2 |
| Variant parameter groups | When the variant groups of `PrimitiveParameters` are written | §6.29 |
| `LayerKindMapping` stamp | How the u32 stamp at offset 12 is computed | §6.37 |
| Drill-table `FIELDS` | The meaning of the numbers 0–3 and 8–15 | §6.39 |
| `LettersGeometry` second list | Meaning of the second index list, which Altium Designer recomputes on every save | §6.40 |
| `RuleAdditionalData` | When the storage is written | §6.43 |
| Simbeor caches | Whether any release reads `SimbeorCacheSection` and `SimberianCacheSection` | §6.45 |

---

## Appendix A. Enumerations

Names are the enumeration names used by Altium Designer's programming interface. This appendix is informative where
the value assignments are not also given in §5–§7; the body of the specification takes precedence. Enumerations are
written in the file as their integer value unless a text form is given.

### A.1 V6 layer byte (`TV6_Layer`)

Primitive layer byte (§5.7.1), written as `TLayerConstant` − 1 in this numbering:

| Value | Layer | Value | Layer |
|---|---|---|---|
| 0 | no layer; also layers with only a V7 id (rigid-flex, §5.7.1) | 39–54 | Internal Plane 1–16 |
| 1 | Top Layer | 55 | Drill Guide |
| 2–31 | Mid-Layer 1–30 | 56 | Keep-Out Layer |
| 32 | Bottom Layer | 57–72 | Mechanical 1–16 (72 also for mechanical > 16) |
| 33 | Top Overlay | 73 | Drill Drawing |
| 34 | Bottom Overlay | 74 | Multi-Layer |
| 35 | Top Paste | 75 | Connect layer (ratsnest, `Connections6`) |
| 36 | Bottom Paste | 76–82 | display-only layers (§5.7.1); not used by primitives |
| 37 | Top Solder | | |
| 38 | Bottom Solder | | |

### A.2 V7 layer id families

`0x01 << 24 | family << 16 | index` (§5.7.2):

| Family | Meaning | Index |
|---|---|---|
| 0x00 | signal layers | 1 top, 2–31 mid, 0xFFFF bottom |
| 0x01 | internal planes | 1–16 |
| 0x02 | mechanical layers | 1 … (17 + only here) |
| 0x03 | system layers | `TLayerPartition` (A.4): 6 Top Overlay … 15 Multi-Layer |
| 0x04 | dielectric layers | 1–*n* (an identity, not a position) |
| 0x80 | pseudo layers in pad and via stack tables | 4 (base size and shape for unlisted layers), 6 (unlisted mid layers) (§5.7.2) |

Board6 substack ids are GUIDs, not layer ids (§6.1.6.1). `LayerKindMapping` writes mechanical layers ≥ 17 as `0x04000000 | n`
(§6.37); that form is not a V7 id (§5.7.2).

### A.3 `TAdvPCBFileFormatVersion`

0 none · 1 binary V3 · 2 library V3 · 3 ASCII V3 · 4 binary V4 · 5 library V4 · 6 ASCII V4 · 7 binary V5 · 8 library V5 ·
9 ASCII V5 · 10 binary V6 · 11 library V6 · 12 ASCII V6 · 13 binary V6 CircuitStudio · 14 binary V6 CircuitMaker ·
15 binary V6 PCBWorks · 16 pad/via library V6. NOTE: A `.PcbDoc` of eras A1–A6 is probably
"binary V6" and P5 "binary V5" (§1.4).

### A.4 `TLayerPartition`

| Value | Name | Value | Name |
|---|---|---|---|
| 0 | no layer | 15 | Multi-Layer |
| 1 | Top Layer | 16 | Connect layer |
| 2 | mid layers | 17 | background |
| 3 | Bottom Layer | 18 | DRC error layer |
| 4 | internal plane layers | 19 | highlight layer |
| 5 | mechanical layers | 20 | grid colour 1 |
| 6 | Top Overlay | 21 | grid colour 10 |
| 7 | Bottom Overlay | 22 | pad hole layer |
| 8 | Top Paste | 23 | via hole layer |
| 9 | Bottom Paste | 24 | top pad master plot |
| 10 | Top Solder | 25 | bottom pad master plot |
| 11 | Bottom Solder | 26 | DRC detail layer |
| 12 | Drill Guide | 27 | mid dielectric layers |
| 13 | Keep-Out Layer | 28 | top coverlay outline layers |
| 14 | Drill Drawing | 29 | bottom coverlay outline layers |

### A.5 Mechanical layer kinds

`TMechanicalLayerKind` (Board6 `MECHKIND` text = name without the `ml` prefix; `LayerKindMapping` integer):

| Value | Name | Value | Name | Value | Name |
|---|---|---|---|---|---|
| 0 | Undefined | 17 | DimensionsBottom | 34 | SolderBottom |
| 1 | AssemblyTop | 18 | FabNotes | 35 | PasteTop |
| 2 | AssemblyBottom | 19 | GluePointsTop | 36 | PasteBottom |
| 3 | AssemblyNotes | 20 | GluePointsBottom | 37 | TentingTop |
| 4 | Board | 21 | GoldPlatingTop | 38 | TentingBottom |
| 5 | CoatingTop | 22 | GoldPlatingBottom | 39 | CoveringTop |
| 6 | CoatingBottom | 23 | ValueTop | 40 | CoveringBottom |
| 7 | ComponentCenterTop | 24 | ValueBottom | 41 | PluggingTop |
| 8 | ComponentCenterBottom | 25 | VCut | 42 | PluggingBottom |
| 9 | ComponentOutlineTop | 26 | 3DBodyTop | 43 | Filling |
| 10 | ComponentOutlineBottom | 27 | 3DBodyBottom | 44 | Capping |
| 11 | CourtyardTop | 28 | RouteToolPath | 45 | DiePadsTop |
| 12 | CourtyardBottom | 29 | Sheet | 46 | DiePadsBottom |
| 13 | DesignatorTop | 30 | BoardShape | 47 | WirebondingTop |
| 14 | DesignatorBottom | 31 | OverlayTop | 48 | WirebondingBottom |
| 15 | Dimensions | 32 | OverlayBottom | | |
| 16 | DimensionsTop | 33 | SolderTop | | |

`TMechanicalLayerPairKind`: 0 Undefined, 1 Assembly, 2 Coating, 3 ComponentCenter, 4 ComponentOutline,
5 Courtyard, 6 Designator, 7 Dimensions, 8 GluePoints, 9 GoldPlating, 10 Value, 11 3DBody, 12 Overlay, 13 Solder,
14 Paste, 15 Tenting, 16 Covering, 17 Plugging, 18 DiePads, 19 Wirebonding.

### A.6 Layer-stack enumerations

| Enumeration | Values |
|---|---|
| `TLayerStackStyle` | 0 layer pairs, 1 inside layer pairs, 2 build-up, 3 custom |
| `TLayerStackType` | 0 board layer stack, 1 board-region layer stack |
| `TDielectricType` | 0 none, 1 core, 2 prepreg, 3 surface material (solder mask, coverlay), 4 film |
| `TComponentPlacementType` | 0 none, 1 body up (top layer), 2 body down (bottom layer) |
| `TCopperOrientation` | 0 above, 1 below |
| `TDrillLayerPairType` | 0 regular, 1 micro-via drill, 2 back-drill, 3 counter-hole |
| `TViaType` | 0 invalid, 1 through, 2 blind, 3 buried, 4 back-drill hole, 5 micro-via, 6 skip via |

### A.7 Polygon enumerations

| Enumeration | Values |
|---|---|
| `TPolygonType` | 0 signal-layer polygon (`POLYGONTYPE=Polygon`), 1 split plane (`Split Plane`), 2 coverlay outline |
| `TPolyHatchStyle` | 0 90° (`90Degree`), 1 45° (`45Degree`), 2 vertical (`Vertical`), 3 horizontal (`Horizontal`), 4 none (`None`), 5 solid (`Solid`) |
| `TPolygonPourOver` | 0 none, 1 same net, 2 same-net polygons |
| `TPolygonReliefAngle` | 0 45°, 1 90°, 2 0°, 3 135° |
| `TPolySegmentType` | 0 line, 1 arc |

### A.8 `TClassMemberKind` (Classes6 `KIND`)

0 net · 1 component · 2 from-to · 3 pad · 4 layer · 5 design channel · 6 differential pair · 7 polygon · 8 split plane ·
9 object class · 10 signal (xSignal) · 11 xNet · 12 xNet class.

### A.9 `TObjectId` (object type byte)

| Value | Object | Value | Object | Value | Object |
|---|---|---|---|---|---|
| 0 | none | 9 | component | 18 | differential pair |
| 1 | arc | 10 | polygon | 19 | violation |
| 2 | pad | 11 | region | 20 | embedded object |
| 3 | via | 12 | component body | 21 | embedded board |
| 4 | track | 13 | dimension | 22 | split plane |
| 5 | text | 14 | coordinate | 23 | trace (internal) |
| 6 | fill | 15 | class | 24 | spare via (internal) |
| 7 | connection | 16 | rule | 25 | board |
| 8 | net | 17 | from-to | 26 | board outline |

Text object words used in side tables and violations (§6.28, §6.33): `Arc`, `Pad`, `Via`, `Track`, `Text`, `Fill`,
`Region`, `PolyRegion`, `Poly`, `Component`, `ComponentBody`, `Net`, `Rule`, `Board`, `DifferentialPair`,
`NoObject`.

### A.10 Rule enumerations

`TRuleKind` values 0–69 with their `RULEKIND` names: §6.6.4. Kinds 67 `RoutingNeckDown`, 68 `WireBonding` and 69
`ZAxisClearance` are stored in `NewRules6` (§6.6.8).

| Enumeration | Values |
|---|---|
| `TNetScope` | 0 different nets only (`DifferentNets`), 1 same net only (`SameNetOnly`), 2 any net (`AnyNet`), 3 different differential pairs (`DifferentPairs`), 4 same differential pair (`SameDiffPairs`) |
| `TRuleLayerKind` | 0 same layer, 1 adjacent layer |
| `TObjectClearanceId` | 0 arc, 1 track, 2 SMD pad, 3 TH pad, 4 via, 5 fill, 6 polygon, 7 region, 8 text, 9 hole, 10 outline edge, 11 cavity edge, 12 cut-out edge, 13 split barrier, 14 split continuation |
| `TNetTopology` | 0 shortest, 1 horizontal, 2 vertical, 3 daisy chain simple, 4 daisy chain mid-driven, 5 daisy chain balanced, 6 starburst |
| `TCornerStyle` | 0 90°, 1 45°, 2 round |
| `TTestpointValid` | 0 require, 1 invalid, 2 ignore, 3 require at leaves |
| `TTestpointAllowedSide` | 0 top, 1 bottom |

### A.11 Dimension enumerations

| Enumeration | Values |
|---|---|
| `TDimensionKind` | 0 none, 1 linear, 2 angular, 3 radial, 4 leader, 5 datum, 6 baseline, 7 centre, 8 original (legacy, stores its graphics), 9 linear diameter, 10 radial diameter (1–10 written by Altium Designer 26) |
| `TDimensionTextPosition` | 0 auto, 1 centre, 2 top, 3 bottom, 4 right, 5 left, 6 inside right, 7 inside left, 8 unidirectional, 9 manual |
| `TDimensionUnit` | 0 mils, 1 inches, 2 millimetres, 3 centimetres, 4 degrees, 5 radians, 6 automatic |
| `TDimensionArrowPosition` | 0 inside, 1 outside |

### A.12 Pad and via enumerations

| Enumeration | Values |
|---|---|
| `TShape` | 0 none, 1 round, 2 rectangular, 3 octagonal, 4 circle, 5 arc, 6 terminator, 7 round-rect, 8 rotated rect, 9 rounded rectangle, 10 custom (pads use 1, 2, 3, 9) |
| `TShapeSubKind` | 0 none, 1 octagonal finger, 2 rounded finger, 3 rounded rectangle, 4 chamfered rectangle, 5 donut |
| `TPadMode` | 0 simple, 1 top-middle-bottom (local stack), 2 full stack (external stack) |
| `TDaisyChainStyle` (pad byte 61, `DAISYCHAIN`) | 0 Load, 1 Terminator, 2 Source |
| `TExtendedHoleType` | 0 round, 1 square, 2 slot |
| `TExtendedDrillType` | 0 drilled, 1 punched, 2 laser drilled, 3 plasma drilled |
| `TCacheState` | 0 invalid, 1 valid (from rule), 2 manual |
| `TMaskExpansionMode` | 0 no mask, 1 rule, 2 manual |
| `TPlaneConnectionStyle` (cache byte) | 0 no connect, 1 relief, 2 direct |
| `TPlaneConnectStyle` (thermal entry) | 0 relief, 1 direct, 2 no connect |
| `TThermalReliefDefinedType` | 0 rule, 1 user, 2 default |
| `TPadViaThermalReliefDataType` | 0 from rule, 1 manual |
| `TRectCorner` | 0 bottom left, 1 bottom right, 2 top right, 3 top left |
| `TCounterHoleType` | 0 counterbore, 1 countersink |
| `TCounterHoleDirection` | 0 top to bottom, 1 bottom to top |
| `TCounterHoleMaterial` | 0 none, 1 copper plated, 2 surface finish |

Text forms in `CustomMaskShapes`: `ROUND`, `RECTANGLE`, `ROUNDEDRECTANGLE`, `CUSTOM`; layers `TOPPASTE`,
`BOTTOMPASTE`, `TOPSOLDER`, `BOTTOMSOLDER`.

### A.13 Text enumerations

| Enumeration | Values |
|---|---|
| `TTextKind` | 0 stroke, 1 TrueType, 2 barcode |
| Stroke font id | 1 Default, 2 Sans Serif, 3 Serif |
| `TTextAutoposition` / text justification | 0 manual, 1 top left, 2 centre left, 3 bottom left, 4 top centre, 5 centre, 6 bottom centre, 7 top right, 8 centre right, 9 bottom right |
| `TBarcodeKind` | 0 Code 39, 1 Code 128, 2 QR code, 3 DataMatrix (0–3 written by Altium Designer 26) |
| `TBarcodeRenderMode` | 0 by minimum width, 1 by full width (§6.18.2) |
| `TTextBorderSpaceType` | 0 margin, 1 offset |

### A.14 Component enumerations

| Enumeration | Values |
|---|---|
| `TComponentKind` | 0 standard, 1 mechanical, 2 graphical, 3 net tie (in BOM), 4 net tie (no BOM), 5 standard (no BOM), 6 jumper |
| `TParameterAppurtenance` | 0 user, 1 system (`System`), 2 footprint (`Footprint`) |
| `TDesignatorDisplayMode` | 0 physical, 1 logical |

### A.15 Region, body and keep-out enumerations

| Enumeration | Values |
|---|---|
| `TRegionKind` | 0 copper, 1 polygon cut-out, 2 named region, 3 board cut-out (stored as 0 + `ISBOARDCUTOUT`), 4 cavity (0, 1, 2, 4 stored) |
| `T3DModelType` | 0 extruded, 1 generic (model file), 2 cylinder, 3 sphere |
| `TModelSource` | 0 undefined, 1 file, 2 vault |
| `TBoardSide` | 0 top, 1 bottom |
| `TKeepoutObj` (bit number) | 0 via, 1 track, 2 copper, 3 SMD pad, 4 TH pad |
| `TConnectionMode` | 0 ratsnest connection, 1 broken-net marker |

### A.16 Smart union types (names from `UnionNames`)

1 drill table · 2 via stitching · 3 layer stack table · 4 interactive length tuning · 5 imported graphics · 6 via
shielding · 7 union (text frame) · 8 interactive differential-pair length tuning · 9 rectangle (§6.26.2). Types 1 and 3 also occur under the name `Unions`, type 4 under the
differential-pair name, and many smart unions have no name entry.

### A.17 Via structure and other enumerations

| Enumeration | Values |
|---|---|
| `TViaStructureType` | 0 none, 1 1A tenting, 2 1B tenting, 3 2A tenting and covering, 4 2B tenting and covering, 5 3A plugging, 6 3B plugging, 7 4A plugging and covering, 8 4B plugging and covering, 9 5 filling, 10 6A filling and covering, 11 6B filling and covering, 12 7 filling and capping |
| `TViaStructureFeatureType` | 0 tenting, 1 covering, 2 plugging, 3 filling, 4 capping |
| `TViaStructureFeatureSide` | 0 top, 1 bottom, 2 both |
| `TEmbeddedBoardOriginMode` | 0 board origin, 1 bottom left |
| `TUnit` | 0 metric, 1 imperial |

## Appendix B. Glossary

| Term | Meaning |
|---|---|
| block | a length-prefixed byte run inside a primitive record (`[u32 len][bytes]`) |
| board region | a layer-stack region of the board (`BoardRegions`), one per rigid or flex area |
| CFB | Compound File Binary format (OLE2 structured storage), the container of binary `.PcbDoc` files |
| Delphi float | text float with leading space, 15 significant digits and a 4-digit exponent (` 9.00000000000000E+0001`) |
| era | a group of files saved by releases with the same storage set and record layouts (A1–A6, P5, ASCII; §1.4) |
| FileVersionInfo entry | one feature message in `FileVersionInfo`; their count is the era marker |
| free primitive | a primitive not owned by a component (component index 0xFFFF) |
| iu | internal unit, 1/10 000 mil = 2.54 nm |
| keep-out | a primitive with flags2 = 2 that restricts routing instead of being copper |
| object prefix | the keys every object record starts with (`SELECTION`, `LAYER`, `LOCKED`, … §6.0.2) |
| plain / shape-based storage | the two parallel region and body storages: flattened polygon vs exact lines and arcs |
| pour piece | a region produced by pouring a solid polygon |
| primitive | an arc, pad, via, track, text, fill, region or component body stored in a binary storage |
| ps / ws | Pascal-style ANSI string (u8 length) / length-prefixed UTF-16LE string (u32 byte length) |
| record | one entry of a storage's `Data` stream |
| storage | a CFB directory entry holding `Header` and `Data` streams |
| sub-polygon index | the number of a pour piece or pour track inside its polygon |
| template | a pad or via definition from a pad/via library, referred to by GUIDs |
| union | a named group of primitives and objects (`UnionNames`), optionally with behaviour (`SmartUnions`) |
| V6 layer | the legacy one-byte layer number (A.1) |
| V7 layer id | the 32-bit layer identifier (A.2) |

## Appendix C. ASCII key names of binary fields

The ASCII form of a PcbDoc (§2.7) writes many binary fields under Altium's own key names. The tables below give, for
each binary field, the ASCII key that holds the same value (mil → iu, degrees → f64, `TRUE`/`FALSE` → 1/0 or a bit),
for eras A3–A6 and P5. Offsets are within the record block (pads: within
the block named; block 4 = main block, §6.16).

### C.1 Common to all primitives

| Storage | Offset | Type | ASCII key | Note |
|---|---|---|---|---|
| all | 0 | u8 | `LAYER` | V6 layer (`TOP` 1, `MID1` 2 …, `BOTTOM` 32, `TOPOVERLAY` 33 …, `MECHANICAL1`–`16` 57–72, `MULTILAYER` 74), A.1 |
| all | 1 bit 2 | bit | `LOCKED` | inverted: bit 2 set = not locked |
| all | 3 | u16 | `NET` | `Nets6` index |
| all | 7 | u16 | `COMPONENT` | `Components6` index |
| Tracks6 / Arcs6 / Vias6 / Pads6 block 4 / Texts6 | 36 / 48 / 70 / 106 / 119 | u32 | `UNIONINDEX` | |

### C.2 Per storage

| Storage | Offset | Type | ASCII key | Note |
|---|---|---|---|---|
| Tracks6 | 13 / 17 / 21 / 25 | i32 | `X1` / `Y1` / `X2` / `Y2` | |
| Tracks6 | 29 | i32 | `WIDTH` | |
| Tracks6 / Arcs6 | 45 / 56 | u8 | `KEEPOUTRESTRICTIONS` | keep-out objects only |
| Arcs6 | 13 / 17 | i32 | `LOCATION.X` / `LOCATION.Y` | |
| Arcs6 | 21 | i32 | `RADIUS` | |
| Arcs6 | 25 / 33 | f64 | `STARTANGLE` / `ENDANGLE` | |
| Arcs6 | 41 | i32 | `WIDTH` | |
| Fills6 | 13 / 17 / 21 / 25 | i32 | `X1` / `Y1` / `X2` / `Y2` | |
| Fills6 | 29 | f64 | `ROTATION` | the text value may be rounded |
| Vias6 | 13 / 17 | i32 | `X` / `Y` | |
| Vias6 | 21 | i32 | `DIAMETER` | also the per-layer array from 75 when uniform |
| Vias6 | 25 | i32 | `HOLESIZE` | |
| Vias6 | 29 / 30 | u8 | `STARTLAYER` / `ENDLAYER` | offsets from the record layout |
| Vias6 | 32 / 38 | i32 | `CCW` / `CAG` | §6.15.1 |
| Vias6 | 36 | u8 | `CEN` | usually 4 |
| Vias6 | 42 | i32 | `CPR` | |
| Vias6 | 46 | i32 | `CPC` | |
| Vias6 | 54 | i32 | `CSE` | |
| Vias6 | 66 | u8 | `CSEV` | also `SOLDERMASKEXPANSIONMODE` (1 `Rule`, 2 `Manual`) |
| Vias6 | 242 | i32 | `CSB` | |
| Vias6 | 291 / 295 | i32 | `HOLEPOSITIVETOLERANCE` / `HOLENEGATIVETOLERANCE` | order not specified (the values are usually equal) |
| Pads6 block 0 | 0 | ShortString | `NAME` | designator |
| Pads6 block 4 | 13 / 17 | i32 | `X` / `Y` | |
| Pads6 block 4 | 21 / 29 / 37 | i32 | `XSIZE` | top / mid / bottom |
| Pads6 block 4 | 25 / 33 / 41 | i32 | `YSIZE` | top / mid / bottom |
| Pads6 block 4 | 45 | i32 | `HOLESIZE` | |
| Pads6 block 4 | 49 | u8 | `SHAPE` | `ROUND` 1, `RECTANGLE` 2, `ROUNDEDRECTANGLE` 1 (9 in block 5, `TOPLAYERSHAPE` …) |
| Pads6 block 4 | 52 | f64 | `ROTATION` | |
| Pads6 block 4 | 60 | u8 | `PLATED` | |
| Pads6 block 4 | 61 | u8 | `DAISYCHAIN` | `Load` 0, `Terminator` 1, `Source` 2 |
| Pads6 block 4 | 62 | u8 | `PADMODE` | |
| Pads6 block 4 | 67 | u8 | `CCS` | `Relief` 1, `Direct` 2 |
| Pads6 block 4 | 78 | i32 | `CPR` | |
| Pads6 block 4 | 82 | i32 | `CPC` | |
| Pads6 block 4 | 86 | i32 | `CPE`, `PASTEMASKEXPANSION_MANUAL` | |
| Pads6 block 4 | 90 | i32 | `CSE` | top; 121 holds the bottom value |
| Pads6 block 4 | 96 / 104 | u8 | `CCSV` / `CPLV` | cache states |
| Pads6 block 4 | 101 | u8 | `CPEV`, `PASTEMASKEXPANSIONMODE` | 1 `Rule`, 2 `Manual` |
| Pads6 block 4 | 102 | u8 | `CSEV`, `SOLDERMASKEXPANSIONMODE` | 1 `Rule`, 2 `Manual` |
| Pads6 block 4 | 110 | u8/i16 | `PADJUMPERID` | |
| Pads6 block 4 | 162 / 166 | i32 | `HOLEPOSITIVETOLERANCE` / `HOLENEGATIVETOLERANCE` | §6.16.4 |
| Pads6 block 5 | 564 … | u8 × 32 | `TOPLAYERCRPCT`, `MIDLAYER<n>CRPCT`, `BOTTOMLAYERCRPCT` | corner radius % per layer |
| Texts6 | 13 / 17 | i32 | `X` / `Y` | |
| Texts6 | 21 | i32 | `HEIGHT` | |
| Texts6 | 25 | u16 | `FONT` | `DEFAULT` 1, `SANSSERIF` 2 |
| Texts6 | 27 | f64 | `ROTATION` | |
| Texts6 | 35 | u8 | `MIRROR` | |
| Texts6 | 36 | i32 | `WIDTH` | stroke width |
| Texts6 | 43 | u8 | `USETTFONTS` | |
| Texts6 | 44 / 45 | u8 | `BOLD` / `ITALIC` | |
| Texts6 | 46 | UTF-16LE × 32 | `FONTNAME` | |
| Texts6 | 110 / 123 | u8 | `INVERTED` / `USEINVERTEDRECTANGLE` | order not specified (the values are usually equal) |
| Texts6 | 111 | i32 | `INVERTEDTTTEXTBORDER` | |
| Texts6 | 124 / 128 | i32 | `INVRECTWIDTH` / `INVRECTHEIGHT` | |
| Texts6 | 132 | u8 | `TTFINVERTEDTEXTJUSTIFY` | |
| Texts6 | 133 | i32 | `TTFOFFSETFROMINVERTEDRECT` | |
| Texts6 | 137 / 141 | i32 | `BARCODEFULLWIDTH` / `BARCODEFULLHEIGHT` | |
| Texts6 | 145 / 149 | i32 | `BARCODEXMARGIN` / `BARCODEYMARGIN` | |
| Texts6 | 153 | i32 | `BARCODEMINWIDTH` | |
| Texts6 | 159 | u8 | `BARCODEINVERTED` | |
| Texts6 | 160 | u8 | `TEXTKIND` | |
| Texts6 | 161 | UTF-16LE × 32 | `BARCODEFONTNAME` | |
| Texts6 | 240 | u8 | `ADVANCESNAPPING` | 241 is always 0 (§6.18.2) |
| Texts6 | 244 / 248 | i32 | `JUSTIFICATIONCENETERX` / `JUSTIFICATIONCENETERY` | Altium's spelling |
| Texts6 block 2 | 0 | ShortString | `TEXT` | ANSI string; non-ANSI strings are written as `WIDESTRING` |
| `WideStrings6` | — | — | `WIDESTRING` | comma-separated UTF-16 code units of the text (surrogate pairs for non-BMP) |

### C.2a Further keys

Altium Designer 26 writes these binary fields under the following ASCII keys (details in the §6 tables):

| Storage | Offset | Type | ASCII key | Note |
|---|---|---|---|---|
| all | 1 bits 0x01, 0x02, 0x08, 0x10, 0x20, 0x40, 0x80 | bit | `SELECTION`, `POLYGONOUTLINE`, `USERROUTED`, `TEARDROP`, `TENTINGTOP`, `TENTINGBOTTOM`, `TESTPOINT_TOP` | §6.11.1; `TESTPOINT_BOTTOM` is flags2 0x01 |
| Tracks6 / Arcs6 | 5 | u16 | `POLYGON` | absent for 0xFFFF, `-2` for 0xFFFE |
| Tracks6 / Arcs6 | 33 / 45 | u16 | `SUBPOLYINDEX` | |
| Tracks6 / Fills6 | 41 / 42 | u32 | `LAYER_V7` | |
| Fills6 | 38 / 46 | u32 / u8 | `UNIONINDEX` / `KEEPOUTRESTRICTIONS` | |
| Vias6 | 31 | u8 | `CCS` | |
| Vias6 | 58 / 60 / 67 / 68 | u8 | `CPL` / `CCSV` / `CPCV` / `CPLV` | §6.15.1 |
| Vias6 | 61–64 | u8 | `CCWV`, `CENV` / `CAGV`, `CPRV` | pairs {61, 62} and {63, 64} as pad 97–100 |
| Vias6 | 65 | u8 | `CPEV` | |
| Vias6 | 70 | u32 | `UNIONINDEX` | |
| Vias6 | 207 / 208 | u8 | `ASSYTESTPOINT_TOP` / `ASSYTESTPOINT_BOTTOM` | |
| Vias6 | 209 | u8 × 32 | `REMOVEDPADS` | one 0/1 byte per copper layer ([0] top, [k] Mid k, [31] bottom) |
| Vias6 | 241 | u8 | `CUSE` | separate bottom expansion |
| Pads6 blocks 1 / 2 / 3 | 0 | ShortString | `SWAPID_PAD` / `SWAPID_GATE` + `\|&\|` + owner part / `SWAPPEDPADNAME` | §6.16.1 |
| Pads6 block 4 | 68 / 74 | i32 | `CCW` / `CAG` | |
| Pads6 block 4 | 94 | u8 | `CPL` | |
| Pads6 block 4 | 97–100 / 103 | u8 | `CCWV`, `CENV`, `CAGV`, `CPRV` / `CPCV` | the pairs {97, 98} = {`CCWV`, `CENV`} and {99, 100} = {`CAGV`, `CPRV`}; the order within each pair is not specified (NOTE: probably as listed) |
| Pads6 block 4 | 118 / 119 | u8 | `ASSYTESTPOINT_TOP` / `ASSYTESTPOINT_BOTTOM` | |
| Pads6 block 4 | 120 / 121 | u8 / i32 | `CUSE` / `CSB` | |
| Pads6 block 4 | 125 | u8 | `SOLDERMASKEXPANSIONFROMHOLEEDGE` | |
| Pads6 block 4 | 185 bit 0x02 | bit | `CPEE` | paste enabled: SMD pads normally 3, 1 where `CPEE=FALSE`; through-hole pads normally 1, 3 where `CPEE=TRUE` (Altium ignores the byte on load, §6.16.5) |
| Pads6 block 5 | 261 / 262 / 263 / 267 | u8 / u8 / i32 / f64 | `DRILLTYPE` / `HOLETYPE` / `HOLEWIDTH` / `HOLEROTATION` | |
| Pads6 block 5 | 275 | i32 × 32 | `PADXOFFSET0` … `31` | Y offsets at 403 (`PADYOFFSET0` … `31`; key names informative) |
| Pads6 block 5 | 531 | u8 | `OVERRIDEWITHV6_6SHAPES` | |
| Pads6 block 5 | 596 | u8 × 32 | `REMOVEDPADS` | as Vias6 209 |
| thermal row | 0 / 5 / 6 / 10 / 15 / 19 | | `THERMALPROFILELAYER1`, `…CONNECTSTYLE1`, `…AIRGAPWIDTH1`, `…CONDUCTORWIDTH1`, `…ENTRIES1`, `…EXPANSION1` | §6.16.6 |
| Texts6 | 25 | u16 | `FONT` | `SERIF` 3 |
| Texts6 | 111 | i32 | `TEXTBORDERMARGIN` | = `INVERTEDTTTEXTBORDER` |
| Texts6 | 133 | i32 | `TEXTBORDEROFFSET` | = `TTFOFFSETFROMINVERTEDRECT` |
| Texts6 | 157 / 158 / 225 | u8 | `BARCODEKIND` / `BARCODERENDERMODE` / `BARCODESHOWTEXT` | |
| Texts6 | 226 | u32 | `LAYER_V7` | |
| Texts6 | 230 / 231 | u8 | `MULTILINE` / `BORDERSPACETYPE` | |

### C.3 ASCII-only and unresolved keys

* ASCII-only: `INDEXFORSAVE` (the record's index in the binary storage), the text bounding box `X1 Y1 X2 Y2` (computed),
  and pad `UNIQUEID` (kept in `UniqueIDPrimitiveInformation` in the binary, §6.28).
* ASCII-only views of other data: pad `SHAREDUNIONOWNER` / `SHAREDUNIONINDEX` (derived from the
  `SharedUnion` owner records, §6.17.3); pad `CBPEE=TRUE` and `PASTEMASKENABLED=FALSE`, which occur only together with
  `CPEE=FALSE` and have no bit of their own.
* `ADVANCEMODE` is not a text key: it occurs only in `SmartUnions` records of `UNIONTYPE` 1 and 3, always `FALSE`
  (§6.26.2).
* Unresolved: the order within the cache-state pairs {`CCWV`, `CENV`} and {`CAGV`, `CPRV`} (pad 97/98 and
  99/100, via 61/62 and 63/64) (NOTE: probably as listed); Altium Designer 26 overwrites stored cache states on save.
* Pad 96 = `CCSV` and 104 = `CPLV`; via 60 = `CCSV` and 68 = `CPLV` (§6.15.1); `TEXTBORDEROFFSET` is Texts6 133 (C.2a).
* `TENTING` (ASCII) is TRUE when either tenting bit is set; on tracks only `TENTING` is exported (§6.11.1).
* Region, ComponentBody, Polygon and Component records of the ASCII form carry the same keys as the property text of
  `Regions6`, `ComponentBodies6`, `Polygons6` and `Components6`; the ASCII form has one more Region record than
  `Regions6`, the board region (`OBJECTKIND=BoardRegion`), which the binary keeps in `BoardRegions`.

## Licence

MIT License

Copyright (c) 2026 the PCBDOC-FORMAT contributors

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
