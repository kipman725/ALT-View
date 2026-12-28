# Altium Designer `.OutJob` File Format Specification (unofficial)

Version 0.7 (draft)

**Origin of the information.** This specification is based on publicly available information and on analysis of
Output Job files saved by Altium Designer. No Altium program code was decompiled or examined.

**Status.** Unofficial draft. Not produced, endorsed or reviewed by Altium. Altium, Altium Designer, CircuitMaker and
Protel are trademarks of Altium LLC and its affiliates, used here only to identify the file format. Provided as is,
without warranty: it may be incomplete or wrong, and later versions of Altium Designer may change the format.

**Licence.** MIT License, Copyright (c) 2026 the OUTJOB-FORMAT contributors; full text in the Licence section at the end.

## Contents

1. Introduction
2. Container and text encoding
3. INI grammar
4. Value encoding
5. Document model
6. Section reference (6.1 … 6.8)
7. Output generators (7.1 … 7.5)
8. Data-source bindings and variants
9. Companion information (project, folders, release)
10. Writer checklist
11. Reader checklist
12. Unresolved aspects

Appendix A. Enumerations · Appendix B. Glossary · Appendix C. Option records of the output generators · Licence

---

## 1. Introduction

### 1.0 Scope

This document specifies the `.OutJob` output job file of Altium Designer: its text encoding, its INI grammar, the
sections and key families of files saved by Altium Designer, and the meaning of the keys that define output
containers (printer, PDF, folder structure, video, web), output generators (Gerber, NC drill, ODB++, bill of materials,
pick and place, PDF, STEP, Draftsman, …), their option records, the data sources they are bound to, variants, and the
publish and medium settings. Its purpose is interoperability: to allow independently developed software to read the
output definitions of a project, to list what a job would produce and where, and to write job files that Altium
Designer opens. It describes the data in the files only, not the Altium Designer program, and not the content of the
files an output job *generates*.

§2–§4 apply to every reader and writer; §5 and §6 describe the file; §7 the output generators and their option
records; §8 how outputs find their documents and variants; §9 how a job relates to its project; §10 and §11 collect
the requirements for writers and readers; §12 lists the aspects of the format that are not yet determined.

The grammar is the grammar of `PRJPCB-FORMAT.md` §3. The `[OutputGroup<n>]` sections of a project file
(`PRJPCB-FORMAT.md` §6.9) use the output keys of §6.4 (`OutputType<k>`, `OutputName<k>`, `OutputDocumentPath<k>`,
`OutputVariantName<k>`, `OutputEnabled<k>`, `OutputDefault<k>`, `PageOptions<k>` and the option records of §6.5) and
the group keys `Name`, `Description`, `TargetPrinter` and `PrinterOptions`; the other keys of `[OutputGroup1]` (the
medium keys of §6.3, `TargetOutputMedium`, `VariantName`, `VariantScope`, `CurrentConfigurationName`,
`IncludedInRelease`, `OutputCategory<k>`, `OutputEnabled<k>_OutputMedium<j>`, `PcbPrintPreferences<k>`) occur only in
output jobs. The documents that outputs read have their own specifications: `.PcbDoc` (`PCBDOC-FORMAT.md`), `.SchDoc`
(`SCHDOC-FORMAT.md`), `.PCBDwf` (`PCBDWF-FORMAT.md`) and `.BomDoc` (`BOMDOC-FORMAT.md`); layer identifiers are those of
`PCBDOC-FORMAT.md` §5.7.2.

### 1.1 Overview

An `.OutJob` file is a Windows INI text file. It stores one output group: a list of **outputs** (output generators,
for example *Gerber Files*, *NC Drill Files*, *Bill of Materials*, *Assembly Drawings*), a list of **output media**
(containers such as *PDF*, *Print Job*, *Folder Structure*, *Video*, *Publish To Web*) and, for every pair of output and
medium, whether the output goes to that medium. Each output carries its own option record (tens to hundreds of
`|`-separated settings), each medium carries its path and naming settings.

```
[OutputJobFile]
Version=1.0
Caption=
...
[OutputGroup1]
Name=Job1.OutJob
TargetOutputMedium=Folder Structure
VariantName=[No Variations]
OutputMedium1=Print Job
OutputMedium1_Type=Printer
OutputMedium2=PDF
OutputMedium2_Type=Publish
OutputMedium3=Folder Structure
OutputMedium3_Type=GeneratedFiles
OutputType1=Gerber
OutputName1=Gerber Files
OutputCategory1=Fabrication
OutputDocumentPath1=
OutputEnabled1=1
OutputEnabled1_OutputMedium1=0
OutputEnabled1_OutputMedium2=0
OutputEnabled1_OutputMedium3=1
Configuration1_Name1=OutputConfigurationParameter1
Configuration1_Item1=Record=GerberView|GerberUnit=Metric|NumberOfDecimals=4|...
...
[PublishSettings]
OutputFilePath2=...
...
[GeneratedFilesSettings]
RelativeOutputPath3=...
```

An output job holds no design data: documents are named by path (or by a token such as `[Project Physical Documents]`),
and the options reference layers, units and report columns only. The job is listed in the project as a document
(`PRJPCB-FORMAT.md` §6.3; folder *Settings*, *Output Job Files*, `PRJPCB-FORMAT.md` §9.1).

### 1.2 Conventions

**Requirement keywords.** The key words MUST, MUST NOT, REQUIRED, SHALL, SHALL NOT, SHOULD, SHOULD NOT, RECOMMENDED,
MAY and OPTIONAL are to be interpreted as described in RFC 2119.

**Informative notes.** Paragraphs and table cells beginning "NOTE:" are informative, as is any statement qualified
by "probably"; they describe a probable interpretation that is not part of the specification.

**Normative references.** RFC 2119; `PRJPCB-FORMAT.md` (grammar and project sections); `PCBDOC-FORMAT.md` (units and
layer identifiers).

**Citations.** Other specifications of this set are cited by file name, e.g. `SCHDOC-FORMAT.md` §6.1.

**Notation.** `[Name]` is a section header. `<n>`, `<k>`, `<j>` in a key name stand for a decimal number written
without leading zeros, starting at 1 (`OutputType<k>` = `OutputType1`, `OutputType2`, …). A *key family* is a set of keys
that differ only in such numbers. A *property list* is a value of the form `Name=Value|Name=Value|…` (§4.4); an *item*
is the value of a `Configuration<k>_Item<j>` key. In examples, names in angle brackets (`<name>`, `<folder>`) are
placeholders.

### 1.3 Conformance

* A **conforming reader** MUST read every output job file of §1.4 and MUST follow §11.
* A **conforming writer** MUST produce files that follow §2–§6 and §10. The minimum content is defined in §10.1. A
  writer SHOULD write the sections and keys Altium Designer writes, in its order (§5.2), so that its files compare
  cleanly with files re-saved by Altium Designer.

### 1.4 Versions

`[OutputJobFile] Version` is `1.0`; no other value is defined. Files saved by different releases of Altium Designer
differ in layout: the section order (§5.2 variants A, B and C) and the presence of the vault fields (§6.1). This
specification covers all these layouts; keys that only some releases write are marked as such.

---

## 2. Container and text encoding

### 2.1 File

The output job is one text file with the extension `.OutJob` (letter case varies: `.OutJob`, `.OUTJOB`, `.outjob`,
`.Outjob`). It is not a compound file and has no binary header. Derived files with other extensions that are
not job files exist next to them: `.OutJobPreview` (preview images under `__Previews`), `.OutJob_loc` (editor lock
files named `~$<name>.OutJob_loc`), and `.OutJob.MDJ` (a file of another program). A reader MUST check that the text
starts with `[OutputJobFile]` after an optional BOM (§11).

A `.OutJob` file of zero bytes is not a valid output job; Altium Designer opens it as a new default job (§10.3).

### 2.2 Character encoding and BOM

| First bytes | Encoding |
|---|---|
| `EF BB BF` | UTF-8; the BOM is not part of the text |
| anything else | the ANSI code page of the writing machine (in most files plain ASCII) |

* Altium Designer **keeps the encoding of the file it loaded**: a file with a BOM is saved with a BOM (also when its
  text is pure ASCII); a file without BOM is read and written in the ANSI code page, so UTF-8 bytes without BOM
  (`C3 A4`) are saved unchanged byte for byte (read as two cp1252 characters), and a cp1252 byte (`E4`) is saved as
  `E4`. A job created from scratch is pure ASCII and has no BOM.
* A job **created in the editor** (*File » New » Output Job File*) with a non-ASCII output name is written in the ANSI
  code page without BOM: an output named `Prüfung Ω` is saved as `OutputName1=Pr` + byte `FC` + `fung O`; `ü` becomes
  the cp1252 byte and `Ω` (not in cp1252) is replaced by `O`. Altium Designer 26 does not add a BOM itself; files with
  a UTF-8 BOM also exist.
* Text outside ASCII occurs only in names and paths (`OutputName<k>`, `OutputMedium<k>`, `DocumentPath`, file names).

Readers MUST decode as UTF-8 when the BOM is present. Without BOM a reader SHOULD decode as `PRJPCB-FORMAT.md` §2.2
specifies: as UTF-8 when the bytes are valid UTF-8, otherwise in the ANSI code page (cp1252). Altium Designer itself
uses the ANSI code page, so it mis-decodes a UTF-8 file without BOM. Writers MUST write UTF-8 with BOM when the text has
non-ASCII characters (Altium Designer reads and keeps it), and SHOULD omit it otherwise. Writing cp1252 without BOM is
what Altium Designer itself does, but it cannot hold characters outside that code page.

### 2.3 Line ends

Altium Designer writes CR LF on every save, whatever the line ends of the loaded file. Files with LF line ends also
occur; they come from version-control checkouts that normalise line ends and say nothing about the writer. Readers MUST
accept CR LF, LF and mixed line ends. Writers SHOULD write CR LF. A file ends with a line end followed by a blank line.

---

## 3. INI grammar

The grammar is that of `PRJPCB-FORMAT.md` §3: lines are section headers `[name]`, key lines `key=value` (split at the
first `=`, so values may contain `=`), and blank lines; no comments, no continuation lines; values are not quoted and
run to the line end. Altium Designer writes no spaces around `=` and one blank line after each section.
Additions and differences:

* **Long lines.** A value can be very long (Gerber and PDF 3D items run to several thousand characters, BOM and Pick
  Place column lists to tens of thousands). Readers MUST NOT limit the line length.
* **Duplicate sections and keys.** Altium Designer writes no section twice and no key twice within a section; a few
  *property lists* contain a name twice (§4.4).
* **Letter case.** Section and key names have a fixed letter case. Unlike a project file (`PRJPCB-FORMAT.md` §3.2),
  Altium Designer reads the section names of an output job case-insensitively (§10.3). Output type names
  (`OutputType<k>`), medium types and record names are case-sensitive tokens (§7, Appendix A).
* **Numbering.** Families (`OutputType<k>`, `OutputMedium<k>`, `Configuration<k>_Item<j>`) are numbered from 1 without
  gaps.

---

## 4. Value encoding

### 4.1 Booleans

Two spellings are used, by key family: `True` / `False` inside property lists (§4.4) and in the `[CAMtasticOutputs]`
section; `1` / `0` in the plain keys of `[OutputGroup1]`, `[PublishSettings]` and `[GeneratedFilesSettings]`. A writer
MUST keep the spelling of the key.

### 4.2 Numbers and lengths

Integers are decimal. Lengths in option records are integers in the board's internal unit, 1/10 000 mil (0.0000254 mm;
`FilmBorderSize=10000000` is 1 000 mil = 1 inch, `MaxApertureSize=2500000` is 250 mil, `DDSymbolSize=500000` is 50 mil),
the same unit as in `PCBDOC-FORMAT.md`. Exceptions: `PlusApertureTolerance` / `MinusApertureTolerance` are small
integers whose unit is not specified (§12), and print scales are reals (below). Real numbers use `.` and may use
exponent notation (`Zoom=2.43333333333333E-5`, `QuatW=4.37113882867379E-8`). Print scales and corrections are written
with two decimals in `PageOptions<k>` (`PrintScale=1.00`).

### 4.3 Colours and layer identifiers

Colours (`Color For TopLayer=255`) are decimal COLORREF (`0x00BBGGRR`, low byte red; `R + 256·G + 65536·B`), the
convention of `PCBDOC-FORMAT.md` §4.12. The default layer colours in `PcbPrintPreferences` are
`Color For TopLayer=255` (red), `Color For BottomLayer=16711680` (blue) and `Color For Mechanical1=8388736` (purple).
Layers are named in three ways: by token (`Layer=TopLayer`, `Layer=Mechanical13`, `Layer=MultiLayer`; Appendix A.4), by
display name (`Top Layer`, `Mechanical Layer 30`, `Internal Plane 1`) in layer-pair keys and colour tables, and by
**decimal V7 layer id** in the serialised layer sets of Gerber, Gerber X2 and ODB++ options (§7.2.1): `16973830` is
`0x01030006`, Top Overlay, in the id scheme of `PCBDOC-FORMAT.md` §5.7.2 (signal `0x0100xxxx`, plane `0x0101xxxx`,
mechanical `0x0102xxxx`, system `0x0103xxxx`, including 24 and 25, top and bottom pad master).

### 4.4 Property lists and items

Option values are property lists: `Name=Value` pairs separated by `|`, written as the value of one key
(`PageOptions1=Record=PageOptions|CenterHorizontal=True|…`). The first pair is mostly `Record=<kind>`; for some output
kinds `Record` is the *last* pair (Gerber, drill and print views list their pairs in alphabetical order, so `Record`
sorts late). An item that has a `Record` pair has it exactly once. Rules:

* Split at `|`, then each pair at the **first** `=`. A pair without `=` occurs only as an empty first element of some
  BOM items (`|NumberOfDecimals=3|…`) and in truncated items (§12).
* Values may contain `=` (`Filter=(Mounting Technology = 'SMD')`), commas, quotes, backslashes and spaces, but never `|`
  and never a line break.
* A name may occur twice in one property list: most Gerber items write seven names (`GenerateDRCRulesFile`,
  `GerberUnit`, `MinusApertureTolerance`, `NumberOfDecimals`, `OptimizeChangeLocationCommands`,
  `PlusApertureTolerance`, `Sorted`) twice with equal values; a few items repeat other names with different values
  (`Mirror.Set`, `AddToAllPlots_`). Which occurrence Altium Designer uses is not specified (§12). A reader SHOULD take
  the **last** occurrence and a writer SHOULD write each name once.
* Unknown names MUST be kept when a reader re-writes a record (§11).

Special string forms inside values: an absolute path (`<abs path>\<name>.PcbDoc`) in `DocumentPath` (§8.1);
`=Expression` (starts with `=`) in the file-name keys of §6.6 (special strings, §8.4); `[Token]` in paths (§8.2);
serialised layer sets (§7.2.1); a hexadecimal string for BOM filters (§7.3.3);
`Name:…,Fixed:…,Metric:…,Visible:…,Sort:…,Position:…` column descriptors (§7.3.4).

---

## 5. Document model

### 5.1 Sections

| Section | Count | Content |
|---|---|---|
| `[OutputJobFile]` | 1 | header: version, caption, vault fields (§6.1) |
| `[OutputGroup1]` | 1 | the job: media, outputs, option records (§6.2–§6.5); always number 1 |
| `[PublishSettings]` | 0–1 | one block of keys per publish-type, multimedia or web medium (§6.6); absent only in the oldest layout |
| `[GeneratedFilesSettings]` | 0–1 | one block of keys per publish and generated-files medium (§6.7); absent only in the oldest layout |
| `[CAMtasticOutputs]` | 0–1 | what to open in the CAM editor after generating (§6.8); older releases only |

There is exactly one output group, `[OutputGroup1]`; unlike a project file (`PRJPCB-FORMAT.md` §6.9), a job never holds
several groups. Altium Designer writes no other section.

### 5.2 Order

Variant A (most releases): `[OutputJobFile]`, `[OutputGroup1]`, `[PublishSettings]`, `[GeneratedFilesSettings]`, then
`[CAMtasticOutputs]` where present (rarely before `[PublishSettings]`).

Variant B: `[OutputJobFile]` with only `Version=1.0`, then `[PublishSettings]`, `[GeneratedFilesSettings]`,
`[OutputGroup1]`. In these files `[OutputGroup1] Name` is empty and the header has no vault fields.

Variant C (the oldest releases): `[OutputJobFile]`, `[OutputGroup1]` without media and without the enabling matrix, no
`[PublishSettings]` or `[GeneratedFilesSettings]`; `PrinterOptions` has no `PrintJobKind`.

Altium Designer 26 does not keep the section order of the file it loaded. It writes the sections that existed in the
input, except `[OutputGroup1]`, in their input order (unknown sections included), then `[OutputGroup1]`, then the
sections it had to create: a missing `[PublishSettings]` is written last, a missing header before the group. So a file
with a `[PublishSettings]` section is saved in the order `[OutputJobFile]`, any unknown section, `[PublishSettings]`,
`[GeneratedFilesSettings]`, `[OutputGroup1]` (variant B order), and a file without `[PublishSettings]` (or an empty or
header-only file) in the order `[OutputJobFile]`, `[OutputGroup1]`, `[PublishSettings]`, `[GeneratedFilesSettings]`. A
reader MUST NOT rely on the section order.

Within `[OutputGroup1]` the keys are in this order:

1. group keys (§6.2): `Name`, `Description`, `TargetOutputMedium`, `VariantName`, `VariantScope`,
   `CurrentConfigurationName`, `TargetPrinter`, `PrinterOptions`;
2. medium keys (§6.3): `OutputMedium<j>`, `OutputMedium<j>_Type`, and for printer media `OutputMedium<j>_Printer`,
   `OutputMedium<j>_PrinterOptions`, for every medium j in turn;
3. per output k in turn (§6.4): `OutputType<k>`, `OutputName<k>`, `OutputCategory<k>`, `OutputDocumentPath<k>`,
   `OutputVariantName<k>`, `OutputEnabled<k>`, `OutputEnabled<k>_OutputMedium<j>` (every medium j), `OutputDefault<k>`,
   `PageOptions<k>` (print outputs only), `Configuration<k>_Name<j>` / `Configuration<k>_Item<j>` pairs (§6.5),
   `PcbPrintPreferences<k>` (PCB print outputs only).

Group keys appear before the media in older releases and after `OutputMedium` in a few; files with `VariantName`
write it directly after `TargetOutputMedium`.

### 5.3 What is a medium, what is an output

An **output** is a generator with its options (what to produce: Gerber files, a BOM, a schematic print). A **medium** is
where the result goes and in what packaging (a printer, one PDF file, a folder of generated files, a video, a web
folder). The matrix `OutputEnabled<k>_OutputMedium<j>` says which outputs go to which medium (§6.4). Output jobs
generate by medium: *Generate Content* on a medium of type `Publish` makes a PDF from every output enabled for it;
on a `GeneratedFiles` medium it writes each enabled output's native files into folders (§9.2).

---

## 6. Section reference

### 6.1 `[OutputJobFile]`

| Key | Value |
|---|---|
| `Version` | `1.0` |
| `Caption` | text, mostly empty (e.g. `Assembly`, `Output Job - Fabrication`) |
| `Description` | text, mostly empty |
| `VaultGUID`, `ItemGUID`, `RevisionGUID`, `FolderGUID`, `LifeCycleDefinitionGUID`, `RevisionNamingSchemeGUID` | GUID text or empty |
| `ItemHRID`, `RevisionId`, `VaultHRID`, `AutoItemHRID`, `NextRevId` | text or empty (`VaultHRID` names the vault) |

The twelve keys after `Version` are Altium's vault (managed content) fields; in a file never saved to a vault they are
empty. They appear together or not at all (older files have `Version` only; so do the files of §5.2 variant B). A
writer MAY omit them. Whether Altium Designer adds them on the next save is not specified.

### 6.2 Group keys (`[OutputGroup1]`)

| Key | Value |
|---|---|
| `Name` | the job's file name (e.g. `<name>.OutJob`; empty in older files) |
| `Description` | text, empty |
| `TargetOutputMedium` | the *name* (`OutputMedium<j>`) of the medium selected in the editor |
| `VariantName` | the variant the job is generated for: `[No Variations]` or a project variant description |
| `VariantScope` | `0`, `1` or `2`; meaning §8.3 |
| `CurrentConfigurationName` | the *configuration* (`[Configuration<n>]` of the project, `PRJPCB-FORMAT.md` §6.7) used; mostly empty |
| `TargetPrinter` | printer name for print media (`Virtual Printer` or the name of a Windows printer) |
| `PrinterOptions` | property list `Record=PrinterOptions\|Copies=1\|Duplex=1\|TrueTypeOptions=3\|Collate=1\|PrintJobKind=1\|PrintWhat=1` |
| `IncludedInRelease` | `0` or `1`; only in files of the oldest layout (no vault fields, no `VariantName`/`VariantScope`); §9.3 |

`TargetPrinter` and `PrinterOptions` are present even when no medium is of type `Printer`.

NOTE: In `PrinterOptions`, `PrintJobKind` probably selects 0 = print as a single job, 1 = print as multiple jobs, and
`PrintWhat` 0 = all documents, 1 = active document, 2 = selection, 3 = screen region, as Altium Designer's print
settings name them.

### 6.3 Output media

Each medium j (j = 1…n, no gaps) has:

| Key | Value |
|---|---|
| `OutputMedium<j>` | the medium's name, unique within the job (`Print Job`, `PDF`, `Folder Structure`, `Video`, `Publish To Web`, or a user name) |
| `OutputMedium<j>_Type` | the medium kind (below) |
| `OutputMedium<j>_Printer` | printer name of a `Printer` medium, mostly empty; only for `Printer` |
| `OutputMedium<j>_PrinterOptions` | property list as `PrinterOptions` of §6.2; only for `Printer` |

Medium kinds:

| `_Type` | Meaning | Settings section |
|---|---|---|
| `GeneratedFiles` | native output files written to a folder structure (shown as *Folder Structure* by default) | `[PublishSettings]` and `[GeneratedFilesSettings]` |
| `Publish` | one PDF made from the print-type outputs (*PDF*) | `[PublishSettings]`, `[GeneratedFilesSettings]` |
| `Printer` | a printer or virtual printer (*Print Job*) | none |
| `Multimedia` | a video of 3D output (*Video*) | `[PublishSettings]`, `[GeneratedFilesSettings]` |
| `PublishToWeb` | HTML for a web server (*Publish To Web*) | `[PublishSettings]` |

A new job has four media: `Print Job` (`Printer`), `PDF` (`Publish`), `Folder Structure` (`GeneratedFiles`) and `Video`
(`Multimedia`); `Publish To Web` is a common fifth. Media may be renamed, duplicated and deleted; files of the oldest
layout (§5.2 variant C) have none.

### 6.4 Outputs

Each output k (k = 1…n, no gaps) has:

| Key | Value |
|---|---|
| `OutputType<k>` | the generator, a token of §7 / Appendix A.1 |
| `OutputName<k>` | the output's display name; a user choice (e.g. `Gerber Files`, `Top Assembly Drawing`) |
| `OutputCategory<k>` | `Documentation`, `Fabrication`, `Assembly`, `Report`, `Export`, `Validation`, `Netlist` or `PostProcess`; absent in some outputs, and in all outputs of some older files |
| `OutputDocumentPath<k>` | the document the output reads (§8.1, §8.2); empty = the focused/default document |
| `OutputVariantName<k>` | the variant for this output only; empty = the group's `VariantName` (§8.3) |
| `OutputEnabled<k>` | `0` / `1`, derived from the matrix (below) |
| `OutputEnabled<k>_OutputMedium<j>` | `0` = output k is not part of medium j; a number n >= 1 = it is part of medium j and is the n-th output of that medium; present for every k and j |
| `OutputDefault<k>` | `0` |
| `PageOptions<k>` | property list `Record=PageOptions\|…`; only for outputs that print (§7.4) |
| `PcbPrintPreferences<k>` | property list of colour and font preferences, or empty (§7.2.2); only for PCB print outputs |
| `Configuration<k>_Name<j>`, `Configuration<k>_Item<j>` | the option records of the output (§6.5) |

**Enabling and order.** `OutputEnabled<k>_OutputMedium<j>` is 0 when output k is not part of medium j, and otherwise the
position of k in the list of outputs of medium j: for each medium the non-zero values are normally the numbers 1…N,
each once (gaps occur, e.g. after outputs were deleted), and they need not follow the output numbers k. *Generate
Content* on medium j processes the outputs with a non-zero entry. NOTE: The non-zero values probably give the order in
which they are generated.

`OutputEnabled<k>` is **derived** from the matrix: on every save Altium Designer writes 1 when the matrix entry of output
k for the medium named by `TargetOutputMedium` is non-zero and 0 otherwise; with an empty or unknown
`TargetOutputMedium` it writes 0 for every output. The value read from the file is ignored. Files edited or saved by
other programs may hold values that do not match the matrix. When the matrix is missing Altium Designer rebuilds it from
the output types, not from `OutputEnabled<k>` (§10.3).

`OutputDefault<k>` is 0; its meaning is not specified (§12). Altium Designer keeps a value of 1 on load and save and
neither rejects nor resets it.

### 6.5 Option records (`Configuration<k>_Name<j>` / `Configuration<k>_Item<j>`)

The options of output k are stored as numbered pairs j = 1…m:

* `Configuration<k>_Name<j>` is `OutputConfigurationParameter<j>` (the *kind* of record is in the item's `Record` pair)
  or a descriptive name (BOM and component cross reference only, §7.3.3): `ColumnNameFormat`, `General`, `Filter`,
  `FilterString`, `FilterString_Base`, `FilterString_Flat`, `GroupOrder`, `SortOrder`, `VisibleOrder`,
  `VisibleOrder_Flat`, `VisibleOrder_Base`, `VisibleOrder_Consolidated`, `PCBDocument`, `PCBDocument<n>`,
  `PcbDocumentFileName`, `ForceUpdateSettings`.
* `Configuration<k>_Item<j>` is the property list (§4.4) of that record. Each record has its own `Record=` kind (the
  kinds are listed per output type in §7 and Appendix C).
* An output may have several records, in a fixed order per type (e.g. a *PCB Print* has one `PcbPrintView`, one or more
  `PcbPrintOut` (one per print sheet, `Index` 0…) each followed by its `PcbPrintLayer` records, §7.2.2).
* An output of a type without options has no records (`ComponentCrossReference` has only the named BOM-style items).

Items may end with `|DocumentPath=<abs path>` (§8.1): the document the record was last configured for. The same
record can occur without it.

### 6.6 `[PublishSettings]`

One block of keys per medium j of type `Publish`, `Multimedia`, `PublishToWeb` or `GeneratedFiles` (the key suffix is
the medium number j, the index of `OutputMedium<j>`). Key families:

| Key | Value |
|---|---|
| `OutputFilePath<j>` | the last generated file or folder (absolute path), shown in the editor: a file (`<folder>\<name>.PDF`, `<folder>\<name>.wmv.avi`) or a folder with trailing `\` |
| `ReleaseManaged<j>` | `1`: the medium's folder is managed by the release (`[Release]` of the project); `0` custom |
| `OutputBasePath<j>` | the output base folder: a relative path (by default `Project Outputs for <ProjectName>`) or an absolute one |
| `OutputPathMedia<j>` | the *Media* path part: empty, `[Media Name]`, `[Media Type]`, a literal text, or `=Expression` (§8.4) |
| `OutputPathMediaValue<j>` | the evaluated value of the above, or empty |
| `OutputPathOutputer<j>` | the *Output* path part: `[Output Type]`, `[Output Custom]`, `[Output Name]`, empty, or literal |
| `OutputPathOutputerPrefix<j>` | text or `=Expression` added before the output part |
| `OutputPathOutputerValue<j>` | the evaluated custom output part |
| `OutputFileName<j>` | the file name of a single-file medium (`<name>.PDF`, `<name>.wmv`), empty otherwise |
| `OutputFileNameMulti<j>` | file-name pattern when the medium makes several files |
| `UseOutputNameForMulti<j>` | `1`: name the files after the outputs |
| `OutputFileNameSpecial<j>` | `=Expression` for the file name (e.g. `=ProjectName`, `=ProjectName+<Parameter>+'_Gerber'`), §8.4 |
| `OpenOutput<j>` | `1`: open the result after generating |
| `PromptOverwrite<j>` | `1`; `Publish`, `Multimedia`, `PublishToWeb` |
| `PublishMethod<j>` | `0`, `1`, `2`, `3`, `5` (below) |
| `ZoomLevel<j>` | percent 0…100, usually `50` |
| `FitSCHPrintSizeToDoc<j>`, `FitPCBPrintSizeToDoc<j>` | `0` / `1` |
| `GenerateNetsInfo<j>`, `MarkPins<j>`, `MarkNetLabels<j>`, `MarkPortsId<j>` | `0` / `1` PDF export options (nets information, pin and net label markers, port ids) |
| `ShowComponentParameters<j>`, `GlobalBookmarks<j>`, `GenerateTOC<j>` | `0` / `1`; PDF options (parameters, global bookmarks, table of contents); files of one release write `GenerateTOC` without the suffix in place of `GenerateTOC<j>` |
| `PDFACompliance<j>` | `Disabled`, `PDF/A-1a`, `PDF/A-3a` |
| `PDFVersion<j>` | `Default`, `1.4`, `1.7` |
| `WebOutputMediumType<j>`, `OutputDirectory<j>` | `FS` (file system) and the web output folder (default `.\WebOutput`) for `PublishToWeb` media |
| `MediaFormat<j>`, `FixedDimensions<j>`, `Width<j>`, `Height<j>`, `MultiFile<j>`, `FramesPerSecond<j>`, `FramesPerSecondDenom<j>`, `AviPixelFormat<j>`, `AviCompression<j>`, `AviQuality<j>`, `FFmpegVideoCodecId<j>`, `FFmpegPixelFormat<j>`, `FFmpegQuality<j>`, `WmvVideoCodecName<j>`, `WmvQuality<j>` | video settings of `Multimedia` media: `Windows Media file (*.wmv,*.wma,*.asf)`, `3GP2 (…) (*.3g2)`, `MP4 format (*.mp4)`, `ASF format (…)`; typically 1920 x 1080, 25 fps |

`PublishMethod<j>` values: `0` and `1` on `Publish` media (both write `.pdf`; the PDF media created from the
*Schematic*, *3D* and *Assembly* PDF templates use `1`), `5` on `Multimedia` media with WMV format, `3` on `Multimedia`
media with 3GP2, MP4 and ASF, `2` on `PublishToWeb` media (and occasionally on a `GeneratedFiles` medium).

On a `Publish` (PDF) medium the value is the file-name choice of the medium's settings dialog (*Output Containers »
Change*); every other control of that dialog maps to another key of the table:

| `PublishMethod<j>` | Dialog choice (file-name element of the path) | Related keys |
|---|---|---|
| `0` | *Collate outputs into a single file*: one PDF named `OutputFileName<j>` | `OutputFilePath<j>` ends in the file name |
| `1` | *Separate file for each output*, named after the output (`UseOutputNameForMulti<j>=1`) or after a custom name (`UseOutputNameForMulti<j>=0`, the name in `OutputFileNameMulti<j>`) | `OutputFilePath<j>` and `RelativeOutputPath<j>` hold the folder only |

Choosing the custom name keeps `PublishMethod<j>=1`, sets `UseOutputNameForMulti<j>=0` and `OutputFileNameMulti<j>` to
the name, and removes the file name from `OutputFilePath<j>`. A new job's default PDF medium has `PublishMethod<j>=0`, its
default *Video* medium `5`. The meaning of `2`, `3` and `5` on the other media types is not specified (§12). Altium
Designer keeps the value of a `Publish` medium as read, also a value outside the known set (e.g. `7`); the value is
not re-derived from the medium on load. A few files of an early release have the keys without a suffix
(`OutputFilePath`, `OpenOutput`, `ZoomLevel`, …) and `ExcludedParamCount` / `ExcludedParam<n>`: a single-medium layout.

Where `[PublishSettings]` has no block for a medium, Altium Designer uses defaults (§10.2): `Printer` media never have
one.

### 6.7 `[GeneratedFilesSettings]`

| Key | Value |
|---|---|
| `RelativeOutputPath<j>` | the output folder or file path of medium j (mostly absolute, as `OutputFilePath<j>`) |
| `OpenOutputs<j>` | `0` / `1`: open the outputs after generating |
| `AddToProject<j>` | `0` / `1`: add the generated files to the project as generated documents (`PRJPCB-FORMAT.md` §6.4); only `GeneratedFiles` media |
| `TimestampFolder<j>` | `0` / `1`: put the files in a time-stamped sub-folder |
| `UseOutputName<j>` | `0` / `1`: name sub-folders after the output names |
| `SeparateFolderForEachOutput<j>` | `1`; older releases only |
| `OpenODBOutput<j>`, `OpenGerberOutput<j>`, `OpenNCDrillOutput<j>`, `OpenIPCOutput<j>`, `EnableReload<j>` | `0` / `1`: open the generated ODB++, Gerber, NC drill, IPC-D-356 files in the CAM editor, and keep reloading |

The block of medium j has `RelativeOutputPath<j>` and `OpenOutputs<j>` first; the next keys only for
`GeneratedFiles` media. `Printer` media have no block.

### 6.8 `[CAMtasticOutputs]`

`OpenODBOutput`, `OpenGerberOutput`, `OpenNCDrillOutput`, `OpenIPCOutput`, `EnableReload` (all `True` / `False`,
unsuffixed): the older, job-wide form of the five CAM-editor keys of §6.7.

---

## 7. Output generators

### 7.1 Catalogue

`OutputType<k>` names the generator. Appendix A.1 lists the known tokens with their option record kinds. Groups by
`OutputCategory<k>`:

| Category | Generators (`OutputType`) |
|---|---|
| `Documentation` | `Schematic Print`, `PCB Print`, `PCB 3D Print`, `PDF3D`, `PDF3D MBA`, `PCBDrawing` (Draftsman), `PCB 3D Video`, `Composite`, `Wave Print`, `SimView Print`, `Board Information` |
| `Fabrication` | `Gerber`, `Gerber X2`, `NC Drill`, `ODB`, `IPC2581`, `Drill`, `Mask`, `Plane`, `Final`, `CompositeDrill`, `Board Stack Report`, `Test Points` |
| `Assembly` | `Assembly`, `Pick Place`, `Test Points For Assembly` |
| `Report` | `BOM_PartType`, `SimpleBOM`, `ComponentCrossReference`, `ReportHierarchy`, `SinglePinNetReporter`, `BoasTools`, `Export Comments` |
| `Export` | `ExportSTEP`, `ExportPARASOLID`, `ExportVRML`, `ExportIDF`, `AutoCAD dwg/dxf PCB`, `Save As/Export PCB`, `P-CAD ASCII`, `HyperLynx`, `P-CAD V16 Schematic Design` |
| `Validation` | `Design Rules Check`, `Electrical Rules Check`, `Differences Report`, `Footprint Comparison Report`, `BOM_Violations`, `Component states check` |
| `Netlist` | `ProtelNetlist`, `Protel2Netlist`, `Pcad`, `PCADNetlist`, `MultiWire`, `XSpiceNetlist`, `EDIF`, `WireListNetlist`, `OrCadPCB2Netlist`, `CadnetixNetlist`, … (without a category: `VHDL`, `Verilog`, `PLDNetList`, `SIMetrixNetlist`, `SIMPLISNetlist`, `Logic Analyser Print`, `OpenBus Print`) |
| `PostProcess` | `Copy Files` |

The category is shown in the editor's grouping; the same generator is always in the same category in a given file, but
a generator can have no category in older files. The name `OutputName<k>` is free; several outputs may have the
same type (a job commonly has several `PCB Print`, `PCB 3D Print` or `PCBDrawing` outputs).

### 7.2 Fabrication and PCB outputs

#### 7.2.1 Gerber, Gerber X2, ODB++, IPC-2581, NC drill

`Gerber`, `Gerber X2`, `NC Drill`, `ODB`, `IPC2581`. Each has one record (`GerberView`, `GerberX2View`, `DrillView`,
`ODBView`, `IPC2581View`); the keys are in Appendix C.

* Units and number format: `GerberUnit` / `Units` (`Imperial`/`Metric`), `NumberOfDecimals` (2…6), `NumberOfUnits`
  (drill: 2 or 4, integer digits), `LeadingAndTrailingZeroesMode` / `ZeroesMode` (`SuppressLeadingZeroes`,
  `SuppressTrailingZeroes`, `KeepLeadingAndTrailingZeroes`), `OriginPosition` (`Relative` / `Absolute`).
* Film: `FilmXSize`, `FilmYSize`, `FilmBorderSize` (internal units, §4.2), `CentrePlots`, `Panelize`, `MaxApertureSize`,
  `PlusApertureTolerance` / `MinusApertureTolerance` (usual values 39, 40, 50; unit not specified, §4.2).
* Layers to plot: `Plot.Set`, `PlotX2.Set`, `Mirror.Set`, `AddToAllPlots.Set`, `AddToAllLayerClasses.Set`,
  `LayerClassesPlot.Set`, `LayerClassesMirror.Set` and the drill-pair keys `PlotDrillDrawingLayerPair<i>_…`,
  `PlotDrillGuideLayerPair<i>_…`, `UncheckPlot…` (the pairs not plotted), `UserLayerName.Layer<i>` /
  `UserLayerName.Caption<i>` / `UserLayerName.Count` (user file names per layer). The ODB++ record lists every layer as
  a boolean `Plot<Layer>Plot` (`PlotTopLayerPlot`… `PlotMechanical16Plot`, `PlotMidLayer1Plot`…, `PlotInternalPlane1Plot`…).

A *serialised layer set* (`….Set`) is a comma-separated list: `SerializeLayerHash.Version~2`, `ClassName~<class>`, then
`<layer id>~<state>` pairs. `<class>` is `TLayerToBoolean` (the set lists the layers whose value is 1) or
`TPlotLayerStateArray` (the same, newer releases); the layer id is the decimal V7 id (§4.3) and the state is always `1`.
An empty set is `SerializeLayerHash.Version~2,ClassName~TLayerToBoolean` without pairs (the value of
`LayerClassesPlot.Set` is a list of quoted layer-class names such as `"Signal Layers","Electrical Layers"` instead). A
writer MUST list each layer once.

NC drill and Gerber options also appear inside other outputs (`Design Rules Check`, `BOM_PartType`, `Test Points`
carry stray `DrillView`/`GerberView` records, §12).

#### 7.2.2 Prints: PCB Print, Assembly, Composite, Drill, Final, Mask, Plane, CompositeDrill

These eight types share one structure (the "PCB print" family). They differ in their default names and layer content
only. Records, in order:

1. one `PcbPrintView` (`DesignatorDisplayMode` `Physical`/`Logical`, `PrintArea` `DesignExtent`/`SpecificArea`, the area
   corners in internal units);
2. one or more groups of a `PcbPrintOut` (one print sheet: `Name` such as `Multilayer Composite Print`, `Index`,
   `Mirror`, component inclusion flags, `ShowHoles`, `SubstituteFonts`, `IncludeViewports`, `PadNumberFontSize`, …)
   followed by its `PcbPrintLayer` records;
3. a `PcbPrintLayer` per layer of the sheet: `Layer` (token), `DLayer1` / `DLayer2` (the drill layer pair), `PrintOutIndex`
   (the sheet's `Index`), and one of `Full` / `Hidden` / `Draft` for each primitive class, split into the two groups `C…`
   (component-owned) and `F…` (free): `CArc`, `CFill`, `CPad`, `CRegion`, `CText`, `CTrack`, `CVia`, `FArc`, …,
   `Comment`, `Coordinate`, `Designator`, `Dimension`, `Polygon`; `DrillType`, `DDSymbolKind`, `DDSymbolSize`,
   `DDSymbolSortKind` for drill-drawing layers; `LayerSet` / `IteratedLayer` for layer-set rows (`Signal Layers`,
   `All Layers`).
4. `PcbPrintPreferences<k>` after the records: a property list with `SubsititueFont_Default` / `_Serif` /
   `_SansSerif` (sic), `PrintKeepOuts`, `NetColorOverride`, `PrintPositivePlaneLayers`, `Gray Level For <Layer>` and
   `Color For <Layer>` for every layer (colours: §4.3), then `Mechanical<n>` (visible `True`/`False`) and the per-layer
   groups `V<i>_G<m>.Name` / `.Value` (grey levels by layer name), `V<i>_C<m>.Name` / `.Value` (colours by layer name),
   `V<i>_M<m>.Name` / `.Value` (mechanical layer visibility). It is often empty.

`PCB 3D Print` has one record `Pcb3DPrintView` (resolution `ResX`/`ResY` in dpi, camera: `ViewX`/`ViewY`, `LookAtX…Z`,
quaternion `QuatX…W`, `Zoom`, `UpX…Z`, `FOV`, `ViewFromTop`, `CustomCamera`, `ViewConfig` (a serialised 3D view
configuration), `ImageOutputType`, `ScreenWidth`/`ScreenHeight`). `PCB 3D Video` has `Pcb3DVideoRenderer`.

#### 7.2.3 Pick and place, test points, board stack, STEP, 3D PDF, others

`Pick Place` (`PickPlaceView`: `Units`, `GenerateCSVFormat`, `GenerateTextFormat`, `Separator`, `Filter`, `FilterActive`,
`IncludeVariations`, `ExcludeFilterParam`, and the column list `Column#<n>`, §7.3.4); `Test Points` and
`Test Points For Assembly` (`TestPointView`); `Board Stack Report` (`LayerStackReportView`: `Units`, `Column<n>Name`,
`Column<n>Title`, `Column<n>Visible`); `ExportSTEP`, `ExportPARASOLID`, `ExportVRML` (all `ExportSTEPView`); `PDF3D` and
`PDF3D MBA` (`ExportPDF3DSetting`: `Version=110`, `Format`, `Flags`, `Scheme`, view colours and lights
`ViewColorR<i>/G/B`, `ViewLignt<i>` (sic)); `ExportIDF` (`ExportIDF`); `AutoCAD dwg/dxf PCB` (`ExportDXFView`); `Save As/Export
PCB`, `P-CAD ASCII`, `HyperLynx`, `P-CAD V16 Schematic Design` (`UniExporterView`); `Copy Files` (`NonNativeFiles`: `File<n>`
patterns with tokens `[Project]`, `[Project Dir]`, `Count`, `KeepStructure<n>`). Keys: Appendix C.

`PCBDrawing` (Draftsman) has **no** option record: the output is entirely defined by the Draftsman document named in
`OutputDocumentPath<k>` (a `.PCBDwf`, or a `.DwfDot` template; §8.1). Variant and format options are those of the
drawing document.

### 7.3 Schematic, report and netlist outputs

#### 7.3.1 Schematic Print and ERC

`Schematic Print` has one `SchPrintView` record (show/hide flags `ShowNoERC`, `ShowParamSet`, `ShowProbe`,
`ShowBlanket`, `ShowNote`, `ShowNoteCollapsed`, `ShowOpenEnds`; expansion flags `ExpandDesignator`, `ExpandNetLabel`,
`ExpandPort`, `ExpandSheetNum`, `ExpandDocNum`; `PrintArea` with `PrintAreaRect.X1…Y2`; `NoERCSymbolsToShow`, a list
of quoted symbol names) and a `PageOptions<k>`. `Electrical Rules Check` has `ERCReportView`: `ERCType<n>` (the report
level per violation kind, 0…3), `ERCConnectionMatrixL<n>` (the connection matrix, one string per row, letters
`N`, `W`, `E`, `F`; the same encoding as the project file's `[ERC Connection Matrix]`, `PRJPCB-FORMAT.md` §6.14),
column order, sort and visibility keys (`ERCClassColumnOrder`, …), `ERCReportGrouping`. `Design Rules Check` has no
single record kind: its items are the DRC option keys (`Record=none`), plus `DrillView`, `SchPrintView`, `GerberView`
and `SinglePinNetsView` records (§12). `Differences Report` has `DiffReportView` with `DifferenceLevel<n>` (the
difference levels of the project, `PRJPCB-FORMAT.md` §6.10).

#### 7.3.2 Netlists and other reports

`ProtelNetlist`, `Protel2Netlist`, `Pcad` (`ProtelNetlistView`), `MultiWire`, `EDIF`, `XSpiceNetlist`
(`AdvSimNetlistView`: the simulation set-up keys `DC_…`, `ParamSweep_…`, `PZ_Node<n>`), `WireListNetlist`, `VHDL`,
`Verilog`, `ReportHierarchy`, `SimpleBOM` (`SimpleBOMView`), `SinglePinNetReporter` (`SinglePinNetsView`),
`SimView Print` / `Wave Print`, `Footprint Comparison Report` (`TUpdateFromPCBLibrariesSettings`), `Export Comments`,
`Component states check`, `ComponentCrossReference` (BOM-style named items only). Keys: Appendix C.

#### 7.3.3 Bill of materials (`BOM_PartType`)

`BOM_PartType` has no single `OutputConfigurationParameter`: its configuration is the set of named items of §6.5, in
this order when present:

| `Configuration<k>_Name<j>` | Item |
|---|---|
| `ColumnNameFormat` | `CaptionAsName` (the column header is the caption) |
| `Filter` | hexadecimal text of a serialised filter (`545046300E5446696C74657257726170706572…`, starting with the ASCII bytes `TPF0`); `…0A04000000000000000000` is the "no filter" form |
| `General` | property list (no `Record`): `OpenExported`, `AddToProject`, `ForceFit`, `NotFitted`, `Database`, `DatabasePriority`, `IncludePCBData`, `IncludeVaultData`, `IncludeAlternatives`, `ShowExportOptions`, `TemplateFilename`, `BatchMode`, `FormWidth`, `FormHeight`, `SupplierProdQty`, `SupplierAutoQty`, `SupplierUseCachedPricing`, `SupplierCurrency` (+ `ViewType`, `IncludeCloudData`, `IncludeDocumentData`, `UseDirectApi`, `SolutionsPerItem`, `SuppliersPerSolution`, `BomSetName`, `TemplateVaultGuid`, `TemplateRevisionGuid`, `TemplateItemGuid`, … in newer releases) |
| `GroupOrder` | property list `<column>=True` of the grouped columns (e.g. `Description=True`) |
| `SortOrder` | property list `<column>=Up\|Down` |
| `VisibleOrder`, `VisibleOrder_Flat`, `VisibleOrder_Base`, `VisibleOrder_Consolidated` | property list `<column>=<width>`: the visible columns in display order, with the pixel width (`Designator=120\|Comment=116\|…`); the `_Flat`, `_Base` and `_Consolidated` variants are the lists of the other BOM views (`ViewType` 0/1/2) |
| `FilterString`, `FilterString_Base`, `FilterString_Flat` | the filter as text (`Not ([<Parameter>] = '<value>')`) |
| `PCBDocument`, `PCBDocument<n>`, `PcbDocumentFileName` | `FileName=<PcbDoc>` property list: the PCB documents bound to the BOM (§8.1) |
| `ForceUpdateSettings` | `False` |

NOTE: The `Filter` value is probably a serialised stream of one `TFilterWrapper` object with the properties
`Filter.Active` and `Filter.Criteria`; its structure is not specified (§12).

Column names in `GroupOrder`, `SortOrder` and `VisibleOrder*` are the column names of the BOM (built-in: `Designator`,
`Comment`, `Footprint`, `LibRef`, `Quantity`, `Description`, `Value`; supplier columns `Supplier <i>`,
`Supplier Part Number <i>`, `Manufacturer <i>`, `Manufacturer Part Number <i>`, `Supplier Unit Price <i>`,
`Supplier Subtotal <i>`; and any component parameter name): the set is open, and names may contain spaces and special
characters such as `-`, `(`, `)` and `@`.

`OutputDocumentPath<k>` of a BOM is `[ActiveBOM Document]`, a `.PcbDoc` or empty (§8.2). When the project lists a
`.BomDoc`, the BOM output applies the layout settings stored in it (`BOMDOC-FORMAT.md` §9.4).

#### 7.3.4 Column lists (Pick Place)

`Column#<n>` (n = 1…) = `Name:<column>,Fixed:True|False,Metric:True|False,Visible:True|False,Sort:None|Ascending|Descending,Position:<i>`
(plus `Width` in some releases): the columns of the pick-and-place table (`Designator`, `Comment`, `Layer`, `Footprint`,
`Center-X`, `Center-Y`, `Rotation`, …, `Ref-X`, `Ref-Y`, `Pad-X`, `Pad-Y`, `Variation`, then component parameters with
`Fixed:False`). The first 16 are fixed columns, the rest are the component parameters (there may be more than 100).

### 7.4 Page options

`PageOptions<k>` (`Record=PageOptions`) is written for the print-type outputs (`Schematic Print`, `PCB Print` family,
`PCB 3D Print`, `PCBDrawing`, `Wave Print`, … and some others): `CenterHorizontal`, `CenterVertical`, `PrintScale`,
`XCorrection`, `YCorrection`, `PrintKind`, `BorderSize`, `LeftOffset`, `BottomOffset`, `Orientation`, `PaperLength`,
`PaperWidth`, `Scale`, `PaperSource`, `PrintQuality`, `MediaType`, `DitherType`, `PrintScaleMode`, `PaperKind`
(`Letter`, `A4`, …), `PaperIndex`. The meanings of the keys not described below are not specified beyond their names.

* `PrintScaleMode` is the *Scale Mode* of the Page Setup dialog: 0 = *Scaled Print* (`PrintScale` is the user's scale),
  1 = *Fit Document On Page* (`PrintScale` holds the computed fit factor, e.g. `0.73`, `1.04`, `2.68` as well as
  `1.00`). Value 2 (fit page width) is defined but not written.
* `PrintKind` takes the values 0, 1 and 2. NOTE: It is probably the *Color Set* of the Page Setup dialog: 0 = full
  colour, 1 = grey scale, 2 = monochrome.
* `Orientation` takes the values 1 and 2. NOTE: These are probably the Windows `DEVMODE` values, 1 = portrait,
  2 = landscape.

### 7.5 Options common to all outputs

* `OutputType<k>`, `OutputName<k>`, `OutputCategory<k>`, `OutputDocumentPath<k>`, `OutputVariantName<k>`, `OutputEnabled<k>`,
  the medium columns and `OutputDefault<k>` (§6.4) are present for every output.
* An output of a type the reader does not know MUST be kept with all its keys; a reader that edits the job MUST preserve
  every `Configuration<k>_…` pair (§11).

---

## 8. Data-source bindings and variants

### 8.1 Document paths

`OutputDocumentPath<k>` selects the document an output reads. It is empty (the most common case), a **file name relative
to the project folder** (`<name>.PcbDoc`, `<folder>\<name>.PCBDwf`), or a token (§8.2). NOTE: An empty path probably
means "the document that is focused or chosen when generating", for PCB outputs the project's primary or focused PCB.
The file types by output family: `*.PcbDoc` for the fabrication, assembly and 3D outputs; `*.SchDoc` for schematic
outputs (most schematic outputs use `[Project Physical Documents]` or are empty); `*.PCBDwf` and `*.DwfDot` for
`PCBDrawing`; `*.BomDoc` for `BOM_Violations`; `*.MbaDoc` for `PDF3D MBA`.

Inside the option records, `DocumentPath=<path>` records the document that was configured (an *absolute* path as the
author's machine had it, e.g. `<abs path>\<name>.PcbDoc`). It is informational for readers: the output reads
`OutputDocumentPath<k>`. Whether Altium Designer resolves the item's path is not specified. A writer SHOULD omit
`DocumentPath` from the items it writes (many items have none).

Other path-valued settings that name files: `TemplateFilename` (the BOM spreadsheet template, absolute or relative or
empty), `File<n>` of `Copy Files` (with tokens of §8.2), `PlotBoardProfileFileName`,
`UserLayerName.Caption<i>`, `UncheckPlot…FileName` (output file names of Gerber layers).

### 8.2 Tokens in paths

| Token | Where | Meaning |
|---|---|---|
| `[Project Physical Documents]` | `OutputDocumentPath` | all physical documents of the project (all sheets) |
| `[ActiveBOM Document]` | `OutputDocumentPath` of a BOM | the project's ActiveBOM document: the `<name>.BomDoc` the project lists (`BOMDOC-FORMAT.md` §9.4) |
| `[Project]` | `OutputDocumentPath`, `File<n>` | the whole project |
| `[Project Dir]` | `File<n>` of `Copy Files` | the project folder |
| `[Media Name]`, `[Media Type]` | `OutputPathMedia<j>` | the medium's name / type as a folder name |
| `[Output Type]`, `[Output Name]`, `[Output Custom]` | `OutputPathOutputer<j>` | the output's type token / name / the custom value `OutputPathOutputerValue<j>` as a folder name |
| `[OutputPath]`, `[ProjectName]` | the project's `[Release]` section | see `PRJPCB-FORMAT.md` §6.20, `[Release]` |

### 8.3 Variants

`VariantName` (group) and `OutputVariantName<k>` (per output) name a project variant by its description
(`PRJPCB-FORMAT.md` §6.12: `Description` of `[ProjectVariant<n>]`). `[No Variations]` means the base design; an empty
`OutputVariantName<k>` means "use the group's `VariantName`". The variant name is **not** validated against the
project: names that do not exist in the project occur, and Altium Designer keeps an unknown `VariantName`.

`VariantScope` (group) is the job editor's *Variant Choice*:

| Value | Editor option |
|---|---|
| `0` | *Choose a different variant for each output* (a *Variant* column appears; `OutputVariantName<k>` is used) |
| `1` | *Choose a single variant for the whole outputjob file* (`VariantName` is used) |
| `2` | the variant comes from the project configuration named by `CurrentConfigurationName` |

Altium Designer writes `VariantScope=2` back as `1` when the project has no such configuration.

`CurrentConfigurationName` names a project *configuration* by its `Name` (`PRJPCB-FORMAT.md` §6.7): `Sources` (new
projects) or `Default Configuration` (older ones), `Assembly`, `Fabrication`, or a name chosen by the user.

### 8.4 Special strings and expressions

File-name and path keys of §6.6 hold either literal text or an expression that begins with `=` and is evaluated by Altium
Designer when generating: `=ProjectName`, `=VariantName`, `=CurrentDate`, `=ProjectRevision`, `=OutputName`,
`=ProjectName+'-'+VariantName+'-'+<Parameter>+'_3D'`, `='Assembly\'+ProjectName+…`. Identifiers are project parameters
and the built-in special strings of Altium Designer (`PRJPCB-FORMAT.md` §6.11); `+` concatenates, `'…'` is a literal.
The evaluated result is stored next to it in the `…Value` keys (§6.6). A reader that does not evaluate expressions MUST
treat the key as opaque.

---

## 9. Companion information

### 9.1 Project

An output job is listed in the project as `[Document<n>] DocumentPath=<name>.OutJob` and is shown under *Settings → Output
Job Files* (`PRJPCB-FORMAT.md` §6.3, §9.1). Several jobs per project are normal. The job's `[OutputGroup1] Name` is its file
name (`<name>.OutJob`); a renamed file does not update it, so `Name` may differ from the file name.

### 9.2 Generated files

Generated files go to a folder named by `OutputBasePath<j>` and the path parts of §6.6; by default
`Project Outputs for <ProjectName>\<Medium>\<Output type>\…`. With `AddToProject<j>=1` the generated files are listed in the
project as `[GeneratedDocument<n>]` (`PRJPCB-FORMAT.md` §6.4). The generated files' own formats (Gerber RS-274X, NC
drill, ODB++, IPC-2581, PDF, STEP) are standards or documented elsewhere and are not part of this specification.

### 9.3 Release

`ReleaseManaged<j>=1` puts the medium's output under the project's `[Release]` target folder when the project is released
(`PRJPCB-FORMAT.md` §6.20, `[Release]`). `IncludedInRelease` (group) occurs only in files of the oldest layout (no vault
fields, no `VariantName`); its meaning is not specified. NOTE: It probably selects whether the job is part of the
release; in current releases the jobs used by a release are assigned in the project, as the `OutputJobFileName<k>`
keys of a `[Configuration<n>]` section (`PRJPCB-FORMAT.md` §6.7), not in the job. A writer SHOULD omit it.

---

## 10. Writer checklist

### 10.1 Minimum content

A writer MUST write at least the following for a job with one medium and one output:

```
[OutputJobFile]
Version=1.0

[OutputGroup1]
Name=<file name>
TargetOutputMedium=<name of a medium>
VariantName=[No Variations]
VariantScope=1
OutputMedium1=<name>
OutputMedium1_Type=<Printer|Publish|GeneratedFiles|Multimedia|PublishToWeb>
OutputType1=<generator token>
OutputName1=<display name>
OutputEnabled1=1
OutputEnabled1_OutputMedium1=1
```

followed by `[PublishSettings]` and `[GeneratedFilesSettings]` blocks for the media that need them (§6.6, §6.7).

### 10.2 Rules

1. Write `[OutputJobFile]` first and `Version=1.0` (§1.4).
2. Write exactly one `[OutputGroup1]`.
3. Number outputs, media and records from 1 without gaps (§3). Write `OutputEnabled<k>_OutputMedium<j>` for every
   pair (k, j) (§6.4).
4. Give every medium name once (§6.3); `TargetOutputMedium` MUST be one of them.
5. Write `[PublishSettings]` blocks only for media of kind `Publish`, `Multimedia`, `PublishToWeb`, `GeneratedFiles`
   and `[GeneratedFilesSettings]` blocks for `Publish`, `Multimedia`, `GeneratedFiles`; never for `Printer`.
6. Keep boolean spellings by key family (§4.1) and write each property list name once (§4.4).
7. Write CRLF line ends, UTF-8 (BOM if non-ASCII, §2.2), a blank line after each section.
8. When editing an existing job keep every key you do not understand, in its order (§11).

### 10.3 How Altium Designer loads and re-saves a job

* Any content loads: a 0-byte file and a header-only file open as a new default job and are saved as one: `Name=Job
  Group`, `TargetPrinter` = the machine's default printer, four media (`Print Job` Printer, `PDF` Publish, `Folder Structure`
  GeneratedFiles, `Video` Multimedia) and `[PublishSettings]` blocks for media 2, 3, 4 and `[GeneratedFilesSettings]`
  blocks for 2 and 3 (the 0-byte file also gets `TargetOutputMedium=Print Job` and `VariantScope=1`; the header-only file
  `TargetOutputMedium=` empty, `VariantScope=0` and an empty `[PublishSettings]`).
* `[OutputJobFile] Version` other than `1.0` (e.g. `1.1` or `2.0`) and a missing `[OutputJobFile]` section make Altium
  Designer ignore `[OutputGroup1]` and the settings sections and use the default job; unknown sections are kept.
* White space and case: `Key = Value` is read; section names are matched case-insensitively (`[outputgroup1]` is read
  and written as `[OutputGroup1]`).
* An unknown section (e.g. `[ZZ Custom]`) is kept with its keys; an unknown key inside `[OutputGroup1]` is dropped.
* A group containing an unknown `OutputType` is discarded as a whole and replaced by the default job.
* Missing parts are completed on save: a missing `[PublishSettings]` block for a Multimedia medium is added with defaults
  (352 x 288, 25 fps, `PublishMethod` 5); a group written without the enabling matrix and category gets
  `OutputCategory` and a matrix with the output placed in the folder-structure medium (position 1) and `OutputEnabled<k>=0`;
  no `Configuration` items are written for an output that had none (defaults are not materialised).
* Reading stops at the first missing number: with outputs 1, 3, 4, 5 only output 1 is kept; a medium with an unknown
  `_Type` is dropped with its matrix column; duplicate medium names corrupt the matrix; a second `[OutputGroup1]` is
  ignored; `OutputType` is matched case-insensitively and rewritten in canonical case.
* Property lists and records are kept verbatim: a repeated name is written twice with its two values, an unknown name
  and an unknown `Record` kind are kept; a missing `Configuration` of an output is not defaulted; a missing
  `[PublishSettings]` section is recreated with defaults (written after the group).
* Matrix order numbers: two outputs with the same number in one medium are renumbered to distinct numbers. A missing
  matrix is rebuilt from the output types.
* `TargetOutputMedium` naming a missing medium is kept, but `TargetPrinter` is reset to the default printer (also with
  an empty `TargetOutputMedium`). `Name` is not tied to the file name. An unknown `VariantName` is kept, but
  `VariantScope=2` is written back as 1 when the project has no such configuration (§8.3). A missing document in
  `OutputDocumentPath` is kept.
* A job that is loaded and saved unchanged keeps its `[OutputGroup1]` keys and values exactly.
* Every save writes CRLF (§2.3) and keeps the BOM state (§2.2).

---

## 11. Reader checklist

1. Strip an optional BOM; the text MUST start with `[OutputJobFile]`; reject Git LFS pointers (`version https://git-lfs…`)
   and zero-length files (§2.1).
2. Accept CR LF, LF and mixed line ends; accept lines of any length.
3. Parse sections by name, not by position (§5.2); keys by exact name; split values at the first `=`.
4. Read media from `OutputMedium<j>` / `_Type` and outputs from `OutputType<k>` until the first missing number; read
   `OutputEnabled<k>_OutputMedium<j>` as 0 when absent.
5. Parse items as property lists (§4.4); tolerate a leading empty element, repeated names (take the last), truncated
   first names, and values with `=`.
6. Treat unknown output types, unknown `Record` kinds and unknown keys as opaque and keep them.
7. Resolve `OutputDocumentPath<k>` relative to the **project** folder (§8.1), tokens per §8.2. Do not resolve
   `DocumentPath` items.
8. Do not evaluate `=Expression` values (§8.4) unless you implement the project's special strings.

---

## 12. Unresolved aspects

The following aspects are not determined by this specification.

| Topic | What is undetermined | Section |
|---|---|---|
| `PublishMethod<j>` on other media | The meaning of the values `2`, `3` and `5` on `PublishToWeb`, `Multimedia` and `GeneratedFiles` media. | §6.6 |
| `OutputDefault<k>` | The meaning of the key (written as 0; a 1 is kept on save). | §6.4 |
| `IncludedInRelease` | The meaning of this key of the oldest layout. | §9.3 |
| Generation order | Whether the non-zero matrix values set the order in which a medium's outputs are generated. | §6.4 |
| Repeated names | Which of two repeated names in a property list Altium Designer uses (both are kept on save). | §4.4 |
| Stray and truncated records | `BOM_PartType` and `Design Rules Check` outputs carry `OutputConfigurationParameter` records of other kinds (`BOMPrintView`, `GerberView`, `DrillView`, `TestPointView`, `SchPrintView`, `SinglePinNetsView`), and some items begin with a truncated pair (e.g. `Configuration14_Item5=iew\|ShowNoERC=…`, the cut `Record=SchPrintView`). Altium Designer writes them (shared settings storage); their function is not specified. | §6.5, §7.2.1, §7.3.1 |
| Option key semantics | The meaning of most option keys beyond their names (Appendix C lists keys and values only); the option records of rare outputs (`BoasTools`, `PLDNetList`, …). | §7, Appendix C |
| Draftsman outputs | How `PCBDrawing` outputs are parameterised: they have no option record. | §7.2.3 |
| Serialised values | The structure of the serialised BOM filter (`TPF0…`) and of the serialised 3D view configuration (`ViewConfig`). | §7.2.2, §7.3.3 |
| Units and enumerations | The unit of `PlusApertureTolerance` / `MinusApertureTolerance`; the meaning of `PrintKind`, `Orientation`, `PrintJobKind` and `PrintWhat`. | §4.2, §6.2, §7.4 |
| Empty document path | Which document an output with an empty `OutputDocumentPath<k>` reads. | §8.1 |
| Generation behaviour | What Altium Designer does on *generation* when document paths do not exist or media are missing. | §8.1, §10.3 |

---

## Appendix A. Enumerations

### A.1 `OutputType` tokens

Token, `OutputCategory`, option record kinds:

| Token | Category | Record kinds |
|---|---|---|
| `BOM_PartType` | Report | `BOMPrintView`, `GerberView`, `DrillView`, `TestPointView` |
| `Schematic Print` | Documentation | `SchPrintView`, `PcbPrintView` |
| `PCB Print` | Documentation | `PcbPrintLayer`, `PcbPrintOut`, `PcbPrintView` |
| `Gerber` | Fabrication | `GerberView` |
| `PCB 3D Print` | Documentation | `Pcb3DPrintView` |
| `NC Drill` | Fabrication | `DrillView` |
| `Assembly` | Assembly | `PcbPrintLayer`, `PcbPrintOut`, `PcbPrintView` |
| `Pick Place` | Assembly | `PickPlaceView` |
| `ExportSTEP` | Export | `ExportSTEPView` |
| `PDF3D` | Documentation | `ExportPDF3DSetting` |
| `ODB` | Fabrication | `ODBView` |
| `PCBDrawing` | Documentation | (none) |
| `Design Rules Check` | Validation | `DrillView`, `SchPrintView`, `GerberView`, `SinglePinNetsView` |
| `Board Stack Report` | Fabrication | `LayerStackReportView` |
| `Composite` | Documentation | `PcbPrintLayer`, `PcbPrintOut`, `PcbPrintView` |
| `Drill` | Fabrication | `PcbPrintLayer`, `PcbPrintOut`, `PcbPrintView` |
| `Electrical Rules Check` | Validation | `ERCReportView` |
| `Final` | Fabrication | `PcbPrintLayer`, `PcbPrintOut`, `PcbPrintView` |
| `Test Points` | Fabrication | `TestPointView` |
| `Gerber X2` | Fabrication | `GerberX2View` |
| `Test Points For Assembly` | Assembly | `TestPointView` |
| `IPC2581` | Fabrication | `IPC2581View` |
| `AutoCAD dwg/dxf PCB` | Export | `ExportDXFView` |
| `SinglePinNetReporter` | Report | `SinglePinNetsView` |
| `Mask` | Fabrication | `PcbPrintLayer`, `PcbPrintOut`, `PcbPrintView` |
| `CompositeDrill` | Fabrication | `PcbPrintLayer`, `PcbPrintOut`, `PcbPrintView` |
| `ReportHierarchy` | Report | `ReportHierarchyView` |
| `ComponentCrossReference` | Report | (none) |
| `Differences Report` | Validation | `DiffReportView` |
| `ExportIDF` | Export | `ExportIDF` |
| `SimpleBOM` | Report | `SimpleBOMView` |
| `Plane` | Fabrication | `PcbPrintLayer`, `PcbPrintOut`, `PcbPrintView` |
| `Footprint Comparison Report` | Validation | `TUpdateFromPCBLibrariesSettings` |
| `Save As/Export PCB` | Export | `UniExporterView` |
| `PCB 3D Video` | Documentation | `Pcb3DVideoRenderer` |
| `ExportPARASOLID` | Export | `ExportSTEPView` |
| `Wave Print` | Documentation | `WavePrintView` |
| `Copy Files` | PostProcess | `NonNativeFiles` |
| `ProtelNetlist` | Netlist | `ProtelNetlistView` |
| `MultiWire` | Netlist | `MultiWireView` |
| `XSpiceNetlist` | Netlist | `AdvSimNetlistView` |
| `EDIF` | Netlist | `EdifView` |
| `Pcad` | Netlist | `ProtelNetlistView` |
| `SimView Print` | Documentation | `SimViewPrintView` |
| `P-CAD ASCII` | Export | `UniExporterView` |
| `HyperLynx` | Export | `UniExporterView` |
| `VHDL` | (none) | `VHDLView` |
| `WireListNetlist` | Netlist | `DrillView` |
| `OrCadPCB2Netlist` | Netlist | (none) |
| `P-CAD V16 Schematic Design` | Export | `UniExporterView` |
| `Verilog` | (none) | `VerilogView` |
| `Logic Analyser Print` | (none) | (none) |
| `BOM_Violations` | Validation | (none) |
| `PDF3D MBA` | Documentation | `ExportPDF3DSetting` |
| `PCADNetlist` | Netlist | (none) |
| `BoasTools` | Report | `XSpiceNetlistView` |
| `CadnetixNetlist` | Netlist | (none) |
| `SIMetrixNetlist` | (none) | (none) |
| `SIMPLISNetlist` | (none) | (none) |
| `OpenBus Print` | (none) | (none) |
| `Board Information` | Documentation | (none) |
| `Protel2Netlist` | Netlist | (none) |
| `Component states check` | Validation | `ComponentStateSettings` |
| `ExportVRML` | Export | `ExportSTEPView` |
| `PLDNetList` | (none) | (none) |
| `Export Comments` | Report | `ExportCommentsView` |

The output groups of project files also hold the tokens `BOM_ReportManufacturing` and `BOM_ReportCompare`
(`PRJPCB-FORMAT.md` §6.9); they are not known in output jobs.

### A.2 Medium kinds

`Printer`, `Publish`, `GeneratedFiles`, `Multimedia`, `PublishToWeb` (§6.3).

### A.3 Output categories

`Documentation`, `Fabrication`, `Assembly`, `Report`, `Export`, `Validation`, `Netlist`, `PostProcess` (§6.4).

### A.4 Layer tokens in print and plot records

`Layer=<token>`: `TopLayer`, `MidLayer1`…`MidLayer30`, `BottomLayer`, `InternalPlane1`…`InternalPlane16`, `TopOverlay`, `BottomOverlay`,
`TopPaste`, `BottomPaste`, `TopSolder`, `BottomSolder`, `Mechanical1`…`Mechanical<n>` (n up to 32 and beyond), `DrillGuide`, `KeepOutLayer`,
`DrillDrawing`, `MultiLayer`, `ConnectLayer`, `BackGroundLayer`, `DRCErrorLayer`, `HighlightLayer`, `PadHoleLayer`, `ViaHoleLayer`
(the layer tokens of `PcbPrintLayer`). `DLayer1` / `DLayer2` use `TopLayer`, `BottomLayer`, `MidLayer<n>`.

### A.5 Print classes

`Full`, `Hidden`, `Draft` (primitive classes of `PcbPrintLayer`); `Physical`, `Logical` (`DesignatorDisplayMode`);
`DesignExtent`, `SpecificArea` (`PrintArea`); `Regular` (`DrillType`).

### A.6 Zero and unit modes

`LeadingAndTrailingZeroesMode` / `ZeroesMode`: `SuppressLeadingZeroes`, `SuppressTrailingZeroes`, `KeepLeadingAndTrailingZeroes`;
`Units` / `GerberUnit`: `Imperial`, `Metric`; `OriginPosition`: `Absolute`, `Relative`; `OutputFormat` (Gerber):
`Single`, `Different`.

### A.7 PDF settings

`PDFVersion`: `Default`, `1.4`, `1.7`; `PDFACompliance`: `Disabled`, `PDF/A-1a`, `PDF/A-3a`.

---

## Appendix B. Glossary

* **Output job (OutJob)**: the file; one output group with its outputs and media.
* **Output (outputer, generator)**: one entry of the job producing a kind of result (Gerber files, a BOM, …).
* **Medium**: a container for results (PDF, folder structure, printer, video, web).
* **Record**: the `Record=` kind of a property list (an option group of one generator).
* **Variant**: a set of changes to the base design (`PRJPCB-FORMAT.md` Appendix B).
* **Draftsman**: Altium's drawing document (`.PCBDwf`), referenced by `PCBDrawing` outputs.

## Appendix C. Option records of the output generators

Per output type: the option records (`Record=` kind, or the named item of §6.5), their keys, and their known values (a value list where the values form a small set, otherwise the range or an example). `<path>` stands for an absolute `DocumentPath` (§8.1); `(empty)` is an empty value and ` ` a value of one space; `<value>` stands for an element of the property list that has no name. The key lists are not a complete list of the keys Altium Designer knows; rare keys are listed only as part of their record. The meanings are in §7 where known.

### BOM_PartType

`General`

| Key | Values |
|---|---|
| `OpenExported` | `False`, `True` |
| `ForceFit` | `False`, `True` |
| `BatchMode` | `5`, `0`, `2`, `1`, `6`, `3` |
| `FormWidth` | integer, `875` … `3108` (e.g. `1200`) |
| `FormHeight` | integer, `630` … `2356` (e.g. `710`) |
| `AddToProject` | `False`, `True` |
| `Database` | `False`, `True` |
| `ShowExportOptions` | `True` |
| `SupplierProdQty` | integer, `1` … `5000` (e.g. `1`) |
| `SupplierAutoQty` | `False`, `True` |
| `TemplateFilename` | text (may be empty) |
| `SupplierUseCachedPricing` | `False`, `True` |
| `SupplierCurrency` | a currency code (e.g. `USD`) or `<none>` |
| `NotFitted` | `False`, `True` |
| `IncludeVaultData` | `False`, `True` |
| `DatabasePriority` | `False` |
| `IncludeAlternatives` | `False`, `True` |
| `ViewType` | `0`, `1`, `2` |
| `ReportBOMViolationsInMessages` | `False`, `True` |
| `IncludePcbData` | `False`, `True` |
| `IncludeCloudData` | `False`, `True` |
| `IncludeDocumentData` | `True`, `False` |
| `TemplateVaultGuid` | GUID (e.g. `00000000-0000-0000-0000-000000000000`) or empty |
| `TemplateRevisionGuid` | GUID or empty |
| `SolutionsPerItem` | `1`, `0`, `5` |
| `SuppliersPerSolution` | `1`, `0`, `2` |
| `BomSetName` | text (may be empty) |
| `UseDirectApi` | `False`, `True` |
| `TemplateItemGuid` | GUID or empty |
| `IncludePCBData` | `False`, `True` |
| `<value>` | `TemplateFilename=`, `TemplateFilename=Board Stack Report.XLT`, `TemplateFilename=BOM Simple.XLT`, `TemplateFilename=BOM Default Template.XLT`, `TemplateFilename=BOM Default Template 95.xlt`, `TemplateFilename=BOM Review.XLT` |
| `TE<n>Filename` | `(empty)` |
| `Preview` | `False` |
| `TEC<n>Filename` | `(empty)` |

`VisibleOrder` (named item, §7.3.3).

`GroupOrder` (named item, §7.3.3).

`ColumnNameFormat` (named item, §7.3.3).

`SortOrder` (named item, §7.3.3).

`VisibleOrder_Flat` (named item, §7.3.3).

`Filter` (named item, §7.3.3).

`Record=none`

| Key | Values |
|---|---|
| `PrintAreaRect.X<n>` | `0` |
| `PrintAreaRect.Y<n>` | `0` |
| `Designator` | `42` |
| `Footprint` | `42` |
| `LibRef` | `42` |
| `Manufacturer 1` | `66` |
| `Manufacturer Part Number 1` | `192` |
| `Quantity` | `20` |
| `Supplier 1` | `20` |
| `Supplier Currency 1` | `20` |
| `Supplier Order Qty 1` | `20` |
| `Supplier Part Number 1` | `20` |
| `Supplier Stock 1` | `20` |
| `Supplier Subtotal 1` | `20` |
| `Supplier Unit Price 1` | `20` |
| `3DR_PARTNO` | `48` |
| `Column#<n>` | various values, e.g. `Name:Footprint Description,Fixed:True,Metric:False…` |
| `ShowNote` | `True` |
| `ShowNoteCollapsed` | `True` |
| `NoERCSymbolsToShow` | `"Thin Cross","Thick Cross","Small Cross",Checkbox,Triangle` |
| `ExpandDesignator` | `True` |
| `ExpandNetLabel` | `False` |
| `ExpandPort` | `False` |
| `ExpandSheetNum` | `False` |
| `ExpandDocNum` | `False` |
| `PrintArea` | `0` |
| `ShowParamSet` | `True` |
| `ShowProbe` | `True` |
| `ShowBlanket` | `True` |
| `UnitsPercent` | `True` |
| `UnitsDPI` | `True` |
| `LockResAspect` | `True` |
| `ViewConfigType` | `.config_3d` |
| `CustomCamera` | `False` |
| `ViewFromTop` | `True` |
| `ViewConfig` | `(empty)`, ` ` |
| `ShowNoERC` | `True` |
| `Units` | `Imperial` |
| `ResX` | `150` |
| `ResY` | `150` |
| `ViewX` | `25450000` |
| `ViewY` | `9860000` |
| `LookAtX` | `49675000` |
| `LookAtY` | `28820000` |
| `LookAtZ` | `0` |
| `QuatX` | `0` |
| `QuatY` | `0` |
| `QuatZ` | `0` |
| `QuatW` | `1` |
| `Zoom` | `1.57956777996071E-5` |
| `SimpleBOMMode` | `0` |
| `ShowOpenEnds` | `True` |
| `GenerateCSVFormat` | `False` |
| `GenerateTextFormat` | `True` |
| `ShowUnits` | `False` |
| `Separator` | ` ` |

`VisibleOrder_Base` (named item, §7.3.3).

`VisibleOrder_Consolidated` (named item, §7.3.3).

`PCBDocument` (named item, §7.3.3).

`Record=BOMPrintView`

| Key | Values |
|---|---|
| `Record` | `BOMPrintView` |
| `ShowNoERC` | `True` |
| `ShowParamSet` | `True` |
| `ShowProbe` | `True` |
| `ExpandDesignator` | `True` |
| `ExpandNetLabel` | `False` |
| `ExpandPort` | `False` |
| `ExpandSheetNum` | `False` |
| `ExpandDocNum` | `False` |
| `ShowBlanket` | `True` |
| `DocumentPath` | `<path>` |

`Record=GerberView`

| Key | Values |
|---|---|
| `NumberOfDecimals` | `5`, `4`, `3` |
| `OptimizeChangeLocationCommands` | `True` |
| `PlusApertureTolerance` | `50`, `40`, `39` |
| `Sorted` | `False` |
| `MinusApertureTolerance` | `50`, `40`, `39` |
| `MirrorDrillGuidePlots` | `False` |
| `OriginPosition` | `Relative`, `Absolute` |
| `Panelize` | `False` |
| `Plot.Set` | various values, e.g. `SerializeLayerHash.Version~2,ClassName~TLayerToBoo…` |
| `PlotPositivePlaneLayers` | `False` |
| `PlotUsedDrillDrawingLayerPairs` | `False`, `True` |
| `PlotUsedDrillGuideLayerPairs` | `False`, `True` |
| `Record` | `GerberView` |
| `SoftwareArcs` | `False` |
| `Mirror.Set` | `SerializeLayerHash.Version~2,ClassName~TLayerToBoolean`, ` ` |
| `MirrorDrillDrawingPlots` | `False` |
| `MaxApertureSize` | `2500000` |
| `LayerClassesPlot.Set` | ` `, `"Signal Layers","Electrical Layers"` |
| `LeadingAndTrailingZeroesMode` | `SuppressLeadingZeroes`, `KeepLeadingAndTrailingZeroes` |
| `NoRegularPolygons` | `True`, `False` |
| `LayerClassesMirror.Set` | ` ` |
| `DocumentPath` | `<path>` |
| `PlotDrillDrawingLayerPair<n>_HighLayer` | `Top Layer` |
| `PlotDrillDrawingLayerPair<n>_LowLayer` | `Bottom Layer` |
| `PlotDrillGuideLayerPair<n>_HighLayer` | `Top Layer` |
| `PlotDrillGuideLayerPair<n>_LowLayer` | `Bottom Layer` |
| `IncludeUnconnectedMidLayerPads` | `False` |
| `GerberUnit` | `Metric`, `Imperial` |
| `GenerateReliefShapes` | `True` |
| `GenerateDRCRulesFile` | `True` |
| `GerberX<n>Support` | `False` |
| `MirrorX<n>.Set` | ` ` |
| `MirrorX<n>GerberClass` | `False` |
| `NewFileNamesFormat` | `False` |
| `PlotX<n>.Set` | ` ` |
| `PlotX<n>GerberClass` | `False` |
| `AddToAllPlots.Set` | `SerializeLayerHash.Version~2,ClassName~TLayerToBoolean` |
| `CentrePlots` | `False` |
| `DrillDrawingSymbol` | `GraphicsSymbol` |
| `DrillDrawingSymbolSize` | `200000` |
| `EmbeddedApertures` | `True` |
| `FilmBorderSize` | `10000000` |
| `FilmXSize` | `200000000` |
| `FilmYSize` | `160000000` |
| `FlashAllFills` | `False` |
| `FlashPadShapes` | `True` |
| `G<n>OnApertureChange` | `False` |

`PCBDocument<n>` (named item, §7.3.3).

`FilterString_Base` (named item, §7.3.3).

`Record=DrillView`

| Key | Values |
|---|---|
| `Units` | `Metric`, `4`, `Imperial` |
| `OptimizeChangeLocationCommands` | `True` |
| `OriginPosition` | `Relative` |
| `Record` | `DrillView` |
| `ZeroesMode` | `SuppressTrailingZeroes`, `KeepLeadingAndTrailingZeroes` |
| `NumberOfDecimals` | `4`, `5`, `3` |
| `NumberOfUnits` | `4`, `2` |
| `GenerateBoardEdgeRout` | `False` |
| `GenerateDrilledSlotsG<n>` | `False` |
| `GenerateEIADrillFile` | `False` |
| `GenerateSeparatePlatedNonPlatedFiles` | `False` |
| `DocumentPath` | `<path>` |

`PcbDocumentFileName` (named item, §7.3.3).

`ForceUpdateSettings` (named item, §7.3.3).

`FilterString` (named item, §7.3.3).

`FilterString_Flat` (named item, §7.3.3).

`Record=TestPointView`

| Key | Values |
|---|---|
| `GenerateCSVFormat` | `True` |
| `GenerateIPCFormat` | `False` |
| `GenerateSpreadSheetFormat` | `False` |
| `GenerateTextFormat` | `False` |
| `OriginPosition` | `Relative` |
| `OutlineLayer` | `56` |
| `OutputAdjancencies` | `False` |
| `OutputBoardOutline` | `False` |
| `OutputTraces` | `False` |
| `Record` | `TestPointView` |
| `ReportBottomLayerTestpoints` | `True` |
| `ReportTopLayerTestpoints` | `True` |
| `Units` | `Imperial` |
| `DocumentPath` | `<path>` |

### Schematic Print

`Record=SchPrintView`

| Key | Values |
|---|---|
| `PrintAreaRect.X<n>` | `0` |
| `PrintAreaRect.Y<n>` | `0` |
| `Record` | `SchPrintView` |
| `ShowNoERC` | `True`, `False` |
| `ShowParamSet` | `True`, `False` |
| `ShowProbe` | `True`, `False` |
| `ExpandDesignator` | `True`, `False` |
| `ExpandNetLabel` | `False`, `True` |
| `ExpandPort` | `False`, `True` |
| `ExpandSheetNum` | `False`, `True` |
| `ExpandDocNum` | `False`, `True` |
| `ShowBlanket` | `True`, `False` |
| `PrintArea` | `0` |
| `NoERCSymbolsToShow` | `"Thin Cross","Thick Cross","Small Cross",Checkbox,Triangle`, ` `, `"Thin Cross"`, `"Thin Cross",Triangle` |
| `ShowNote` | `True`, `False` |
| `ShowNoteCollapsed` | `True`, `False` |
| `ShowOpenEnds` | `True` |
| `DocumentPath` | `<path>` |
| `BooleanThing` | `False` |

`Record=PcbPrintView`

| Key | Values |
|---|---|
| `DesignatorDisplayMode` | `Physical` |
| `PrintArea` | `SpecificArea` |
| `PrintAreaLowerLeftCornerX` | `2719860` |
| `PrintAreaLowerLeftCornerY` | `840220` |
| `PrintAreaUpperRightCornerX` | `105672610` |
| `PrintAreaUpperRightCornerY` | `64029190` |
| `Record` | `PcbPrintView` |

### PCB Print

`Record=PcbPrintLayer`

| Key | Values |
|---|---|
| `DLayer<n>` | `TopLayer`, `BottomLayer`, `MidLayer1`, `MidLayer2` |
| `CArc` | `Full`, `Hidden`, `Draft` |
| `CFill` | `Full`, `Hidden`, `Draft` |
| `Comment` | `Full`, `Hidden`, `Draft` |
| `Coordinate` | `Full`, `Hidden`, `Draft` |
| `CPad` | `Full`, `Hidden`, `Draft` |
| `CRegion` | `Full`, `Hidden`, `Draft` |
| `CText` | `Full`, `Hidden` |
| `CTrack` | `Full`, `Hidden`, `Draft` |
| `CVia` | `Full`, `Hidden`, `Draft` |
| `Designator` | `Full`, `Hidden`, `Draft` |
| `Dimension` | `Full`, `Hidden`, `Draft` |
| `FArc` | `Full`, `Hidden`, `Draft` |
| `FFill` | `Full`, `Hidden`, `Draft` |
| `FPad` | `Full`, `Hidden`, `Draft` |
| `FRegion` | `Full`, `Hidden`, `Draft` |
| `FText` | `Full`, `Hidden` |
| `FTrack` | `Full`, `Hidden`, `Draft` |
| `FVia` | `Full`, `Hidden`, `Draft` |
| `Polygon` | `Full`, `Hidden`, `Draft` |
| `PrintOutIndex` | integer, `0` … `25` (e.g. `0`) |
| `Record` | `PcbPrintLayer` |
| `Layer` | various values, e.g. `Mechanical1` |
| `DrillType` | `Regular` |
| `DocumentPath` | `<path>` |
| `DDSymbolKind` | `0`, `1` |
| `DDSymbolSize` | `500000`, `200000`, `800000`, `196850`, `5000` |
| `DDSymbolSortKind` | `0` |
| `LayerSet` | `Signal Layers`, `Mechanical Layers`, `All Layers`, `Component Layers`, `Electrical Layers` |
| `IteratedLayer` | `One Layer In All Layers` |

`Record=PcbPrintOut`

| Key | Values |
|---|---|
| `IncludeBottomLayerComponents` | `True`, `False` |
| `IncludeMultiLayerComponents` | `True`, `False` |
| `IncludeTopLayerComponents` | `True`, `False` |
| `Index` | integer, `0` … `25` (e.g. `0`) |
| `Mirror` | `False`, `True` |
| `Name` | various values, e.g. `Multilayer Composite Print` |
| `Record` | `PcbPrintOut` |
| `ShowHoles` | `False`, `True` |
| `SubstituteFonts` | `False`, `True` |
| `PadNumberFontSize` | `14` |
| `ShowPadNets` | `False`, `True` |
| `ShowPadNumbers` | `False`, `True` |
| `IncludeViewports` | `True`, `False` |
| `DocumentPath` | `<path>` |
| `IncludeBoardCutouts` | `False` |
| `ClassName` | `All Layers` |
| `PrintoutType` | `Repeated` |

`Record=PcbPrintView`

| Key | Values |
|---|---|
| `PrintArea` | `DesignExtent`, `SpecificArea` |
| `PrintAreaLowerLeftCornerX` | integer, `-2000000` … `305290472` (e.g. `0`) |
| `PrintAreaLowerLeftCornerY` | integer, `0` … `173163307` (e.g. `0`) |
| `PrintAreaUpperRightCornerX` | integer, `-2000000` … `470703858` (e.g. `0`) |
| `PrintAreaUpperRightCornerY` | integer, `0` … `290269606` (e.g. `0`) |
| `Record` | `PcbPrintView` |
| `DesignatorDisplayMode` | `Physical`, `Logical` |
| `DocumentPath` | `<path>` |

### Gerber

`Record=GerberView`

| Key | Values |
|---|---|
| `GenerateDRCRulesFile` | `True`, `False` |
| `GerberUnit` | `Imperial`, `Metric` |
| `MinusApertureTolerance` | `50`, `39`, `40` |
| `NumberOfDecimals` | `5`, `4`, `3`, `2`, `6` |
| `OptimizeChangeLocationCommands` | `True`, `False` |
| `PlusApertureTolerance` | `50`, `39`, `40` |
| `Sorted` | `False`, `True` |
| `UserLayerName.Caption<n>` | file name, e.g. `<name>.GBO` |
| `UserLayerName.Layer<n>` | integer, `16777217` … `16973849` (e.g. `16973831`) |
| `CentrePlots` | `False` |
| `DrillDrawingSymbol` | `GraphicsSymbol` |
| `DrillDrawingSymbolSize` | `200000`, `500000` |
| `EmbeddedApertures` | `True` |
| `FilmBorderSize` | `10000000`, `0`, `9842520` |
| `FilmXSize` | integer, `114173228` … `2000000000` (e.g. `200000000`) |
| `FilmYSize` | integer, `74803150` … `1600000000` (e.g. `160000000`) |
| `FlashPadShapes` | `True` |
| `G<n>OnApertureChange` | `False`, `True` |
| `GenerateReliefShapes` | `True` |
| `IncludeUnconnectedMidLayerPads` | `False`, `True` |
| `LeadingAndTrailingZeroesMode` | `SuppressLeadingZeroes`, `KeepLeadingAndTrailingZeroes`, `SuppressTrailingZeroes` |
| `MaxApertureSize` | `2500000` |
| `MirrorDrillDrawingPlots` | `False` |
| `MirrorDrillGuidePlots` | `False` |
| `OriginPosition` | `Relative`, `Absolute` |
| `Panelize` | `False` |
| `PlotUsedDrillDrawingLayerPairs` | `False`, `True` |
| `PlotUsedDrillGuideLayerPairs` | `False`, `True` |
| `Record` | `GerberView` |
| `SoftwareArcs` | `False`, `True` |
| `FlashAllFills` | `False` |
| `PlotPositivePlaneLayers` | `False` |
| `AddToAllPlots.Set` | various values, e.g. `SerializeLayerHash.Version~2,ClassName~TLayerToBoo…` |
| `Mirror.Set` | `SerializeLayerHash.Version~2,ClassName~TLayerToBoolean`, `SerializeLayerHash.Version~2,ClassName~TPlotLayerStateArray`, `SerializeLayerHash.Version~2,ClassName~TLayerToBoolean,16908…`, `SerializeLayerHash.Version~2,ClassName~TPlotLayerStateArray,…` |
| `Plot.Set` | various values, e.g. `SerializeLayerHash.Version~2,ClassName~TLayerToBoo…` |
| `AddToAllLayerClasses.Set` | ` ` |
| `LayerClassesMirror.Set` | ` ` |
| `LayerClassesPlot.Set` | text (may be empty) |
| `NoRegularPolygons` | `False`, `True` |
| `DocumentPath` | `<path>` |
| `GenerateReports` | `True`, `False` |
| `MergePadAndRegion` | `False` |
| `PlotBoardProfile` | `True`, `False` |
| `PlotBoardProfileFileName` | text (may be empty) |
| `BoardID` | eight-letter identifier, e.g. `ABCDEFGH` |
| `MirrorMidLayer<n>Plot` | `False` |
| `PlotMidLayer<n>Plot` | `False`, `True` |
| `UncheckPlotDrillGuideLayerPair<n>_Backdrill` | `False` |
| `UncheckPlotDrillGuideLayerPair<n>_Checked` | `False` |
| `UncheckPlotDrillGuideLayerPair<n>_DrillType` | `Regular`, `MicroViaDrill` |
| `UncheckPlotDrillGuideLayerPair<n>_FileName` | text (may be empty) |
| `UncheckPlotDrillGuideLayerPair<n>_HighLayer` | various values, e.g. `Bottom Layer` |
| `UncheckPlotDrillGuideLayerPair<n>_LowLayer` | various values, e.g. `Top Layer` |
| `UncheckPlotDrillDrawingLayerPair<n>_Backdrill` | `False` |
| `UncheckPlotDrillDrawingLayerPair<n>_Checked` | `False` |
| `UncheckPlotDrillDrawingLayerPair<n>_DrillType` | `Regular`, `MicroViaDrill` |
| `UncheckPlotDrillDrawingLayerPair<n>_FileName` | text (may be empty) |
| `UncheckPlotDrillDrawingLayerPair<n>_HighLayer` | various values, e.g. `Bottom Layer` |
| `UncheckPlotDrillDrawingLayerPair<n>_LowLayer` | various values, e.g. `Top Layer` |
| `OutputFormat` | `Different`, `Single` |
| (further keys) | |

`ForceUpdateSettings`

| Key | Values |
|---|---|
| `<value>` | `False` |

### PCB 3D Print

`Record=Pcb3DPrintView`

| Key | Values |
|---|---|
| `Record` | `Pcb3DPrintView` |
| `ResX` | `300`, `150`, `600`, `75` |
| `ResY` | `300`, `150`, `600`, `75` |
| `ViewX` | integer, `1200` … `179937856` (e.g. `39390063`) |
| `ViewY` | integer, `900` … `143048176` (e.g. `13602661`) |
| `LookAtX` | various values, e.g. `49004724` |
| `LookAtY` | various values, e.g. `41584644` |
| `LookAtZ` | various values, e.g. `0` |
| `QuatX` | various values, e.g. `0` |
| `QuatY` | various values, e.g. `0` |
| `QuatZ` | various values, e.g. `0` |
| `QuatW` | various values, e.g. `1` |
| `Zoom` | various values, e.g. `1.0205619625437E-5` |
| `UnitsPercent` | `True` |
| `UnitsDPI` | `True` |
| `LockResAspect` | `True` |
| `ViewConfigType` | `.config_3d` |
| `CustomCamera` | `False`, `True` |
| `ViewFromTop` | `True`, `False` |
| `ViewConfig` | text (may be empty) |
| `UpX` | various values, e.g. `0` |
| `UpY` | various values, e.g. `1` |
| `UpZ` | various values, e.g. `0` |
| `FOV` | `0`, `45` |
| `DocumentPath` | `<path>` |
| `ScreenWidth` | integer, `0` … `4180` (e.g. `0`) |
| `ScreenHeight` | integer, `0` … `2196` (e.g. `0`) |
| `ImageOutputType` | `1`, `2`, `4`, `3` |

### NC Drill

`Record=DrillView`

| Key | Values |
|---|---|
| `NumberOfDecimals` | `4`, `5`, `3`, `2` |
| `NumberOfUnits` | `2`, `4` |
| `OptimizeChangeLocationCommands` | `True`, `False` |
| `OriginPosition` | `Relative`, `Absolute` |
| `Record` | `DrillView` |
| `Units` | `Imperial`, `Metric` |
| `ZeroesMode` | `SuppressTrailingZeroes`, `SuppressLeadingZeroes`, `KeepLeadingAndTrailingZeroes` |
| `BoardEdgeRoutToolDia` | `2000000`, `944880`, `629921`, `629920`, `393701` |
| `GenerateBoardEdgeRout` | `False`, `True` |
| `GenerateDrilledSlotsG<n>` | `False`, `True` |
| `GenerateSeparatePlatedNonPlatedFiles` | `False`, `True` |
| `GenerateEIADrillFile` | `False`, `True` |
| `DocumentPath` | `<path>` |
| `GenerateSeparateViaTypeFiles` | `False`, `True` |
| `GenerateToolsByDrillSymbols` | `False` |

`ForceUpdateSettings`

| Key | Values |
|---|---|
| `<value>` | `False` |

### Assembly

Same records and keys as `PCB Print` (§7.2.2, "PCB print" family).

### Pick Place

`Record=PickPlaceView`

| Key | Values |
|---|---|
| `Column#<n>` | various values, e.g. `Name:Designator,Fixed:True,Metric:False,Visible:Tr…` |
| `Record` | `PickPlaceView` |
| `Units` | `Metric`, `Imperial` |
| `GenerateCSVFormat` | `True`, `False` |
| `GenerateTextFormat` | `True`, `False` |
| `ShowUnits` | `False`, `True` |
| `Separator` | `.`, ` `, `,` |
| `ExcludeFilterParam` | `False`, `True` |
| `IncludeVariations` | `False`, `True` |
| `Filter` | text (may be empty) |
| `FilterActive` | `False`, `True` |
| `DocumentPath` | `<path>` |
| `IncludeStandardNoBOM` | `True`, `False` |
| `YFlip` | `False`, `True` |
| `DifferentFootprints` | `False` |

### ExportSTEP

`Record=ExportSTEPView`

| Key | Values |
|---|---|
| `Record` | `ExportSTEPView` |
| `ExportComponentOptions` | `0` |
| `ExportModelsOption` | `2`, `0`, `1` |
| `ExportHolesOption` | `0` |
| `CanSelectPrimitives` | `False` |
| `IncludeMechanicalPadHoles` | `True`, `False` |
| `IncludeElectricalPadHoles` | `True`, `False` |
| `IncludeFreePadHoles` | `True`, `False` |
| `ComponentSuffixType` | `0`, `1`, `2` |
| `ComponentSuffix` | ` `, `(empty)`, text (`<suffix>`) or `=Expression` (`=projectname`) |
| `ExportFoldedBoard` | `True`, `False` |
| `ExportFoldedBoardRate` | `0`, `100`, `50` |
| `ExportCopperOption` | `0` |
| `ExportCopperLayer` | `0`, `1` |
| `ExportPadAndViaBarrelsOnly` | `False` |
| `IgnoreBoardCopperLayerColors` | `False` |
| `ExportAsSinglePart` | `False`, `True` |
| `IncludeCoverLayer` | `True` |
| `SkipFreeBodies` | `False`, `True` |
| `DocumentPath` | `<path>` |
| `SkipHidden` | `False`, `True` |

### PDF3D

`Record=ExportPDF3DSetting`

| Key | Values |
|---|---|
| `ViewColorR<n>` | `255`, `0`, `67` |
| `ViewColorG<n>` | `255`, `0`, `53` |
| `ViewColorB<n>` | `255`, `0`, `50` |
| `ViewLignt<n>` | `9`, `1`, `4` |
| `Record` | `ExportPDF3DSetting` |
| `Version` | `110` |
| `Format` | `0` |
| `Flags` | integer, `4094` … `16350` (e.g. `8158`) |
| `Scheme` | integer, `0` … `8` (e.g. `0`) |
| `DocumentPath` | `<path>` |

`Record=none`

| Key | Values |
|---|---|

### ODB

`Record=ODBView`

| Key | Values |
|---|---|
| `PlotMidLayer<n>Plot` | `False`, `True` |
| `PlotInternalPlane<n>Plot` | `False`, `True` |
| `PlotMechanical<n>Plot` | `False`, `True` |
| `GenerateDRCRulesFile` | `False`, `True` |
| `IncludeUnconnectedMidLayerPads` | `False`, `True` |
| `ObjsInsideBoardOutlineOnly` | `False` |
| `ODBProfileLayer` | integer, `-1000` … `72` (e.g. `-1000`) |
| `PlotBottomLayerPlot` | `True`, `False` |
| `PlotBottomOverlayPlot` | `True`, `False` |
| `PlotBottomPastePlot` | `True`, `False` |
| `PlotBottomSolderPlot` | `True`, `False` |
| `PlotKeepOutLayerPlot` | `True`, `False` |
| `PlotTopLayerPlot` | `True`, `False` |
| `PlotTopOverlayPlot` | `True`, `False` |
| `PlotTopPastePlot` | `True`, `False` |
| `PlotTopSolderPlot` | `True`, `False` |
| `Record` | `ODBView` |
| `ExportPositivePlaneLayers` | `False` |
| `Plot_V<n>_<n>` | `True` |
| `Plot_V<n>_<n>_name` | various values, e.g. `Mechanical Layer 17` |
| `AddToAllPlots_` | `False` |
| `AddToAllLayerClasses.Set` | ` ` |
| `LayerClassesPlot.Set` | ` `, `"Component Layers"`, `"Component Layers","Signal Layers","Electrical Layers"`, `"Electrical Layers"`, `"All Layers"` |
| `AddToAllPlots_Mechanical 11` | `False` |
| `AddToAllPlots_Mechanical 12` | `False` |
| `AddToAllPlots_Mechanical 8` | `False` |
| `AddToAllPlots_Mechanical 6` | `False` |
| `AddToAllPlots_Mechanical 9` | `False`, `True` |
| `AddToAllPlots_Mechanical 10` | `False` |
| `AddToAllPlots_Mechanical 5` | `False` |
| `AddToAllPlots_Mechanical 7` | `False` |
| `PlotDrillDrawingPair<n>_DrillType` | `Regular`, `MicroViaDrill`, `CounterHole` |
| `PlotDrillDrawingPair<n>_HighLayer` | various values, e.g. `Bottom Layer` |
| `PlotDrillDrawingPair<n>_LowLayer` | various values, e.g. `Top Layer` |
| `PlotDrillDrawingPair<n>_Plot` | `True`, `False` |
| `PlotDrillGuidePair<n>_DrillType` | `Regular`, `MicroViaDrill`, `CounterHole` |
| `PlotDrillGuidePair<n>_HighLayer` | various values, e.g. `Bottom Layer` |
| `PlotDrillGuidePair<n>_LowLayer` | various values, e.g. `Top Layer` |
| `PlotDrillGuidePair<n>_Plot` | `True`, `False` |
| `MergeNetTieNets` | `False`, `True` |
| `DocumentPath` | `<path>` |
| `AddToAllPlots_Mechanical 4` | `False` |
| `Compression_None` | `True`, `False` |
| `Compression_tar_tgz` | `True`, `False` |
| `Compression_zip` | `True`, `False` |
| `ODBProfileLayerV<n>` | `-1` |
| `Units` | `Metric`, `Imperial` |
| `PlotBackDrillingPairs` | `False` |
| `PlotBlindViasPairs` | `False` |
| `PlotDrillDrawingPairs` | `False` |
| `PlotDrillGuidePairs` | `False` |
| `PlotMicroViasPairs` | `False` |
| `PlotNPTHPairs` | `False` |
| `PlotPTHPairs` | `False` |
| `AddToAllPlots_Mechanical 13` | `False` |
| `AddToAllPlots_Mechanical 14` | `False` |
| `AddToAllPlots_Mechanical 1` | `False`, `True` |
| `AddToAllPlots_Mechanical 15` | `False` |
| `AddToAllPlots_Mechanical 16` | `False` |
| `AddToAllPlots_Mechanical 3` | `False` |
| (further keys) | |

### Design Rules Check

`Record=none`

| Key | Values |
|---|---|
| `ERCType<n>` | `1`, `2`, `0`, `3` |
| `ERCConnectionMatrixL<n>` | various values, e.g. `NNNNNNNNNNNWNNNWW` |
| `Column<n>Name` | various values, e.g. `Name` |
| `Column<n>Title` | various values, e.g. `Name` |
| `Column<n>Visible` | `False`, `True` |
| `PrintAreaRect.X<n>` | `0` |
| `PrintAreaRect.Y<n>` | `0` |
| `PlotMidLayer<n>Plot` | `False` |
| `AddToAllPlots_` | `False` |
| `PlotInternalPlane<n>Plot` | `False` |
| `PlotMechanical<n>Plot` | `False` |
| `DocumentPath` | `<path>` |
| `ShowNote` | `True`, `False` |
| `ShowNoteCollapsed` | `True` |
| `ExpandDesignator` | `True` |
| `ExpandNetLabel` | `False`, `True` |
| `ExpandPort` | `False`, `True` |
| `ExpandSheetNum` | `False`, `True` |
| `ExpandDocNum` | `False`, `True` |
| `PrintArea` | `0` |
| `ShowBlanket` | `True`, `False` |
| `NoERCSymbolsToShow` | `"Thin Cross","Thick Cross","Small Cross",Checkbox,Triangle` |
| `ShowOpenEnds` | `True` |
| `Units` | `Metric`, `Imperial` |
| `ShowNoERC` | `True`, `False` |
| `ShowParamSet` | `True`, `False` |
| `ShowProbe` | `True`, `False` |
| `ERCClassColumnSort` | `0` |
| `ERCClassColumnVisibility` | `True` |
| `ERCDocumentColumnOrder` | `1` |
| `ERCDocumentColumnSort` | `0` |
| `ERCDocumentColumnVisibility` | `True` |
| `ERCMessageColumnOrder` | `2` |
| `ERCMessageColumnSort` | `0` |
| `ERCMessageColumnVisibility` | `True` |
| `ERCReportGrouping` | `2` |
| `ERCReportMode` | `0` |
| `ERCReportSuppressedErrors` | `False` |
| `ViewColorR<n>` | `255`, `0` |
| `ViewColorG<n>` | `255`, `0` |
| `ViewColorB<n>` | `255`, `0` |
| `ViewLignt<n>` | `9` |
| `ColumnsCount` | `4`, `17` |
| `CustomCamera` | `False` |
| `ViewFromTop` | `True` |
| `ViewConfig` | ` `, `(empty)` |
| `ReportHierarchyMode` | `0` |
| `ExportPositivePlaneLayers` | `False` |
| `GenerateDRCRulesFile` | `False` |
| `IncludeUnconnectedMidLayerPads` | `False` |
| `LayerClassesPlot.Set` | ` ` |
| `ObjsInsideBoardOutlineOnly` | `False` |
| `ODBProfileLayer` | `-1000` |
| `PlotBottomLayerPlot` | `False` |
| `PlotBottomOverlayPlot` | `True` |
| `PlotBottomPastePlot` | `True` |
| (further keys) | |

`Record=DrillView`

| Key | Values |
|---|---|
| `GenerateBoardEdgeRout` | `False`, `True` |
| `GenerateDrilledSlotsG<n>` | `False` |
| `GenerateEIADrillFile` | `False`, `True` |
| `GenerateSeparatePlatedNonPlatedFiles` | `False`, `True` |
| `NumberOfDecimals` | `5`, `4` |
| `NumberOfUnits` | `2`, `4` |
| `OptimizeChangeLocationCommands` | `True` |
| `OriginPosition` | `Relative`, `Absolute` |
| `Record` | `DrillView` |
| `Units` | `Imperial`, `Metric` |
| `ZeroesMode` | `SuppressTrailingZeroes`, `SuppressLeadingZeroes`, `KeepLeadingAndTrailingZeroes` |
| `DocumentPath` | `<path>` |

`Record=SchPrintView`

| Key | Values |
|---|---|
| `PrintAreaRect.X<n>` | `0` |
| `PrintAreaRect.Y<n>` | `0` |
| `Record` | `SchPrintView` |
| `ShowNoERC` | `True` |
| `ShowParamSet` | `True` |
| `ShowProbe` | `True` |
| `ShowBlanket` | `True` |
| `NoERCSymbolsToShow` | `"Thin Cross","Thick Cross","Small Cross",Checkbox,Triangle` |
| `ShowNote` | `True` |
| `ShowNoteCollapsed` | `True` |
| `ShowOpenEnds` | `True` |
| `ExpandDesignator` | `True` |
| `ExpandNetLabel` | `False` |
| `ExpandPort` | `False` |
| `ExpandSheetNum` | `False` |
| `ExpandDocNum` | `False` |
| `PrintArea` | `0` |
| `DocumentPath` | `<path>` |

`Record=GerberView`

| Key | Values |
|---|---|
| `PlusApertureTolerance` | `50` |
| `Sorted` | `False` |
| `PlotUsedDrillGuideLayerPairs` | `False` |
| `Record` | `GerberView` |
| `SoftwareArcs` | `False` |
| `DocumentPath` | `<path>` |
| `PlotPositivePlaneLayers` | `False` |
| `PlotUsedDrillDrawingLayerPairs` | `False` |
| `UsedDrillDrawingLayerPairs` | `False` |

`Record=SinglePinNetsView`

| Key | Values |
|---|---|
| `Record` | `SinglePinNetsView` |

### Board Stack Report

`Record=LayerStackReportView`

| Key | Values |
|---|---|
| `Column<n>Name` | various values, e.g. `Name` |
| `Column<n>Title` | various values, e.g. `Name` |
| `Column<n>Visible` | `True`, `False` |
| `Record` | `LayerStackReportView` |
| `Units` | `Metric`, `Imperial` |
| `DocumentPath` | `<path>` |
| `ColumnsCount` | `4`, `8`, `9`, `18`, `17`, `19` |

### Composite

Same records and keys as `PCB Print` (§7.2.2, "PCB print" family).

### Drill

Same records and keys as `PCB Print` (§7.2.2, "PCB print" family).

### Electrical Rules Check

`Record=ERCReportView`

| Key | Values |
|---|---|
| `ERCType<n>` | `2`, `1`, `0`, `3` |
| `ERCConnectionMatrixL<n>` | various values, e.g. `NNNNNNNNNNNWNNNWW` |
| `ERCClassColumnOrder` | `0` |
| `ERCClassColumnSort` | `0`, `1`, `2` |
| `ERCClassColumnVisibility` | `True` |
| `ERCDocumentColumnOrder` | `1` |
| `ERCDocumentColumnSort` | `0` |
| `ERCDocumentColumnVisibility` | `True` |
| `ERCMessageColumnOrder` | `2` |
| `ERCMessageColumnSort` | `0` |
| `ERCMessageColumnVisibility` | `True` |
| `ERCReportGrouping` | `2` |
| `ERCReportMode` | `0` |
| `Record` | `ERCReportView` |
| `ERCReportSuppressedErrors` | `False`, `True` |
| `ERCValidationErrorLevel` | `1`, `0` |
| `DocumentPath` | `<path>` |

### Final

Same records and keys as `PCB Print` (§7.2.2, "PCB print" family).

### Test Points

`Record=TestPointView`

| Key | Values |
|---|---|
| `AdjacencyDistance` | `250000`, `50000` |
| `GenerateCSVFormat` | `False`, `True` |
| `GenerateIPCFormat` | `True`, `False` |
| `GenerateSpreadSheetFormat` | `False`, `True` |
| `GenerateTextFormat` | `False`, `True` |
| `OutlineLayer` | `56`, `57`, `63`, `58` |
| `OutputAdjancencies` | `False`, `True` |
| `OutputBoardOutline` | `False`, `True` |
| `OutputTraces` | `False`, `True` |
| `Record` | `TestPointView` |
| `ReportBottomLayerTestpoints` | `True` |
| `ReportTopLayerTestpoints` | `True`, `False` |
| `Units` | `Imperial`, `Metric` |
| `OriginPosition` | `Relative`, `Absolute` |
| `DocumentPath` | `<path>` |
| `MergeNetTieNets` | `False`, `True` |

### Gerber X2

`Record=GerberX2View`

| Key | Values |
|---|---|
| `FileComment` | ` `, `GRB` |
| `FileSubject` | `Autodetect`, `Single` |
| `GenerateDRCRulesFile` | `True`, `False` |
| `GerberUnit` | `Metric`, `Imperial` |
| `MinusApertureTolerance` | `50`, `39`, `39370`, `40` |
| `NumberOfDecimals` | `5`, `6`, `4`, `3` |
| `OptimizeChangeLocationCommands` | `True` |
| `PlotBlindViasPairs` | `False` |
| `PlotBoardProfile` | `True`, `False` |
| `PlotDrillDrawingPairs` | `False` |
| `PlotDrillGuidePairs` | `False` |
| `PlotNPTHPairs` | `False` |
| `PlotPTHPairs` | `False` |
| `PlotX<n>.Set` | various values, e.g. `SerializeLayerHash.Version~2,ClassName~TPlotLayerS…` |
| `PlusApertureTolerance` | `50`, `39`, `39370`, `40` |
| `Record` | `GerberX2View` |
| `Sorted` | `False` |
| `PlotBackDrillingPairs` | `False` |
| `PlotMicroViasPairs` | `False`, `True` |
| `UserLayerName.Caption<n>` | file name, e.g. `<name>.gbr` |
| `UserLayerName.Layer<n>` | integer, `16777217` … `16973849` (e.g. `16973831`) |
| `PlotPTHPair<n>_HighLayer` | `Top Layer` |
| `PlotPTHPair<n>_LowLayer` | `Bottom Layer` |
| `PlotNPTHPair<n>_HighLayer` | `Top Layer` |
| `PlotNPTHPair<n>_LowLayer` | `Bottom Layer` |
| `PlotPTHPair<n>_Backdrill` | `False` |
| `DocumentPath` | `<path>` |
| `PlotNPTHPair<n>_Backdrill` | `False` |
| `PlotPTHPair<n>_DrillType` | `Regular` |
| `PlotNPTHPair<n>_DrillType` | `Regular` |
| `GenerateReports` | `True`, `False` |
| `PlotCounterHolesPairs` | `False`, `True` |
| `PlotDrillDrawingPair<n>_HighLayer` | various values, e.g. `Bottom Layer` |
| `PlotDrillDrawingPair<n>_LowLayer` | various values, e.g. `Top Layer` |
| `PlotDrillGuidePair<n>_HighLayer` | various values, e.g. `Bottom Layer` |
| `PlotDrillGuidePair<n>_LowLayer` | various values, e.g. `Top Layer` |
| `PlotDrillDrawingPair<n>_Backdrill` | `False`, `True` |
| `PlotDrillGuidePair<n>_Backdrill` | `False`, `True` |
| `PlotDrillDrawingPair<n>_DrillType` | `Regular` |
| `PlotDrillGuidePair<n>_DrillType` | `Regular` |
| `IncludeUnconnectedMidLayerPads` | `True`, `False` |
| `MergePadAndRegion` | `False` |
| `PlotDrillDrawingPair<n>_Checked` | `True`, `False` |
| `PlotDrillDrawingPair<n>_FileName` | ` `, a file name (`<name>_Drawing_1.gbr`) |
| `PlotDrillGuidePair<n>_Checked` | `True`, `False` |
| `PlotDrillGuidePair<n>_FileName` | ` `, a file name (`<name>_Drillmap_1.gbr`) |
| `PlotBoardProfileFileName` | ` `, a file name (`<name>_Profile.gbr`) |
| `PlotViaTypeDrillDrawingPairs` | `False` |
| `PlotViaTypeDrillGuidePairs` | `False` |
| `PlotViaTypeDrillPairs` | `False` |
| `OutputFormat` | `Single`, `Different` |
| `BoardID` | eight-letter identifier, e.g. `ABCDEFGH` |
| `PlotPTHPair<n>_Checked` | `True` |
| `PlotPTHPair<n>_FileName` | ` ` |
| `PlotNPTHPair<n>_Checked` | `True` |
| `PlotNPTHPair<n>_FileName` | ` ` |
| `PlotBlindViasPair<n>_Backdrill` | `False` |
| `PlotBlindViasPair<n>_Checked` | `True` |
| `PlotBlindViasPair<n>_DrillType` | `Regular` |
| `PlotBlindViasPair<n>_FileName` | ` ` |
| (further keys) | |

### Test Points For Assembly

`Record=TestPointView`

| Key | Values |
|---|---|
| `AssyAdjacencyDistance` | `250000` |
| `AssyGenerateCSVFormat` | `True`, `False` |
| `AssyGenerateIPCFormat` | `False`, `True` |
| `AssyGenerateSpreadSheetFormat` | `False`, `True` |
| `AssyGenerateTextFormat` | `False`, `True` |
| `AssyOutlineLayer` | `56`, `57` |
| `AssyOutputAdjancencies` | `False`, `True` |
| `AssyOutputBoardOutline` | `False`, `True` |
| `AssyOutputTraces` | `False` |
| `AssyReportBottomLayerTestpoints` | `True`, `False` |
| `AssyReportTopLayerTestpoints` | `True`, `False` |
| `AssyUnits` | `Imperial`, `Metric` |
| `Record` | `TestPointView` |
| `AssyOriginPosition` | `Relative` |
| `AssyMergeNetTieNets` | `False` |
| `DocumentPath` | `<path>` |

### IPC2581

`Record=IPC2581View`

| Key | Values |
|---|---|
| `Record` | `IPC2581View` |
| `IPC<n>Version` | `B`, `A` |
| `MeasurementSystem` | `Metric` |
| `FloatingPointPrecision` | `6` |
| `IsWiseSupport` | `False` |
| `DocumentPath` | `<path>` |
| `MergeNetTieNets` | `False` |
| `OEMDesignNumberRef` | `DesignItemID` |
| `DifferentFootprints` | `False` |

### AutoCAD dwg/dxf PCB

`Record=ExportDXFView`

| Key | Values |
|---|---|
| `Record` | `ExportDXFView` |
| `ACadVersion` | `61`, `60`, `317`, `37`, `9` |
| `UseRoundedTracks` | `True` |
| `Components` | `0`, `1` |
| `HoleMode` | `1`, `0`, `2` |
| `Units` | `1`, `0` |
| `OutputFormat` | `1`, `0` |
| `OnlyVisibleLayers` | `False`, `True` |
| `ZeroWidthLines` | `0`, `1`, `2` |
| `DocumentPath` | `<path>` |
| `LayersHash` | text (may be empty) |
| `UsePolylines` | `True`, `False` |

### SinglePinNetReporter

`Record=SinglePinNetsView`

| Key | Values |
|---|---|
| `NetlistVersion` | `0` |
| `Record` | `SinglePinNetsView` |
| `DocumentPath` | `<path>` |

### CompositeDrill

Same records and keys as `PCB Print` (§7.2.2, "PCB print" family).

### Mask

Same records and keys as `PCB Print` (§7.2.2, "PCB print" family).

### ReportHierarchy

`Record=ReportHierarchyView`

| Key | Values |
|---|---|
| `Record` | `ReportHierarchyView` |
| `ReportHierarchyMode` | `0` |
| `DocumentPath` | `<path>` |

### ComponentCrossReference

`ColumnNameFormat`

| Key | Values |
|---|---|
| `<value>` | `CaptionAsName` |

`General`

| Key | Values |
|---|---|
| `OpenExported` | `False` |
| `AddToProject` | `False` |
| `ForceFit` | `False` |
| `NotFitted` | `True`, `False` |
| `Database` | `True`, `False` |
| `DatabasePriority` | `False` |
| `IncludeVaultData` | `True`, `False` |
| `IncludeAlternatives` | `False` |
| `ShowExportOptions` | `True` |
| `TemplateFilename` | `(empty)`, a relative path (`<folder>\<name>.xltx`) |
| `BatchMode` | `5`, `2` |
| `FormWidth` | `1966`, `1940`, `1884` |
| `FormHeight` | `1182`, `849`, `2356` |
| `SupplierProdQty` | `1` |
| `SupplierAutoQty` | `False` |
| `SupplierUseCachedPricing` | `False` |
| `SupplierCurrency` | `USD`, `<none>` |
| `ReportBOMViolationsInMessages` | `False` |
| `IncludePcbData` | `True` |
| `IncludeCloudData` | `False` |
| `IncludeDocumentData` | `True` |
| `TemplateVaultGuid` | `(empty)` |
| `TemplateRevisionGuid` | `(empty)` |
| `SolutionsPerItem` | `1` |
| `SuppliersPerSolution` | `1` |
| `ViewType` | `1` |
| `UseDirectApi` | `False` |
| `BomSetName` | `(empty)` |
| `TemplateItemGuid` | `(empty)` |
| `IncludePCBData` | `False` |

`GroupOrder`

| Key | Values |
|---|---|
| `<value>` | `(empty)` |
| `Library Reference` | `True` |
| `_Kit Part Number` | `True` |
| `Description` | `True` |
| `Manufacturer 1` | `True` |
| `Supplier Part Number 1` | `True` |
| `Supplier 1` | `True` |
| `Manufacturer Part Number 1` | `True` |
| `_BOM Notes` | `True` |

`SortOrder`

| Key | Values |
|---|---|
| `<value>` | `Designator=Up`, `(empty)` |

`VisibleOrder`

| Key | Values |
|---|---|
| `Description` | `223`, `50` |
| `Designator` | `82`, `50` |
| `Footprint` | `189`, `50` |
| `Manufacturer 1` | `120`, `50` |
| `Manufacturer Part Number 1` | `163`, `50` |
| `Quantity` | `56`, `50` |
| `Supplier 1` | `64`, `50` |
| `Supplier Part Number 1` | `148`, `50` |
| `Comment` | `254` |
| `DesignItemId` | `194` |
| `LibRef` | `194` |
| `Manufacturer 2` | `100` |
| `Manufacturer Part Number 2` | `100` |
| `_BOM Notes` | `50` |
| `_Kit Part Number` | `50` |
| `Library Name` | `50` |
| `Library Reference` | `50` |
| `_Verified BOM` | `50` |
| `_Verified Footprint` | `50` |
| `_Verified Symbol` | `50` |

`VisibleOrder_Flat`

| Key | Values |
|---|---|
| `Designator` | `82` |
| `Quantity` | `56` |
| `Comment` | `254` |
| `Description` | `223` |
| `Footprint` | `189` |
| `DesignItemId` | `194` |
| `LibRef` | `194` |
| `Manufacturer Part Number 1` | `163` |
| `Manufacturer 1` | `120` |
| `Supplier Part Number 1` | `148` |
| `Supplier 1` | `64` |
| `Manufacturer 2` | `100` |
| `Manufacturer Part Number 2` | `100` |

`Filter`

| Key | Values |
|---|---|
| `<value>` | `545046300E5446696C74657257726170706572000D46696C7465722E4163…` |

### Differences Report

`Record=DiffReportView`

| Key | Values |
|---|---|
| `DifferenceLevel<n>` | `1`, `0`, `2` |
| `Record` | `DiffReportView` |
| `DocumentPath` | `<path>` |

### ExportIDF

`Record=ExportIDF`

| Key | Values |
|---|---|
| `Record` | `ExportIDF` |
| `VersionNumber` | `1` |
| `DisplayUnits` | `0`, `2` |
| `DrilledHolesKind` | `0` |
| `DrilledHolesLargerThanSize` | `200.0`, `200,0`, `100,0` |
| `BlankComponentString` | ` ` |
| `UseSafeComponentNames` | `False`, `True` |
| `MultipleComponentBodyMode` | `0` |
| `FileExtensionType` | `2`, `0` |
| `eoBoardOutline` | `0` |
| `eoDrilledHoles` | `1` |
| `eoPlacement` | `2` |
| `UseUnicode` | `False` |
| `eoRoutingKeepOut` | `5` |
| `eoPlacementKeepOut` | `8` |
| `eoPlacementGroupArea` | `3` |
| `eoPlacementOutline` | `4` |
| `OverrideComponentNameWithParameter` | ` ` |
| `DocumentPath` | `<path>` |
| `eoRoutingOutline` | `6` |
| `eoNotes` | `7` |

### SimpleBOM

`Record=SimpleBOMView`

| Key | Values |
|---|---|
| `Record` | `SimpleBOMView` |
| `SimpleBOMMode` | `0` |

### Plane

Same records and keys as `PCB Print` (§7.2.2, "PCB print" family).

### Footprint Comparison Report

`Record=TUpdateFromPCBLibrariesSettings`

| Key | Values |
|---|---|
| `Record` | `TUpdateFromPCBLibrariesSettings` |
| `DocumentPath` | `<path>` |
| `Bottom Overlay` | `False`, `True` |
| `Bottom Paste` | `False`, `True` |
| `Bottom Solder` | `False`, `True` |
| `Drill Drawing` | `False`, `True` |
| `Drill Guide` | `False`, `True` |
| `Keep-Out Layer` | `False`, `True` |
| `Multi-Layer` | `False`, `True` |
| `Pad Holes` | `False`, `True` |
| `Top Overlay` | `False`, `True` |
| `Top Paste` | `False`, `True` |
| `Top Solder` | `False`, `True` |
| `Via Holes` | `False`, `True` |
| `Bottom Layer` | `False`, `True` |
| `M<n> Board Outline` | `False`, `True` |
| `M<n> Fab Notes` | `False`, `True` |
| `M<n> Gerber Information` | `False`, `True` |
| `M<n> Stackup` | `False`, `True` |
| `M<n> Component Bodies Top` | `False`, `True` |
| `M<n> Component Bodies Bottom` | `False`, `True` |
| `M<n> Courtyards Top` | `False`, `True` |
| `M<n> Courtyards Bottom` | `False`, `True` |
| `M<n> Board Dimensions` | `False`, `True` |
| `M<n> 3D STEP Top` | `False`, `True` |
| `M<n> 3D STEP Bottom` | `False`, `True` |
| `M<n> Assembly Top` | `False`, `True` |
| `M<n> Assembly Bottom` | `False`, `True` |
| `M<n> LPKF Text Top` | `False` |
| `M<n> LPKF Text Bottom` | `False` |
| `M<n> Title Sheet` | `False`, `True` |
| `Top Layer` | `False`, `True` |
| `Signal Layer 1` | `False` |
| `Signal Layer 2` | `False` |
| `M<n> Embedded Cavity` | `True` |
| `M<n> Embedded Assembly` | `True` |
| `M<n> Embedded Keepout` | `True` |
| `GroundPlane<n>` | `True` |
| `MidLayer<n>` | `True` |
| `Bottom Signal` | `False` |
| `GND` | `False` |
| `GND<n>` | `False` |
| `Middle Signal` | `False` |
| `PWR` | `False` |
| `Top Signal` | `False` |
| `Board Outline` | `False` |
| `Mechanical 10` | `False` |
| `Mechanical 12` | `False` |
| `Mechanical 13` | `False` |
| `Mechanical 15` | `False` |
| `Mechanical 2` | `False` |
| `Mechanical 7` | `False` |
| `Mechanical 9` | `False` |
| `BottomLayer` | `True` |
| `BottomOverlay` | `True` |
| `BottomPaste` | `True` |
| `BottomSolder` | `True` |
| `Dimensions` | `True` |
| `DrillDrawing` | `True` |
| `DrillGuide` | `True` |

### Save As/Export PCB

`Record=UniExporterView`

| Key | Values |
|---|---|
| `Format` | `PCB ASCII File (*.PcbDoc)`, `PCB Binary Files (*.PcbDoc)`, `PCB 5.0 Binary File (*.PcbDoc)` |
| `Record` | `UniExporterView` |
| `DocumentPath` | `<path>` |

### PCB 3D Video

`Record=Pcb3DVideoRenderer`

| Key | Values |
|---|---|
| `Record` | `Pcb3DVideoRenderer` |
| `ShowFloorShadow` | `True`, `False` |
| `ViewConfigType` | `.config_3d` |
| `ViewConfig` | various values, e.g. `RECORD\3Board\2CFGALL.CONFIGURATIONKIND\33\2CFGALL…` |
| `CurrentPCB<n>DVideoID` | `0`, `-1`, `3` |
| `DocumentPath` | `<path>` |

### ExportPARASOLID

`Record=ExportSTEPView`

| Key | Values |
|---|---|
| `Record` | `ExportSTEPView` |
| `ExportComponentOptions` | `0` |
| `ExportModelsOption` | `2`, `0` |
| `ExportHolesOption` | `0` |
| `CanSelectPrimitives` | `False` |
| `IncludeMechanicalPadHoles` | `True`, `False` |
| `IncludeElectricalPadHoles` | `True`, `False` |
| `IncludeFreePadHoles` | `True`, `False` |
| `ExportFoldedBoard` | `True`, `False` |
| `ExportFoldedBoardRate` | `0`, `100` |
| `ComponentSuffixType` | `1`, `0` |
| `ComponentSuffix` | ` ` |
| `ExportCopperOption` | `0`, `4` |
| `ExportCopperLayer` | `1` |
| `ExportPadAndViaBarrelsOnly` | `False` |
| `IgnoreBoardCopperLayerColors` | `False` |
| `ExportAsSinglePart` | `False` |
| `IncludeCoverLayer` | `True` |
| `SkipFreeBodies` | `False` |
| `SkipHidden` | `False` |
| `DocumentPath` | `<path>` |

### Wave Print

`Record=WavePrintView`

| Key | Values |
|---|---|
| `Record` | `WavePrintView` |
| `SignalRange` | `srCurrent` |
| `TimeRange` | `trCurrent` |
| `TimeScale` | `tsCurrent` |
| `TimeRangeStart` | `0` |
| `TimeRangeEnd` | `0` |
| `PagesWide` | `0` |

### Copy Files

`Record=NonNativeFiles`

| Key | Values |
|---|---|
| `Record` | `NonNativeFiles` |
| `File<n>` | `[Project]\*.PcbDoc`, `[Project]\*.*`, `[Project]\<name>.<ext>`, `[Project Dir]\<folder>\*`, `[Project Dir]\<folder>\*.*` |
| `Count` | `1`, `2` |
| `DocumentPath` | `<path>` |
| `KeepStructure<n>` | `True` |
| `PreserveFolderStructure<n>` | `True` |

### ProtelNetlist

`Record=ProtelNetlistView`

| Key | Values |
|---|---|
| `NetlistVersion` | `0` |
| `Record` | `ProtelNetlistView` |

### MultiWire

`Record=MultiWireView`

| Key | Values |
|---|---|
| `NetlistVersion` | `0` |
| `Record` | `MultiWireView` |

### EDIF

`Record=EdifView`

| Key | Values |
|---|---|
| `NetlistVersion` | `0` |
| `Record` | `EdifView` |

### XSpiceNetlist

`Record=AdvSimNetlistView`

| Key | Values |
|---|---|
| `PZ_Node<n>` | ` `, `0` |
| `ParamSweep_Parameter<n>` | ` ` |
| `ParamSweep_Start<n>` | `0` |
| `ParamSweep_Stop<n>` | `0` |
| `ParamSweep_Step<n>` | `0` |
| `ParamSweep_SweepType<n>` | `False` |
| `Record` | `AdvSimNetlistView` |
| `SheetsToNetlist` | `1` |
| `NetlistType` | `1` |
| `AnalysesDataSavedIndex` | `2` |
| `SimView_KeepLastSetup` | `True` |
| `DC_Analysis` | `False` |
| `DC_PrimarySource` | ` ` |
| `DC_PrimaryStart` | `0` |
| `DC_PrimaryStop` | `0` |
| `DC_PrimaryStep` | `0` |
| `DC_EnableSecondary` | `False` |
| `DC_SecondarySource` | ` ` |
| `DC_SecondaryStart` | `0` |
| `DC_SecondaryStop` | `0` |
| `DC_SecondaryStep` | `0` |
| `AC_Analysis` | `False` |
| `AC_SweepType` | `LIN` |
| `AC_StartFrequency` | `1` |
| `AC_StopFrequency` | `1E6` |
| `AC_TestPoints` | `100` |
| `TRAN_Analysis` | `True` |
| `TRAN_AlwaysSetDefaults` | `True` |
| `TRAN_DefaultCycles` | `5` |
| `TRAN_DefaultPointsPerCycle` | `50` |
| `TRAN_StartTime` | `0` |
| `TRAN_StopTime` | `5E-6` |
| `TRAN_StepTime` | `2E-8` |
| `TRAN_MaxStepTime` | `2E-8` |
| `TRAN_FourierFundFreq` | `1E6` |
| `TRAN_FourierNumHarmonics` | `10` |
| `TRAN_FourierAnalysis` | `False` |
| `TRAN_UseInitialConditions` | `False` |
| `TF_Analysis` | `False` |
| `TF_Source` | ` ` |
| `TF_Reference` | `0` |
| `PZ_Analysis` | `False` |
| `PZ_TfType` | `VOL` |
| `PZ_AnalType` | `PZ` |
| `Noise_Analysis` | `False` |
| `Noise_Source` | ` ` |
| `Noise_Output` | ` ` |
| `Noise_Reference` | `0` |
| `Noise_Start` | `0` |
| `Noise_Stop` | `0` |
| `Noise_TestPoints` | `0` |
| `Noise_PointsPerSummary` | `0` |
| `Noise_SweepType` | `LIN` |
| `Op_Analysis` | `True` |
| `ParamSweep_Analysis` | `False` |
| `ParamSweep_SecondaryEnabled` | `False` |
| `TempSweep_Analysis` | `False` |
| `TempSweep_Start` | `0` |
| `TempSweep_Stop` | `0` |
| `TempSweep_Step` | `0` |

### Pcad

`Record=ProtelNetlistView`

| Key | Values |
|---|---|
| `Record` | `ProtelNetlistView` |

### SimView Print

`Record=SimViewPrintView`

| Key | Values |
|---|---|
| `Record` | `SimViewPrintView` |
| `PlotsPerPage` | `-1` |
| `PrintAllPlots` | `True` |
| `Cursor_AcRms` | `FName=Cursor_AcRms,FChecked=0,FEnabled=0` |
| `Cursor_Average` | `FName=Cursor_Average,FChecked=0,FEnabled=0` |
| `Cursor_BminusA` | `FName=Cursor_BminusA,FChecked=0,FEnabled=0` |
| `Cursor_Frequency` | `FName=Cursor_Frequency,FChecked=0,FEnabled=0` |
| `Cursor_Maximum` | `FName=Cursor_Maximum,FChecked=0,FEnabled=0` |
| `Cursor_Minimum` | `FName=Cursor_Minimum,FChecked=0,FEnabled=0` |
| `Cursor_RMS` | `FName=Cursor_RMS,FChecked=0,FEnabled=0` |
| `Cursor_XY` | `FName=Cursor_XY,FChecked=0,FEnabled=0` |
| `Cursor_SelectAll` | `FName=Cursor_SelectAll,FChecked=0,FEnabled=0` |
| `Cursor_AnOptionSelected` | `False` |
| `DocOptions_BoldWaves` | `FName=DocOptions_BoldWaves,FChecked=0,FEnabled=0` |
| `DocOptions_HighlightSimilar` | `FName=DocOptions_HighlightSimilar,FChecked=0,FEnabled=0` |
| `DocOptions_ShowDataPoints` | `FName=DocOptions_ShowDataPoints,FChecked=0,FEnabled=0` |
| `DocOptions_ShowWaveSymbols` | `FName=DocOptions_ShowWaveSymbols,FChecked=0,FEnabled=0` |
| `DocOptions_ChartTitle` | `FName=DocOptions_ChartTitle,FChecked=0,FEnabled=0` |
| `DocOptions_PlotTitle` | `FName=DocOptions_PlotTitle,FChecked=0,FEnabled=0` |
| `DocOptions_AxisLabel` | `FName=DocOptions_AxisLabel,FChecked=0,FEnabled=0` |
| `DocOptions_SelectAll` | `FName=DocOptions_SelectAll,FChecked=0,FEnabled=0` |
| `DocOptions_AnOptionSelected` | `False` |
| `Waveform_BaseLine` | `FName=Waveform_BaseLine,FChecked=0,FEnabled=0` |
| `Waveform_FallTime` | `FName=Waveform_FallTime,FChecked=0,FEnabled=0` |
| `Waveform_Maximum` | `FName=Waveform_Maximum,FChecked=0,FEnabled=0` |
| `Waveform_Minimum` | `FName=Waveform_Minimum,FChecked=0,FEnabled=0` |
| `Waveform_RiseTime` | `FName=Waveform_RiseTime,FChecked=0,FEnabled=0` |
| `Waveform_TopLine` | `FName=Waveform_TopLine,FChecked=0,FEnabled=0` |
| `Waveform_SelectAllMeasurements` | `FName=Waveform_SelectAllMeasurements,FChecked=0,FEnabled=0` |
| `WaveForm_WaveList` | ` ` |
| `PrintPlotList` | ` ` |
| `WaveForm_Count` | `0` |
| `WaveForm_AnOptionSelected` | `False` |
| `PageNumberStyle` | `nsPageNumber` |
| `PageNumberAlignment` | `vaCenter` |
| `PageNumberPlacement` | `vaFooter` |

### P-CAD ASCII

`Record=UniExporterView`

| Key | Values |
|---|---|
| `Format` | `P-CAD ASCII File (*.PCB, *.LIA)` |
| `Record` | `UniExporterView` |
| `DocumentPath` | `<path>` |

### HyperLynx

`Record=UniExporterView`

| Key | Values |
|---|---|
| `Format` | `HyperLynx File (*.HYP)` |
| `Record` | `UniExporterView` |
| `DocumentPath` | `<path>` |

### VHDL

`Record=VHDLView`

| Key | Values |
|---|---|
| `Crossprobe` | `False` |
| `EnableAttributes` | `True` |
| `Record` | `VHDLView` |
| `SingleFile` | `True` |

### WireListNetlist

`Record=none`

| Key | Values |
|---|---|
| `Column#<n>` | various values, e.g. `Name:Designator,Fixed:True,Metric:False,Visible:Tr…` |
| `Units` | `Metric` |
| `GenerateCSVFormat` | `True` |
| `GenerateTextFormat` | `True` |
| `ShowUnits` | `False` |
| `Separator` | `.` |
| `ExcludeFilterParam` | `False` |
| `IncludeVariations` | `False` |
| `IncludeStandardNoBOM` | `True` |
| `Filter` | ` ` |
| `FilterActive` | `False` |
| `YFlip` | `False` |
| `DocumentPath` | `<path>` |

`Record=DrillView`

| Key | Values |
|---|---|
| `GenerateBoardEdgeRout` | `False` |
| `GenerateDrilledSlotsG<n>` | `False` |
| `GenerateEIADrillFile` | `False` |
| `GenerateSeparatePlatedNonPlatedFiles` | `True` |
| `NumberOfDecimals` | `5` |
| `NumberOfUnits` | `2` |
| `OptimizeChangeLocationCommands` | `True` |
| `OriginPosition` | `Relative` |
| `Record` | `DrillView` |
| `Units` | `Imperial` |
| `ZeroesMode` | `SuppressTrailingZeroes` |
| `DocumentPath` | `<path>` |

### OrCadPCB2Netlist

`Record=none`

| Key | Values |
|---|---|
| `PrintAreaRect.X<n>` | `0` |
| `PrintAreaRect.Y<n>` | `0` |
| `PrintArea` | `0` |

### P-CAD V16 Schematic Design

`Record=UniExporterView`

| Key | Values |
|---|---|
| `Format` | `P-CAD V16 ASCII Schematic Design (*.sch)` |
| `Record` | `UniExporterView` |
| `DocumentPath` | `<path>` |

### Verilog

`Record=VerilogView`

| Key | Values |
|---|---|
| `Crossprobe` | `False` |
| `EnableAttributes` | `True` |
| `GenerateBlackBoxModules` | `True` |
| `Record` | `VerilogView` |
| `SingleFile` | `True` |

### PDF3D MBA

`Record=ExportPDF3DSetting`

| Key | Values |
|---|---|
| `ViewColorR<n>` | `255` |
| `ViewColorG<n>` | `255` |
| `ViewColorB<n>` | `255` |
| `ViewLignt<n>` | `9` |
| `Record` | `ExportPDF3DSetting` |
| `Version` | `110` |
| `Format` | `0` |
| `Flags` | `7902`, `8158` |
| `Scheme` | `0` |
| `DocumentPath` | `<path>` |

### BoasTools

`Record=XSpiceNetlistView`

| Key | Values |
|---|---|
| `PZ_Node<n>` | ` `, `0` |
| `ParamSweep_Parameter<n>` | ` ` |
| `ParamSweep_Start<n>` | `0` |
| `ParamSweep_Stop<n>` | `0` |
| `ParamSweep_Step<n>` | `0` |
| `ParamSweep_SweepType<n>` | `False` |
| `Record` | `XSpiceNetlistView` |
| `SheetsToNetlist` | `1` |
| `NetlistType` | `1` |
| `AnalysesDataSavedIndex` | `2` |
| `SimView_KeepLastSetup` | `True` |
| `SimViewSetup` | `KeepLastSetup` |
| `DC_Analysis` | `False` |
| `DC_PrimarySource` | ` ` |
| `DC_PrimaryStart` | `0` |
| `DC_PrimaryStop` | `0` |
| `DC_PrimaryStep` | `0` |
| `DC_EnableSecondary` | `False` |
| `DC_SecondarySource` | ` ` |
| `DC_SecondaryStart` | `0` |
| `DC_SecondaryStop` | `0` |
| `DC_SecondaryStep` | `0` |
| `AC_Analysis` | `False` |
| `AC_SweepType` | `LIN` |
| `AC_StartFrequency` | `1` |
| `AC_StopFrequency` | `1E6` |
| `AC_TestPoints` | `100` |
| `AC_FreqDomain` | `S` |
| `TRAN_Analysis` | `True` |
| `TRAN_AlwaysSetDefaults` | `True` |
| `TRAN_DefaultCycles` | `5` |
| `TRAN_DefaultPointsPerCycle` | `50` |
| `TRAN_StartTime` | `0` |
| `TRAN_StopTime` | `5E-6` |
| `TRAN_StepTime` | `2E-8` |
| `TRAN_MaxStepTime` | `2E-8` |
| `TRAN_FourierFundFreq` | `1E6` |
| `TRAN_FourierNumHarmonics` | `10` |
| `TRAN_FourierAnalysis` | `False` |
| `TRAN_UseInitialConditions` | `False` |
| `TF_Analysis` | `False` |
| `TF_Source` | ` ` |
| `TF_Reference` | `0` |
| `PZ_Analysis` | `False` |
| `PZ_TfType` | `VOL` |
| `PZ_AnalType` | `PZ` |
| `Noise_Analysis` | `False` |
| `Noise_Source` | ` ` |
| `Noise_Output` | ` ` |
| `Noise_Reference` | `0` |
| `Noise_Start` | `0` |
| `Noise_Stop` | `0` |
| `Noise_TestPoints` | `0` |
| `Noise_PointsPerSummary` | `0` |
| `Noise_SweepType` | `LIN` |
| `Op_Analysis` | `True` |
| `ParamSweep_Analysis` | `False` |
| `ParamSweep_SecondaryEnabled` | `False` |
| `TempSweep_Analysis` | `False` |
| `TempSweep_Start` | `0` |

### Protel2Netlist

`Record=none`

| Key | Values |
|---|---|

### Component states check

`Record=ComponentStateSettings`

| Key | Values |
|---|---|
| `Record` | `ComponentStateSettings` |
| `CountGroups` | `1` |
| `GroupGUID_<n>` | ` ` |
| `StateCount_` | `0` |

### ExportVRML

`Record=ExportSTEPView`

| Key | Values |
|---|---|
| `Record` | `ExportSTEPView` |
| `ExportComponentOptions` | `0` |
| `ExportModelsOption` | `0` |
| `ExportHolesOption` | `0` |
| `CanSelectPrimitives` | `False` |
| `IncludeMechanicalPadHoles` | `False` |
| `IncludeElectricalPadHoles` | `False` |
| `IncludeFreePadHoles` | `False` |
| `ExportFoldedBoard` | `False` |
| `ExportFoldedBoardRate` | `0` |
| `ComponentSuffixType` | `1` |
| `ComponentSuffix` | ` ` |
| `ExportCopperOption` | `0` |
| `ExportCopperLayer` | `0` |
| `ExportPadAndViaBarrelsOnly` | `False` |
| `IgnoreBoardCopperLayerColors` | `False` |
| `ExportAsSinglePart` | `False` |
| `IncludeCoverLayer` | `True` |
| `SkipFreeBodies` | `True` |
| `SkipHidden` | `True` |

### Export Comments

`Record=ExportCommentsView`

| Key | Values |
|---|---|
| `Record` | `ExportCommentsView` |
| `IncludeEntireDesign` | `False` |
| `IncludeOriginalScreenshot` | `False` |
| `DocumentPath` | `<path>` |

## Licence

MIT License

Copyright (c) 2026 the OUTJOB-FORMAT contributors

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
