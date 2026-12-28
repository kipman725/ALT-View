# Altium Designer `.LibPkg` File Format Specification (unofficial)

Version 0.7 (draft)

**Origin of the information.** This specification is based on publicly available information and on analysis of
library package files saved by Altium Designer. No Altium program code was decompiled or examined.

**Status.** Unofficial draft. Not produced, endorsed or reviewed by Altium. Altium, Altium Designer, CircuitMaker and
Protel are trademarks of Altium LLC and its affiliates, used here only to identify the file format. Provided as is,
without warranty: it may be incomplete or wrong, and later versions of Altium Designer may change the format.

**Licence.** MIT License, Copyright (c) 2026 the LIBPKG-FORMAT contributors; full text in the Licence section at the end.

**Relation to `PRJPCB-FORMAT.md`.** A `.LibPkg` file has the same container, the same grammar and the same sections as a
`.PrjPcb` file (`PRJPCB-FORMAT.md`). This document does not repeat what is identical: it refers to `PRJPCB-FORMAT.md`
by section and specifies what differs: the sections and keys that occur, their values in library package files, the
document kinds, how the package is compiled, and what a viewer shows.

## Contents

1. Introduction
2. Container and text encoding
3. INI grammar and value encoding
4. Document model
5. Section reference (5.1 … 5.12)
6. Document paths
7. Compilation and output
8. Projects panel model (what a viewer shows)
9. Writer checklist
10. Reader checklist
11. Unresolved aspects

Appendix A. Enumerations · Appendix B. Glossary · Licence

---

## 1. Introduction

### 1.0 Scope

This document specifies the `.LibPkg` file of Altium Designer, the *Integrated Library Package* project: its text
encoding, its INI grammar, every section and key family of files saved by Altium Designer, the kinds of document it
lists, how document paths are written and resolved, and what happens when the package is compiled. Its purpose is
interoperability: to allow independently developed software to list the source libraries of a package, and to write
package files that Altium Designer opens and compiles. It describes the data in the files only, not the Altium
Designer program.

The source libraries a package lists (`.SchLib`, `.PcbLib`, model files) and the compiled `.IntLib` are separate
formats and are not specified here (`SCHLIB-FORMAT.md`, `PCBLIB-FORMAT.md` and `INTLIB-FORMAT.md`);
this document refers to them only where the package depends on their content (§7).

### 1.1 Overview

A `.LibPkg` file is a Windows INI text file. It holds no component data of its own: it lists the source documents from
which an integrated library is built (schematic libraries, PCB libraries, model files) by path, and stores the
project settings that Altium Designer keeps for every project (output options, error levels, annotation, comparison,
output groups). Compiling the package (*Project » Compile Integrated Library*) produces `<package name>.IntLib`.

```
[Design]
Version=1.0
HierarchyMode=0
...
[Document1]
DocumentPath=<name>.SchLib
...
[Document2]
DocumentPath=<name>.PcbLib
...
[Generic_IntLibOptions]
OldFormat=False
```

The file is, section for section, a PCB project file (`PRJPCB-FORMAT.md`) without the sections that make no sense for a
library package. The format has no marker of its own: a file is a library package because of its extension, which tells
Altium Designer the project kind (§1.4, §4.1).

### 1.2 Conventions

**Requirement keywords.** The key words MUST, MUST NOT, REQUIRED, SHALL, SHALL NOT, SHOULD, SHOULD NOT, RECOMMENDED,
MAY and OPTIONAL are to be interpreted as described in RFC 2119.

**Informative notes.** Paragraphs and table cells beginning "NOTE:" are informative, as is any statement qualified
by "probably"; they describe a probable interpretation that is not part of the specification.

**Normative references.** RFC 2119; `PRJPCB-FORMAT.md` (container, grammar and every shared section); `SCHLIB-FORMAT.md`
and `PCBLIB-FORMAT.md` (the document ids used in §5.3).

**Citations.** Other specifications of this set are cited by file name, e.g. `SCHDOC-FORMAT.md` §6.1.

**Notation.** `[Name]` is a section header. `<n>` in a section or key name stands for a decimal number written without
leading zeros, starting at 1 unless stated otherwise. A *key family* is a set of keys that differ only in such a number
(`OutputType<k>`). In example values, names in angle brackets (`<name>`, `<folder>`) are placeholders.

### 1.3 Conformance

* A **conforming reader** MUST read every package file described in this specification and MUST follow §10.
* A **conforming writer** MUST produce files that follow §2–§6 and §9. The minimum content is defined in §9.1. A writer
  SHOULD write the sections and keys Altium Designer writes, in its order (§4.2), so that its files compare cleanly
  with files re-saved by Altium Designer.

### 1.4 Versions

`[Design] Version` is `1.0` in every file. There is no other version marker; files from Altium Designer 6 onwards share
one grammar and differ only in the keys present. Files of older releases lack `[Preferences]` and the `PinSwapBy_*`
keys; the newest keys are `CrossRef*`, `IsVirtualBomDocumentRemoved`, `ConstraintManagerFlow` and the section
`[Generic_SimulationProfiles]`.

---

## 2. Container and text encoding

Identical to `PRJPCB-FORMAT.md` §2, with these particulars:

* The file is a text file with extension `.LibPkg` (letter case varies; Altium Designer writes `.LibPkg`). It is not a
  compound file.
* Library package files are normally pure ASCII, with or without a UTF-8 BOM (`EF BB BF`). Altium Designer writes UTF-8
  with BOM (`PRJPCB-FORMAT.md` §2.2). A reader decodes the file as `PRJPCB-FORMAT.md` §2.2 specifies, with or without a
  BOM.
* Line ends: CRLF or LF. LF files result from version-control checkouts that normalise line ends; Altium Designer writes
  CRLF on every line, also the last empty line. Readers MUST accept both; writers SHOULD write CRLF.
* Every section, also the last, is followed by one empty line.

---

## 3. INI grammar and value encoding

Identical to `PRJPCB-FORMAT.md` §3 and §4: `[Section]` headers, `Key=Value` lines (split at the first `=`, no spaces
around it), section and key names written in one fixed letter case and matched as `PRJPCB-FORMAT.md` §3.2 specifies (a
lowercase `[document<n>]` section is not a document), numbered section families starting at 1 without gaps (the
`[Document<n>]` numbers run 1…n without gaps; key families as `PRJPCB-FORMAT.md` §3.5), booleans `0`/`1` (and
`True`/`False` in `[Generic_IntLibOptions]`, §5.6), property-list values `Key=Value|Key=Value` (the `PrinterOptions`,
`PageOptions` and `ComparisonOptions<k>` values), `\` as path separator. Unknown sections and keys MUST be kept
unchanged when a file is re-written.

---

## 4. Document model

### 4.1 Sections

The sections of library package files:

| Section | Content | Presence | Specified in |
|---|---|---|---|
| `[Design]` | project options | always | §5.1 |
| `[Preferences]` | managed preferences link | usual | §5.2 |
| `[Document<n>]` | the source libraries and models, in order | always | §5.3 |
| `[GeneratedDocument<n>]` | a generated output file | rare | §5.4 |
| `[SearchPath<n>]` | model search paths | rare | §5.5 |
| `[Generic_IntLibOptions]` | integrated library format | optional | §5.6 |
| `[Generic_EDE]` | output folder of the compile | optional | §5.7 |
| `[Generic_SimulationProfiles]` | simulation profile | rare | `PRJPCB-FORMAT.md` §6.8 |
| `[PCBConfiguration<n>]` | older PCB configuration | rare | `PRJPCB-FORMAT.md` §6.7 |
| `[OutputGroup<n>]` | output generators | always | §5.8 |
| `[Modification Levels]`, `[Difference Levels]` | ECO and comparison switches | always | §5.9 |
| `[Electrical Rules Check]`, `[ERC Connection Matrix]` | error levels and connection matrix | always | §5.9 |
| `[Annotate]` | annotation options | always | `PRJPCB-FORMAT.md` §6.15 |
| `[PrjClassGen]` | class generation options | usual | `PRJPCB-FORMAT.md` §6.16 |
| `[LibraryUpdateOptions]`, `[DatabaseUpdateOptions]` | update-from-library options | always | `PRJPCB-FORMAT.md` §6.17 |
| `[Comparison Options]` | comparator matching | always | `PRJPCB-FORMAT.md` §6.18 |
| `[SmartPDF]` | Smart PDF page setup | usual | `PRJPCB-FORMAT.md` §6.19 |
| `[HighlightMethod]`, `[DisplayedObject]` | rare options | rare | `PRJPCB-FORMAT.md` §6.20 |
| `[Parameter Manager Custom Column Order]` | Parameter Manager columns | rare | `PRJPCB-FORMAT.md` §6.20 |

Sections of `PRJPCB-FORMAT.md` that Altium Designer does **not** write in library package files:
`[Parameter<n>]`, `[Configuration<n>]`, `[ProjectVariant<n>]`, `[Parameter<v>_<k>]`, `[DeviceSheet<n>]`,
`[NetInfos]`, `[Release]`, `[ProjectReleaseNamings]`, `[ManagedOutputJobs<n>]`, `[DiffPairSuffix<n>]`, `[ToDoManager]`,
`[Generic_SmartPDF]`, `[Generic_PCB]`, `[Generic_SCH]`. A library package has no project parameters, no
configurations (hence no output jobs or releases) and no variants. Their absence is not a rule of the grammar: Altium
Designer keeps `[Parameter<n>]`, `[Configuration<n>]` and `[ProjectVariant<n>]` sections of a `.LibPkg` unchanged when
it saves the file. Whether it uses them is not specified (§11).

### 4.2 Section order written by Altium Designer

Files with `[Generic_EDE]` and `[Generic_IntLibOptions]` have this order:

`[Design]`, `[Preferences]`, `[Document<n>]`…, `[GeneratedDocument<n>]`…, `[SearchPath<n>]`…,
`[Generic_EDE]`, `[Generic_IntLibOptions]`, `[OutputGroup<n>]`…, `[Modification Levels]`, `[Difference Levels]`,
`[Electrical Rules Check]`, `[ERC Connection Matrix]`, `[Annotate]`, `[PrjClassGen]`, `[LibraryUpdateOptions]`,
`[DatabaseUpdateOptions]`, `[Comparison Options]`, `[SmartPDF]`.

The commonest order is `Design, Preferences, Document…, OutputGroup…, Modification Levels, …, Comparison Options,
SmartPDF`, with or without `[SmartPDF]`. Variations: `[HighlightMethod]`/`[DisplayedObject]` between `[Annotate]` and
`[LibraryUpdateOptions]`; `[Document<n>]` after `[Comparison Options]`; `[Generic_IntLibOptions]` before
`[Generic_EDE]`. When it re-saves an existing file, Altium Designer keeps the file's own section order
(`PRJPCB-FORMAT.md` §3.4).

### 4.3 What is stored where

| Information | Where | § |
|---|---|---|
| list of source documents and their order | `[Document<n>]` `DocumentPath` | 5.3, 6 |
| integrated library format (original / Altium Designer) | `[Generic_IntLibOptions] OldFormat` | 5.6 |
| output folder of the compile | `[Design] OutputPath` or `[Generic_EDE] OutputDir` | 5.1, 5.7, 7.2 |
| model search paths | `[SearchPath<n>]` | 5.5 |
| error reporting of the compile | `[Electrical Rules Check]` | 5.9 |
| the compiled library | not stored; `<name>.IntLib` in the output folder | 7 |

A package that has only `[Design]` and `[Document<n>]` (the minimum file of §9.1) is completed on the next save in this
order: `[Design]`, `[Document<n>]`…, `[Preferences]`, `[OutputGroup1]`…`[OutputGroup10]`, `[Modification Levels]`,
`[Difference Levels]`, `[Electrical Rules Check]`, `[ERC Connection Matrix]`, `[Annotate]`, `[PrjClassGen]`,
`[LibraryUpdateOptions]`, `[DatabaseUpdateOptions]`, `[Comparison Options]`, `[SmartPDF]`. Here `[Preferences]` comes
after the documents; `[Generic_IntLibOptions]` is kept where the input had it (after the documents, before
`[Preferences]`) and `[Generic_EDE]` is added after `[Preferences]` when `OutputPath` is set (§5.7). Altium Designer
keeps the section order of an existing file.

---

## 5. Section reference

Each section is specified as a difference to `PRJPCB-FORMAT.md`. "Same" means the same keys, values and meaning as
in the cited section of `PRJPCB-FORMAT.md`.

### 5.1 `[Design]`

Keys as `PRJPCB-FORMAT.md` §6.1, in the same order, except that Altium Designer 26 does not add a missing
`AutoCrossReferences` (below). Values in library packages:

| Key | Values in library packages | Differs from a PCB project |
|---|---|---|
| `Version` | `1.0` | no |
| `HierarchyMode` | `0` | the net identifier scope is meaningless for libraries; always 0 (PCB projects: 0–4) |
| `ChannelRoomNamingStyle` | `0` | |
| `ReleasesFolder`, `TemplateLocationPath` | empty | |
| `ChannelDesignatorFormatString` | `$Component_$RoomName` | |
| `ChannelRoomLevelSeperator` | `_` | spelling as written |
| `OpenOutputs` | `1` (default), `0` | for a library package: install the compiled `.IntLib` after compiling (§7.3) |
| `ArchiveProject`, `TimestampOutput`, `SeparateFolders` | `0` | see §7.2 |
| `PinSwapBy_Netlabel`, `PinSwapBy_Pin` | `1` | |
| `AllowPortNetNames`, `AppendSheetNumberToLocalNets` | `0` | |
| `AllowSheetEntryNetNames` | `1` | |
| `NetlistSinglePinNets` | `0` | |
| `DefaultConfiguration` | `Default - All Constraints`, or empty | a library package has no `[Configuration<n>]`; the value is a name that refers to none |
| `UserID` | `0xFFFFFFFF` | |
| `DefaultPcbProtel`, `DefaultPcbPcad` | `1`, `0` | |
| `ReorderDocumentsOnCompile` | `1` | |
| `NameNetsHierarchically`, `PowerPortNamesTakePriority` | `0` | |
| `PushECOToAnnotationFile` | `1` | |
| `DItemRevisionGUID` | empty | |
| `ReportSuppressedErrorsInMessages` | `0` | |
| `FSMCodingStyle`, `FSMEncodingStyle` | `eFMSDropDownList_OneProcess`, `eFMSDropDownList_OneHot` | |
| `OutputPath` | empty, `.`, a folder relative to the package folder (`<folder>` or `<folder>\<subfolder>`) or absolute; may be absent when `[Generic_EDE]` is present | §7.2 |
| `LogFolderPath` | empty, a relative folder or absolute | the "ECO log path" of the project options |
| `ManagedProjectGUID`, `LinkedManagedProjectGUID`, `ReleaseVaultGUID`, `ReleaseVaultName` | empty | no workspace link |
| `IncludeDesignInRelease` | `0` | |
| `AutoSheetNumbering` | `0` | meaningless for libraries |
| `AutoCrossReferences`, `NewIndexingOfSheetSymbols` | `1` or `0` | |
| `IsProjectConflictPreventionWarningsEnabled` | `0`, `1` | |
| `ConstraintManagerFlow` | `0` | |
| `IsVirtualBomDocumentRemoved` | `0` | |
| `CrossRefSheetStyle`, `CrossRefLocationStyle`, `CrossRefPorts`, `CrossRefCrossSheets`, `CrossRefSheetEntries`, `CrossRefFollowFromMainSettings` | `1`/`2`, `1`, `3`, `1`, `0`, `1` | |

`CurrentVariant`, `Template`, `VaultGUID`, `ItemGUID`, `XNetsSourceDestinationPrefixes` and `XNetsDiscretesPrefixes` are
not written in library package files; `Template` and `CurrentVariant` occur in PCB projects (`PRJPCB-FORMAT.md` §6.1).

Written by Altium Designer 26 for a minimal package: `Version`, `HierarchyMode`, `ChannelRoomNamingStyle`,
`ReleasesFolder`, `ChannelDesignatorFormatString`, `ChannelRoomLevelSeperator`, `OpenOutputs=1`, `ArchiveProject=0`,
`TimestampOutput=0`, `SeparateFolders=0`, `TemplateLocationPath`, `PinSwapBy_Netlabel=1`, `PinSwapBy_Pin=1`,
`AllowPortNetNames=0`, `AllowSheetEntryNetNames=1`, `AppendSheetNumberToLocalNets=0`, `NetlistSinglePinNets=0`,
`DefaultConfiguration=Default - All Constraints`, `UserID=0xFFFFFFFF`, `DefaultPcbProtel=1`, `DefaultPcbPcad=0`,
`ReorderDocumentsOnCompile=1`, `NameNetsHierarchically=0`, `PowerPortNamesTakePriority=0`, `AutoSheetNumbering=0`,
`NewIndexingOfSheetSymbols=0`, `PushECOToAnnotationFile=1`, `DItemRevisionGUID=`, `ReportSuppressedErrorsInMessages=0`,
`FSMCodingStyle`, `FSMEncodingStyle`, `IsProjectConflictPreventionWarningsEnabled=1`, `ConstraintManagerFlow=0`,
`IsVirtualBomDocumentRemoved=0`, `OutputPath=`, `LogFolderPath=`, `ManagedProjectGUID=`, `IncludeDesignInRelease=0`,
`CrossRefSheetStyle=1`, `CrossRefLocationStyle=1`, `CrossRefPorts=3`, `CrossRefCrossSheets=1`, `CrossRefSheetEntries=0`,
`CrossRefFollowFromMainSettings=1`. `AutoCrossReferences` is not written when it was absent; this differs from a PCB
project, to which Altium Designer adds `AutoCrossReferences=0` (`PRJPCB-FORMAT.md` §6.1). The missing keys of the
input are added at the positions above; a key present in the input keeps its place (an `OutputPath` before
`OpenOutputs` stays there).

The key set of a file is that of a `.PrjPcb` of the same Altium Designer release with the PCB-only keys removed.
Files of older releases lack `PinSwapBy_*`, `DefaultPcb*`, `ReorderDocumentsOnCompile`, `NameNets…` and
`PushECOToAnnotationFile`.

NOTE: These smallest key sets are probably written by Altium Designer 6 to 8.

### 5.2 `[Preferences]`

`PrefsVaultGUID`, `PrefsRevisionGUID`: empty; as `PRJPCB-FORMAT.md` §6.2.

### 5.3 `[Document<n>]`

One section per source document, in package order (`PRJPCB-FORMAT.md` §3.5). Keys as `PRJPCB-FORMAT.md` §6.3 and in the
same order:

| Key | Values in library packages |
|---|---|
| `DocumentPath` | path (§6) |
| `AnnotationEnabled` | `1` |
| `AnnotateStartValue` | `1` |
| `AnnotationIndexControlEnabled` | `0` |
| `AnnotateSuffix` | empty |
| `AnnotateScope` | `All` |
| `AnnotateOrder` | `-1` |
| `DoLibraryUpdate` | `1` |
| `DoDatabaseUpdate` | `1` (default), `0` |
| `ClassGenCCAutoEnabled` | `1` |
| `ClassGenCCAutoRoomEnabled` | `1` (default), `0` |
| `ClassGenNCAutoScope` | `None` |
| `DItemRevisionGUID` | empty |
| `GenerateClassCluster` | `0` |
| `DocumentUniqueId` | 8 letters (e.g. `ABCDEFGH`) or empty (see below) |
| `AnnotationIgnoreSelected` | `0` (rare) |

The annotation, class generation and update keys are written for every document, including libraries on which they have
no meaning; their values are the defaults.

`DocumentUniqueId` is optional in older files; where present it is empty or 8 letters, for `.SchLib` and `.PcbLib`
documents alike. An id already written in the file is kept as written (`PRJPCB-FORMAT.md` §6.3), unless it repeats the
id of an earlier document (below). Altium Designer 26 adds the key to every document section that lacks it on save,
with these values:

* For a `.SchLib` the id is the `UniqueID` of the library's header record (`SCHLIB-FORMAT.md`). It is written when the
  library has been loaded (for example by a compile); otherwise Altium Designer writes the id empty.
* For a `.PcbLib` the id is the per-file token of the library's `FileHeader` stream (a Pascal string at offset 44:
  length byte 8, then the 8 letters; `PCBLIB-FORMAT.md` §2.3). It is written when the library has been opened in its
  editor; otherwise Altium Designer writes the id empty, even when the `FileHeader` holds a token. Both forms occur in
  files of every release, and within one package.
* When two document sections would hold the same non-empty id on save (two `.PcbLib` files with equal `FileHeader`
  tokens, both opened; two `.SchLib` files with equal header `UniqueID`; or the same id already written in both
  sections), the first document in package order keeps the id and each later one gets a new 8-letter id that occurs in
  neither file. A PCB project is treated the same way (`PRJPCB-FORMAT.md` §6.3). Empty ids are not duplicates. Altium
  Designer does not write the new id into the library file, so such an id matches no file and a reader MUST NOT rely on
  finding it in the document.
* For a schematic sheet the id equals the `UniqueID` of the sheet header (`PRJPCB-FORMAT.md` §6.3, `SCHDOC-FORMAT.md`
  §3.3).
* A missing document gets an empty id.

### 5.4 `[GeneratedDocument<n>]`

As `PRJPCB-FORMAT.md` §6.4 (`DocumentPath`, `DItemRevisionGUID`). Example: `<folder>\<library>.PcbLib.htm`, a report
generated for a library document.

### 5.5 `[SearchPath<n>]`

`Path`, `IncludeSubFolders` (`1`), as `PRJPCB-FORMAT.md` §6.6: a folder with a file mask (`..\*.*`, `<folder>\*.*`).
They are the model search paths of the package: the compiler looks along them, in order, for model files that are not
documents of the package. Search paths are an optional feature of Altium Designer: the *Search Paths* tab of the project
options is shown only when the advanced setting `UI.ProjectOptions.SearchPaths` is enabled (§5.9). Most packages have no
such section.

### 5.6 `[Generic_IntLibOptions]`

| Key | Value | Meaning |
|---|---|---|
| `OldFormat` | `False` | the *Library Options* tab of the project options (group *Integrated Library Format*, radio buttons *Original* and *Altium Designer*): `False` = format "Altium Designer", `True` = format "Original", the format of Protel DXP 2002 |

The only key of the section. Booleans here are the words `True`/`False`, not `0`/`1`. The section is the only one that
names a feature of library packages (it does not occur in a `.PrjPcb`, `PRJPCB-FORMAT.md` §6.8). It is optional and
comes after or before `[Generic_EDE]` (§4.2). Without it, Altium Designer writes no such section on save, compiles an
`.IntLib` and shows *Altium Designer* selected on the *Library Options* tab.

With `OldFormat=True`, Altium Designer 26 keeps the section as written, but the compile produces **no** `.IntLib`: the
output folder is created and left empty, and the compile command shows a modal *Error* box "Could not create integrated
library `<full path of the .IntLib>`.", while the *Messages* panel reports "Compile successful, no errors found."
With `OldFormat=False` written explicitly the `.IntLib` is written as without the section. So Altium Designer 26
accepts and keeps `OldFormat=True` but does not produce the original format. A writer SHOULD write `False` or leave the
section out.

### 5.7 `[Generic_EDE]`

| Key | Value |
|---|---|
| `OutputDir` | folder (relative, `.`, or absolute) |

Two forms occur: a file with `[Generic_EDE]` and `[Design] OutputPath`, where the two values are normally equal; and a
file with `[Generic_EDE]` but no `OutputPath` key, where `OutputDir` carries the folder. `OutputDir` is a copy of
`OutputPath`: when a package with `OutputPath=<folder>` is saved, Altium Designer adds `[Generic_EDE]` with
`OutputDir=<folder>` (none is added when `OutputPath` is empty), and the IntLib goes to `<folder>`. `[Design]
OutputPath` is the folder of the project options dialog (§7.2). When both are present, `OutputDir` wins: with
`OutputPath=<folder A>` and `OutputDir=<folder B>` the IntLib goes to `<folder B>` and the saved file has
`OutputPath=<folder B>`. `OutputDir` alone (no `OutputPath`) is used and copied to a new `OutputPath` on save.

### 5.8 `[OutputGroup<n>]`

Keys as `PRJPCB-FORMAT.md` §6.9. A library package carries the same output groups as a PCB project, with no content:
every `OutputName<k>` generator is listed, none is enabled for a library, and `OutputDocumentPath<k>` is normally empty.

Output group names, in order of appearance: `Netlist Outputs`, `Simulator Outputs`, `Documentation Outputs`,
`Assembly Outputs`, `Fabrication Outputs`, `Report Outputs`, `Other Outputs`, then (newer releases) `Validation Outputs`
and `Export Outputs`, then (newest releases) `PostProcess Outputs`; 7, 9 or 10 groups. `Description` is empty;
`OutputDefault<k>` is `0`; `OutputVariantName<k>` is empty or `[No Variations]` (a library package has no variants);
`TargetPrinter` is the printer installed on the machine that saved the file, or absent (a writer SHOULD omit it);
`PrinterOptions` and `PageOptions<k>` are the property lists of `PRJPCB-FORMAT.md` §6.9.

NOTE: `[OutputGroup<n>]` sections are probably never edited for a library package, whose *Outputs* menu commands are
unavailable.

A writer that has no reason to write them MAY omit `[OutputGroup<n>]` sections: a package without them is opened,
compiled and saved with ten groups added (§4.3).

### 5.9 Levels, matrix, annotate, class generation, update, comparison, Smart PDF

* `[Modification Levels]`, `[Difference Levels]`: `Type<k>=0|1` as `PRJPCB-FORMAT.md` §6.10. Every value is `1` except
  `Type44` of `[Difference Levels]` (`1` or `0`). The number of keys grows with the release (`[Modification Levels]`
  from `Type55` up to `Type171`, `[Difference Levels]` from `Type66` up to `Type95`), as in PCB projects
  (`PRJPCB-FORMAT.md` §6.10): a library package carries the same level tables as a PCB project. A reader MUST NOT depend
  on the number of keys.
* `[Electrical Rules Check]`: `Type<k>=<level>` as `PRJPCB-FORMAT.md` §6.13, from `Type55` up to `Type167` depending on
  the release, plus `MultiChannelAlternate` and `AlternateItemFail`. The values 0 to 3 are used. Some files have a block
  of 20 kinds set to `0` (not reported) where others have `1`: `Type7` duplicate document numbers, `Type20`–`Type23` bus
  index and type mismatches, `Type26` illegal bus definition, `Type33` duplicate sheet symbol designator,
  `Type44`–`Type48` model location, missing model, duplicate models, missing or wrong model parameter, `Type49`,
  `Type51` port-map pins, `Type52` duplicate implementation, `Type60`–`Type63` signal with no load, no driver, multiple
  drivers, auto-assigned pin, `Type101` missing model editor (`TErrorKind` names, `PRJPCB-FORMAT.md` §6.13 and
  `PRJPCB-FORMAT.md` Appendix A.4). This block is the default table of some releases, also in PCB projects, not a
  library setting. `Type41`, `Type64` and `Type98` are `0`, and `Type59` (single-pin net) is usually `0`.
* **What the options dialog shows for a package.** The dialog is titled *Options for Integrated Library
  <name>.LibPkg* and has five tabs: *Error Reporting*, *Options*, *Library Options*, *Parameters*, *Device Sheets* (no
  *Connection Matrix*, *Class Generation*, *Comparator*, *ECO Generation* or *Multi-Channel* tab, and no *Search Paths*
  tab with the default advanced settings, §5.5). *Error Reporting* lists 25 violation kinds in three groups, with these
  defaults (W warning, E error, F fatal, N no report):
  * *Violations Associated with Components* (17): Component has been deleted W; Component Implementations with invalid
    pin mappings E; Component revision has inapplicable state W; Component revision is Out of Date W; Components
    containing duplicate sub-parts E; Components with duplicate pins W; Duplicate Part Designators E; Extra pin found in
    component display mode W; Generic Component W; Mismatched hidden pin connections E; Mismatched pin visibility E;
    Missing Component Models W; Missing pin found in component display mode W; Sheet Symbol with duplicate entries E;
    Sheet Symbols with duplicated indexes W; Un-Designated parts requiring annotation W; Unused sub-part in component W.
  * *Violations Associated with Others* (6): Duplicated project files W; Fail to add alternate item F; Floating
    Directive Object W; Incorrect link in project variant W; Object not completely within sheet boundaries W; Off-grid
    object W.
  * *Violations Associated with Parameters* (2): Same parameter containing different types E; Same parameter containing
    different values N.

  The file still holds the full `[Electrical Rules Check]` table of a PCB project; the dialog shows only these kinds.
  Which `Type<k>` key each shown kind uses is not specified (§11).
* `[ERC Connection Matrix]`: `L1`…`L17`, as `PRJPCB-FORMAT.md` §6.14, with the default matrix.
* `[Annotate]`, `[PrjClassGen]`, `[LibraryUpdateOptions]`, `[DatabaseUpdateOptions]`, `[Comparison Options]`,
  `[SmartPDF]`: as `PRJPCB-FORMAT.md` §6.15 to §6.19, with the default values.

### 5.10 Sections not written for library packages

See §4.1. A reader MUST ignore, and a re-writer keep, any section it does not know (`PRJPCB-FORMAT.md` §3.4).

### 5.11 What Altium Designer adds on save

On save of a minimal package Altium Designer 26 writes UTF-8 with BOM and CRLF; completes `[Design]` (§5.1), every
`[Document<n>]` (§5.3, with `DocumentUniqueId`), `[Preferences]` (empty GUIDs), ten `[OutputGroup<n>]` (names of §5.8;
layout of `PRJPCB-FORMAT.md` §6.9), `[Modification Levels]` (171 keys), `[Difference Levels]` (95), `[Electrical Rules
Check]` (165 `Type` keys, `Type1` to `Type167` without `Type120` and `Type121` (`PRJPCB-FORMAT.md` §3.5), plus
`MultiChannelAlternate`, `AlternateItemFail`), the 17-row `[ERC Connection Matrix]`, `[Annotate]`, `[PrjClassGen]`,
`[LibraryUpdateOptions]`, `[DatabaseUpdateOptions]`, `[Comparison Options]` and `[SmartPDF]`; and adds no
`[Generic_IntLibOptions]`, no `[SearchPath<n>]`, no `[Parameter<n>]` and no `[Configuration<n>]`. These tables are the
ones of a PCB project of the same release (`PRJPCB-FORMAT.md` §6.10, §6.13). A missing document is kept in the file.

### 5.12 Rare sections

`[HighlightMethod]` (`Zoom`, `Select`, `Filter`, `Graph`, `IncludePower`, `ZoomPrecision`), `[DisplayedObject]` (`Pin`,
`NetLabel`, `Port`, `CrossSheet`, `SheetEntry`, `SheetSymbol`, `Part`, `Component`, `Net`, `Bus`, `Line`),
`[Parameter Manager Custom Column Order]` (one key per schematic library, value a comma list of column names),
`[PCBConfiguration<n>]` (`ReleaseItemId`, `CurrentRevision`, `Name`, `Variant`, `GenerateBOM`),
`[Generic_SimulationProfiles]` (`ActiveProfile`, `ProfileId<n>`, `ProfileName<n>`, `OutputType<n>`,
`ConfigParameters<n>`): as `PRJPCB-FORMAT.md` §6.20, §6.7, §6.8.

---

## 6. Document paths

### 6.1 Forms

`[Document<n>] DocumentPath` takes the forms of `PRJPCB-FORMAT.md` §7.1: a bare file name (`<name>.SchLib`), a path
relative below the package folder (`<folder>\<name>.PcbLib`), a path relative above it (`..\..\<folder>\<name>.PcbLib`),
or an absolute path with drive letter (`<drive>:\<folder>\<name>.IntLib`). The separator is `\`. Letter case of the
extension varies as written by the user (`PcbLib`, `SchLib`, `SCHLIB`, `PCBLIB`) and is kept (`PRJPCB-FORMAT.md` §7.1).
Resolution, missing documents and how Altium Designer rewrites paths on save: `PRJPCB-FORMAT.md` §7.2 to §7.4, and §6.3
below.

### 6.2 Document kinds

Extensions of the `[Document<n>]` paths:

| Extension | Kind |
|---|---|
| `.PcbLib` | PCB library: footprints, 3D models |
| `.SchLib` | schematic library: symbols, with the links to models |
| `.Ckt`, `.Mdl` | SPICE sub-circuit and model files |
| `.Lib` | a SPICE model library |
| `.IntLib` | a compiled integrated library listed as a document (a source to decompile or reference) |
| `.SchDot` | schematic template |
| other (`.md`, `.gitignore`) | other text files (listed as other documents) |

The documents Altium Designer accepts in a library package are schematic libraries, PCB libraries, simulation model and
sub-circuit files and signal integrity models. Every package lists at least one `.SchLib` or `.PcbLib`; a package may
list a single document, a `.SchLib`.

NOTE: SPICE models from `.Lib` libraries are not added to compiled integrated libraries. The schematic library is the
only document that must be in the package.

### 6.3 Resolution and rewriting

Resolution (relative to the package folder, `\` separator, drive-letter and UNC absolute forms) is that of
`PRJPCB-FORMAT.md` §7.2. For a `.LibPkg`, Altium Designer behaves as follows:

* a bare name and `<folder>\<name>.PcbLib` are read relative to the package folder and written back unchanged;
* an absolute path to a document in the package folder (`<package folder>\<name>.SchLib`) is rewritten as the bare name
  `<name>.SchLib` on save;
* a document that does not exist is left out of the package's document list and kept unchanged in the file on save;
* each listed document has the document kind `SCHLIB` or `PCBLIB`;
* a `..\` path (`..\<folder>\<name>.SchLib`) is read and written back unchanged;
* a `/` separator (`<folder>/<name>.PcbLib`) is read (the path is shown with the `/`) and written back with `\`
  (`<folder>\<name>.PcbLib`);
* a document listed twice (two `[Document<n>]` sections with the same path) is listed once; on save the first section
  is completed as usual and the repeated one is written with `DocumentPath` only. A writer MUST NOT list a document
  twice.

The handling of UNC paths in a `.LibPkg` is not specified (§11).

### 6.4 Models outside the package

Model libraries (`.PcbLib` for the footprints that the symbols name) need not be documents of the package. For each
model link the compiler takes the footprint from the first of these sources that holds it (`INTLIB-FORMAT.md` §5.4):

1. the library file that the link names (`ModelDatafile<i>`, `SCHDOC-FORMAT.md` §6.45), when it names one;
2. the `.PcbLib` documents of the package, the first in package order;
3. the libraries in the *Installed* list of the *Libraries Preferences*;
4. the search paths (`[SearchPath<n>]`, §5.5).

A `.PcbLib` that lies in the package folder but is none of these is not used. A document is found by its path, so a
file of the same name elsewhere (for example in the package folder, beside a document `<folder>\<name>.PcbLib`) does
not replace it. A package may therefore list only its `.SchLib`; a typical package lists one `.SchLib` and one
`.PcbLib`.

---

## 7. Compilation and output

### 7.1 The compile

Compiling a package writes `<package name>.IntLib` into the output folder (§7.2); the file is a compound file (first
bytes `D0 CF 11 E0 A1 B1 1A E1`; `INTLIB-FORMAT.md`). A package that lists only the `.SchLib` compiles to the
same library as one that also lists the `.PcbLib` when each footprint is found in the same `.PcbLib` through another
source of §6.4 (for example the library file named by the model link). With `[Generic_IntLibOptions] OldFormat=True` no
`.IntLib` is written (§5.6). The order in which the documents of the package are compiled is not specified. The content of the `.IntLib` and how it is derived from the package are specified
in `INTLIB-FORMAT.md` §4 and §5.

NOTE: The compiler checks that every symbol's model links resolve and that pin maps are consistent; problems are listed
in the *Messages* panel, with the severities of `[Electrical Rules Check]`.

### 7.2 Output folder

The folder is `[Generic_EDE] OutputDir` when that key is present, otherwise `[Design] OutputPath`; empty means
`Project Outputs for <package name>` below the package folder (`Project Outputs for <package name>\<package name>.IntLib`).
A relative `OutputPath=<folder>` is relative to the package folder and the IntLib goes to `<folder>\<name>.IntLib`. An
absolute `OutputPath` below the package folder is used and rewritten relative on save (`<package folder>\<folder>` →
`<folder>`, also in the added `OutputDir`). The handling of an absolute folder outside the package folder is not
specified (§11). `[Generic_EDE] OutputDir` takes precedence over `OutputPath` (§5.7). With
`[Generic_IntLibOptions] OldFormat=True` no `.IntLib` is written (§5.6).

### 7.3 After the compile

`[Design] OpenOutputs=1` is the *Open outputs after compile* option of the *Options* tab. It is a project setting, not
part of the `.IntLib`: readers MUST NOT treat it as an output-format field.

For a library package with `OpenOutputs=1` (the default), compiling installs the compiled library: it is added to the
*Installed* tab of the *Libraries Preferences* dialog and to the *Data Management – File-based Libraries* preferences
page (`INTLIB-FORMAT.md` §5.7). With `OpenOutputs=0` the compiled library is not installed.

---

## 8. Projects panel model (what a viewer shows)

Altium Designer 26 shows a package in its *Projects* panel like this (a package of `..\<folder>\<name1>.SchLib`,
`<folder>\<name2>.PcbLib` and `<name3>.SchLib` listed twice):

```
<package name>.LibPkg          (library-package icon)
  Source Documents
    <name1>.SchLib             (shortcut overlay on the icon: the file lies outside the package folder)
    <name2>.PcbLib             (only the file name, not the sub-folder)
    <name3>.SchLib             (a document listed twice is shown once)
```

The documents are listed in package order (§6.3) in one *Source Documents* folder, not grouped by kind, and no
*Libraries*, *Settings* or *Generated* folder is shown for a package that has not been compiled in the session (an old
output folder beside it is ignored). A grouping by kind and a *Libraries* folder for the compiled `.IntLib` are also
described for Altium Designer; a viewer MAY show either. The context menu of the package node starts with *Compile
Integrated Library <name>.LibPkg*.

---

## 9. Writer checklist

### 9.1 Minimum file

A minimum package, which Altium Designer opens, compiles and saves without a message:

```
[Design]
Version=1.0

[Document1]
DocumentPath=<name>.SchLib

[Document2]
DocumentPath=<name>.PcbLib

[Document3]
DocumentPath=<folder>\<other name>.PcbLib
```

Altium Designer accepts this file in UTF-8 without BOM with CRLF line ends, paths relative to the package folder and no
other section, and fills every other key and section with defaults on its next save (§5.11).

### 9.2 Rules

1. Write `[Design]` first, with `Version=1.0` (§1.4); write UTF-8 with BOM and CRLF (§2).
2. Number `[Document<n>]` from 1 without gaps (§3).
3. Write document paths relative to the package folder with `\` (§6).
4. List every source `.SchLib` and every model `.PcbLib` you want in the IntLib, or provide a `[SearchPath<n>]` (§6.4).
5. When re-writing an existing file, keep every section and key you do not change, in place (§3, §4.2).
6. Do not write `[Parameter<n>]`, `[Configuration<n>]` or `[ProjectVariant<n>]`: Altium Designer does not write them in
   a library package (§4.1).
7. Do not write the compiled `.IntLib` or the output folder; Altium Designer creates them on compile.

---

## 10. Reader checklist

1. Check that the file starts with `[` after an optional BOM; reject ZIP and other files (`PRJPCB-FORMAT.md` §2.1).
2. Decode as `PRJPCB-FORMAT.md` §2.2 specifies. Accept CRLF and LF.
3. Parse sections and keys: split at the first `=`, trim key names, keep the first of duplicate sections
   (`PRJPCB-FORMAT.md` §3).
4. Read numbered families from 1 up to the first gap, in number order.
5. Resolve document paths against the package folder (`PRJPCB-FORMAT.md` §7.2); keep missing documents.
6. Do not depend on any key except `[Design] Version` and `[Document<n>] DocumentPath`; tolerate a missing `Version`.
7. Classify documents by extension, case-insensitively (§6.2); ignore document kinds you do not know.
8. Take the output folder from `[Generic_EDE] OutputDir`, else `[Design] OutputPath`, else the default (§7.2).

---

## 11. Unresolved aspects

The following aspects are not determined by this specification.

| Topic | What is undetermined | Section |
|---|---|---|
| UNC paths | How a UNC document path in a `.LibPkg` is resolved and rewritten. | §6.3 |
| Output folder | How an absolute `OutputPath` outside the package folder is handled. | §7.2 |
| Error reporting | Which `[Electrical Rules Check]` `Type<k>` key each violation kind of the *Error Reporting* tab of a package uses. | §5.9 |
| Projects panel | The folders shown for a package after it has been compiled. | §8 |
| Model lookup | Whether the compiler goes on to the other model sources when the library file named by a link does not hold the footprint; the order among several installed libraries that hold it (`INTLIB-FORMAT.md` §10). | §6.4 |
| Project sections | Whether Altium Designer uses `[Parameter<n>]`, `[Configuration<n>]` or `[ProjectVariant<n>]` sections of a library package. | §4.1 |
| Compile order | The order in which the documents of a package are compiled. | §7.1 |

---

## Appendix A. Enumerations

None of the integer keys of the sections specific to library packages is an enumeration. The enumerations of the sections
shared with `.PrjPcb` (error levels, connection codes, variation kinds) are in `PRJPCB-FORMAT.md` Appendix A.

## Appendix B. Glossary

* **Library package** (Integrated Library Package, `.LibPkg`): a project that lists the source libraries and models of an integrated library.
* **IntLib**: the compiled integrated library: one file with the symbols, footprints, models and parameters of the package.
* **Source document**: a `[Document<n>]` of the package.
* **Package order**: the order of `[Document<n>]` by n.
* **Model search path**: a `[SearchPath<n>]` folder in which the compiler looks for models that are not documents.

## Licence

MIT License

Copyright (c) 2026 the LIBPKG-FORMAT contributors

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
