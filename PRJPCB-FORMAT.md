# Altium Designer `.PrjPcb` File Format Specification (unofficial)

Version 0.10 (draft)

**Origin of the information.** This specification is based on publicly available information and on analysis of
project files saved by Altium Designer. No Altium program code was decompiled or examined.

**Status.** Unofficial draft. Not produced, endorsed or reviewed by Altium. Altium, Altium Designer, CircuitMaker and
Protel are trademarks of Altium LLC and its affiliates, used here only to identify the file format. Provided as is,
without warranty: it may be incomplete or wrong, and later versions of Altium Designer may change the format.

**Licence.** MIT License, Copyright (c) 2026 the PRJPCB-FORMAT contributors; full text in the Licence section at the end.

## Contents

1. Introduction
2. Container and text encoding
3. INI grammar
4. Value encoding
5. Document model
6. Section reference (6.1 … 6.20)
7. Document paths
8. Companion files
9. Projects panel model (what a viewer shows)
10. Writer checklist
11. Reader checklist
12. Unresolved aspects

Appendix A. Enumerations · Appendix B. Glossary · Licence

---

## 1. Introduction

### 1.0 Scope

This document specifies the `.PrjPcb` PCB project file of Altium Designer: its text encoding, its INI grammar, every
section and key family found in files saved by Altium Designer, how document paths are written and resolved, and the
companion files `.PrjPcbStructure` and `.PrjPcbVariants`. Its purpose is interoperability: to allow independently
developed software to list a project's documents, find its top sheet and PCB documents, its variants and parameters,
and to write project files that Altium Designer opens. It describes the data in the files only, not the Altium Designer
program.

§2–§5 apply to every reader and writer; §6 is the per-section reference; §7 defines document paths; §8 the companion
files; §9 what a viewer needs to show a project the way Altium Designer's *Projects* panel does; §10 and §11 collect
the requirements for writers and readers; §12 lists the aspects of the format that are not yet determined.

The documents a project lists are separate files with their own formats: schematic sheets (`SCHDOC-FORMAT.md`), PCB
documents (`PCBDOC-FORMAT.md`), schematic, PCB and integrated libraries (`SCHLIB-FORMAT.md`, `PCBLIB-FORMAT.md`,
`INTLIB-FORMAT.md`), output jobs (`OUTJOB-FORMAT.md`), ActiveBOM documents (`BOMDOC-FORMAT.md`), Draftsman documents
(`PCBDWF-FORMAT.md`), harness definitions (`HARNESS-FORMAT.md`), layer stacks (`STACKUP-FORMAT.md`), CAM documents
(`CAM-FORMAT.md`) and rule files (`RUL-FORMAT.md`); §9.1 lists them by extension. This document refers to them only
where the project depends on their content (the sheet hierarchy, §9.3). Library packages (`.LibPkg`,
`LIBPKG-FORMAT.md`) are project files in the grammar of this document; project groups (`.DsnWrk`, `.PrjGrp`,
`PRJGRP-FORMAT.md`) list projects.

### 1.1 Overview

A `.PrjPcb` file is a Windows INI text file. It holds no design data of its own: it lists the documents that make up
the project (schematic sheets, PCB documents, libraries, output job files and others) by path, and stores project-level
settings (net identifier scope, annotation, error levels, output settings, variants, parameters).

```
[Design]
Version=1.0
HierarchyMode=0
...
[Document1]
DocumentPath=<top sheet>.SchDoc
...
[Document2]
DocumentPath=<folder>\<sheet>.SchDoc
...
[Document3]
DocumentPath=<board>.PcbDoc
...
[ProjectVariant1]
Description=<variant name>
...
```

The order of the sheets in the hierarchy is not stored in the `.PrjPcb`: Altium Designer derives it by compiling the
project (from the sheet symbols on the sheets) and caches the result in the companion file `.PrjPcbStructure` (§8.1).

Altium Designer uses the same INI layout for other project kinds (e.g. `.PrjScr` script projects; see
`PRJGRP-FORMAT.md` §7); only `.PrjPcb` is in scope.

### 1.2 Conventions

**Requirement keywords.** The key words MUST, MUST NOT, REQUIRED, SHALL, SHALL NOT, SHOULD, SHOULD NOT, RECOMMENDED,
MAY and OPTIONAL are to be interpreted as described in RFC 2119.

**Informative notes.** Paragraphs and table cells beginning "NOTE:" are informative, as is any statement qualified
by "probably"; they describe a probable interpretation that is not part of the specification.

**Normative references.** RFC 2119; `SCHDOC-FORMAT.md`, `PCBDOC-FORMAT.md`, `SCHLIB-FORMAT.md`, `PCBLIB-FORMAT.md` and
`LIBPKG-FORMAT.md` for the document content a project depends on (§6.3, §8.2, §9.3).

**Citations.** Other specifications of this set are cited by file name, e.g. `SCHDOC-FORMAT.md` §6.1.

**Altium-written files.** "Altium-written" excludes files modified by other tools after Altium Designer saved them.
Such files can be recognised by spaces around `=` on every line (§3.3).

**Notation.** `[Name]` is a section header. `<n>` in a section or key name stands for a decimal number written without
leading zeros, starting at 1 unless stated otherwise (`[Document<n>]` = `[Document1]`, `[Document2]`, …). A *key family*
is a set of keys that differ only in such a number (`OutputType<k>`). In examples, a name in angle brackets
(`<sheet>.SchDoc`) is a placeholder.

### 1.3 Conformance

* A **conforming reader** MUST read every project file that follows §2–§7 and MUST follow §11.
* A **conforming writer** MUST produce files that follow §2–§7 and §10. The minimum content is defined in §10.1. A
  writer SHOULD write the sections and keys Altium Designer writes, in its order (§5.2), so that its files compare
  cleanly with files re-saved by Altium Designer.

### 1.4 Versions

`[Design] Version` is `1.0` in every Altium-written file. There is no other version marker; files from Altium
Designer 6 to Altium Designer 26 use the same grammar and differ only in the keys present. Newer releases add keys to
existing sections and add sections (e.g. `CrossRef*`, `ConstraintManagerFlow`, `IsVirtualBomDocumentRemoved` in
`[Design]`); a reader MUST NOT depend on the presence of any key except `[Design] Version` and
`[Document<n>] DocumentPath` (§11).

Altium Designer 26 shows an error message box when `Version` is missing ("Unrecognized Project File Version:") or not
`1.0` (for example `1.1` or `2.0`), then loads the project anyway and writes `Version=1.0` on the next save. The box is
titled *Error*, has only an *OK* button, and names the value read: "Unrecognized Project File Version:1.1",
"Unrecognized Project File Version:2.0". After *OK* the project opens with its documents; closing it without saving
leaves the file unchanged. With such a version Altium Designer also adds a virtual `ActiveBOM.VirtualBOM` document to
the project, unless `[Design] IsVirtualBomDocumentRemoved=1`. With `Version=1.0` there is no message and no added
document (§10.1).

---

## 2. Container and text encoding

### 2.1 File

The project is one text file with the extension `.PrjPcb` (any letter case: `.PrjPCB`, `.PRJPCB` occur). It is not a
compound file and has no binary header.

Files named `.PrjPcb` that are **not** project files: ZIP archives (local history backups, named `<name>.~(<n>).PrjPcb`
in a history folder beside the project), and files under version control that hold merge-conflict markers or
large-file-storage pointers. A reader MUST check that the text starts with `[` after an optional BOM (§11).

### 2.2 Character encoding and BOM

| First bytes | Encoding |
|---|---|
| `EF BB BF` | UTF-8; the BOM is not part of the text |
| anything else | the ANSI code page of the reading machine (cp1252 on Western systems) |

* Altium Designer 26 writes **UTF-8 with BOM** on every save, whatever encoding the loaded file had.
* A file without BOM is read in the ANSI code page even when its bytes are valid UTF-8: a UTF-8 file without BOM loses
  every non-ASCII character to mis-decoding (`ä` becomes `Ã¤`, and a document path with `ä` no longer resolves).
* Files without BOM, written by older releases, hold text in the ANSI code page of the writing machine (for example
  cp1252 or GBK). Valid UTF-8 without BOM is rare. No UTF-16 project file is known.

Readers MUST decode as UTF-8 when the BOM is present. Without BOM the encoding is not stored: a reader SHOULD decode the
text as UTF-8 when the bytes are valid UTF-8, and otherwise in the ANSI code page (cp1252, or a code page chosen by the
user). ASCII text decodes the same either way. This differs from Altium Designer, which reads valid UTF-8 without BOM in
the ANSI code page (above); a reader that must show exactly what Altium Designer shows MAY decode every file without BOM
in the ANSI code page. Writers MUST write UTF-8 with BOM.

This reader rule applies to the other text files of this set that are read without BOM: project groups
(`PRJGRP-FORMAT.md` §2.2), output jobs (`OUTJOB-FORMAT.md` §2.2), BOM documents (`BOMDOC-FORMAT.md` §2.2) and
library packages (`LIBPKG-FORMAT.md` §2).

### 2.3 Line ends

Altium Designer writes CRLF. It reads LF-only files without complaint. Files that have passed through version-control
systems may use LF. Readers MUST accept CR LF, LF and mixed line ends. Writers SHOULD write CRLF.

---

## 3. INI grammar

### 3.1 Lines

A file is a sequence of lines (§2.3). Each line is one of:

| Line | Form | Meaning |
|---|---|---|
| section header | `[` name `]` | starts a section; the name is everything between the brackets |
| key line | key `=` value | a key of the current section; split at the **first** `=`, so values may contain `=` |
| blank | empty | ignored; Altium writes one blank line after each section |

Other lines (no `=`, not a header) do not occur in Altium-written files; readers SHOULD ignore them. There are no
comment lines and no line continuation. Values are not quoted: everything after the first `=` up to the line end is
the value, including trailing spaces (Altium writes values such as `DesignItemId= ` with a trailing space inside
property lists, §4.4).

### 3.2 Names and letter case

* Section names and key names are written in a fixed letter case.
* Section names are case-sensitive for the document list: a `[document1]` section is not a document to Altium
  Designer (it is kept unchanged on save, and no keys are added to it), and a `documentpath=` key is not a
  `DocumentPath` (the save adds `DocumentPath=.`). The Projects panel shows no document for a lowercase
  `[document<n>]` section; a reader MUST NOT list one.
* Writers MUST use the letter case of this document. Readers SHOULD match section and key names exactly; a lenient
  reader MAY match case-insensitively (no Altium-written file differs). The rule applies to library packages too
  (`LIBPKG-FORMAT.md` §3); output jobs differ (`OUTJOB-FORMAT.md` §10.3).
* The variant key `UniqueID` is spelled `UniqueID` or `UniqueId`; readers MUST accept both (§6.12).

### 3.3 White space

Altium Designer writes no space around `=`. It reads `Key = Value` (spaces on both sides) and re-saves it as
`Key=Value`. Files that write every key with spaces around `=` were written by another tool. Readers MUST trim spaces
and tabs from key names and SHOULD trim leading spaces from values, except where a value is known to start with a
space (none is).

### 3.4 Order, duplicates and unknown content

* Sections can appear in any order; Altium identifies them by name, not position (`[Document2]` before
  `[Document1]` loads as Document1, Document2).
* Within a section, Altium-written files always use the key order of §6. Readers SHOULD accept keys in any order;
  whether Altium Designer does is not specified (§12).
* A duplicated section: the first one is used and the second is dropped on save. Duplicate keys within a section do
  not occur; readers SHOULD use the first.
* Altium keeps sections and keys it does not know when it re-saves a project, in their place (an unknown section,
  unknown keys in `[Design]` and `[Document<n>]`). It adds known keys that are missing (e.g. `DocumentUniqueId=` in
  each `[Document<n>]`, `UniqueId=` in a `[ProjectVariant<n>]`) and rewrites the values of the keys it knows (§7.4).

### 3.5 Numbered sections

Families of sections (`[Document<n>]`, `[GeneratedDocument<n>]`, `[Configuration<n>]`, `[OutputGroup<n>]`,
`[ProjectVariant<n>]`, `[Parameter<n>]`, …) are numbered from 1 without gaps.

Altium Designer reads a family by counting up from 1 and **stops at the first missing number** (documents 1, 2, 4 →
documents 1 and 2 are loaded; variants 1, 3 → variant 1). Sections after the gap are kept in the file on save but are
not part of the project. Readers MUST follow the same rule to show what Altium shows; a reader MAY warn about sections
after a gap. Writers MUST number each family from 1 without gaps.

The order of the members of a family is the **number order**, not the order in the file (§3.4).

Key families inside a section (`OutputType<k>`, `Variation<k>`, `Type<k>`, …) are numbered from 1; where a count key
exists (`VariationCount`, `ParameterCount`, …) it gives the number of members (§6). `[Electrical Rules Check]` has a
gap: Altium Designer writes no `Type120` and no `Type121`, so a file with keys above `Type121` runs `Type1` to
`Type119`, then `Type122` onwards. Readers MUST read the `Type<k>` keys of `[Electrical Rules Check]`,
`[Modification Levels]` and `[Difference Levels]` by their number and MUST NOT stop at a gap there.

In the other key families Altium Designer reads from the first number (1; 0 for `ComparisonOptions<k>`) up to the
first missing number, as for sections and as in an output job (`OUTJOB-FORMAT.md` §10.3): output generators 1, 2, 4 →
generators 1 and 2. Where a count key exists, it reads at most that many members, and a family whose count key is
absent has no members. `ParamVariation<k>` is the exception: Altium Designer reads `ParamVariationCount` members and
skips missing numbers. On save Altium Designer writes the members it read, numbered without gaps, and sets the count key
to their number; keys after a gap that it does not overwrite stay in the file but are not part of the project. Readers
MUST follow the same rule to show what Altium shows. Whether `OutputJobFileName<k>` follows it is not specified (§12).
Writers MUST number every key family without gaps and MUST write count keys equal to the number of members.

---

## 4. Value encoding

### 4.1 Booleans

`1` = true, `0` = false in most sections. `[Generic_SmartPDF]` and `[Generic_SmartPDFSettings]` write `-1` for true and
`0` for false. `[Comparison Options]` and `[SmartPDF]` property lists use `True`/`False` and `-1`/`0` (§4.4). Readers
SHOULD treat any non-zero integer and `True` (any case) as true.

### 4.2 Integers and enumerations

Decimal, optionally negative (`AnnotateOrder=-1`). Enumerated keys store the ordinal of an enumeration (Appendix A).
A few keys store an enumeration **name** instead: `FSMCodingStyle=eFMSDropDownList_OneProcess`,
`ClassGenNCAutoScope=None`, `AnnotateScope=All`. `UserID` is hexadecimal with a `0x` prefix (`0xFFFFFFFF`).

### 4.3 Strings, GUIDs and identifiers

* Strings are written as they are, without quoting or escaping. An empty value is an empty string.
* GUIDs are written without braces in 8-4-4-4-12 form. Files of earlier releases mostly use upper case
  (`ABCDEF01-2345-6789-ABCD-EF0123456789`); Altium Designer 26 writes new variant and variation `UniqueId`s in lower
  case (`abcdef01-2345-6789-abcd-ef0123456789`). Readers MUST compare GUIDs case-insensitively.
* `DocumentUniqueId` and the components of variant `UniqueId` paths are identifiers of 8 upper-case letters, the form
  of schematic `UniqueID`s (`SCHDOC-FORMAT.md` §5.6): A–Z, but only A–Y in sheets of the earliest eras. Other strings
  occur; readers MUST accept any string.
* Colours in `[NetInfos]` use Delphi colour names (`clWhite`).

### 4.4 Property lists

Some values are themselves property lists, in the record syntax of the schematic format: `Key=Value` pairs joined by
`|` (`Record=PrinterOptions|Copies=1|Duplex=1|…`, `Designator=R1|UniqueId=\ABCDEFGH|Kind=1|AlternatePart=`). A list
MAY start with `Record=<kind>`. Empty values inside a list are written as one space in some lists (`DesignItemId= `)
and as nothing in others (`AlternatePart=`); readers MUST trim values inside property lists. How a `|` inside a value
is encoded is not specified (§12).

### 4.5 Paths

File paths use `\` as the folder separator; Altium rewrites `/` to `\` on save. Relative paths are relative to the
folder that holds the `.PrjPcb` file. §7 gives the full rules.

---

## 5. Document model

### 5.1 Sections

| Section | Content | Occurrence |
|---|---|---|
| `[Design]` | project options | always |
| `[Preferences]` | managed preferences link | Altium Designer 15 and later |
| `[Document<n>]` | the project's documents, in order | 0…n |
| `[GeneratedDocument<n>]` | output files listed under *Generated* | 0…n |
| `[DeviceSheet<n>]`, `[DeviceSheetFolder<n>]` | device sheets and their folders | rare |
| `[SearchPath<n>]` | library search paths | rare |
| `[Parameter<n>]` | project parameters | 0…n |
| `[Configuration<n>]` | configurations (sources, assembly, fabrication) | 1…n |
| `[PCBConfiguration<n>]` | older form of PCB configurations | rare |
| `[Generic_<tool>]` | settings of individual tools | 0…n |
| `[OutputGroup<n>]` | output generators (netlists, prints, fabrication, reports) | 1…n |
| `[Modification Levels]`, `[Difference Levels]` | ECO and comparison switches | always |
| `[Electrical Rules Check]`, `[ERC Connection Matrix]` | error levels and connection matrix | always |
| `[Annotate]` | annotation options | always |
| `[PrjClassGen]` | class generation options | always |
| `[LibraryUpdateOptions]`, `[DatabaseUpdateOptions]` | update-from-library options | always |
| `[Comparison Options]` | comparator matching | always |
| `[SmartPDF]` | Smart PDF page setup | usually |
| `[ProjectVariant<n>]` | assembly variants | 0…n |
| `[Parameter<v>_<k>]` | parameters of variant v−1 | 0…n |
| `[NetInfos]`, `[Release]`, `[ProjectReleaseNamings]`, `[ManagedOutputJobs<n>]`, `[DiffPairSuffix<n>]`, `[HighlightMethod]`, `[DisplayedObject]`, `[ToDoManager]`, `[Parameter Manager Custom Column Order]`, `[Variant<n>]` | rare options (§6.20) | rare |

There is no `[ChannelDesignatorFormat]` section and no `[ErrorLevel…]` section: the channel designator format is the
`[Design]` key `ChannelDesignatorFormatString` (§6.1), and error levels are the `Type<n>` keys of
`[Electrical Rules Check]` (§6.13).

### 5.2 Section order written by Altium

Altium Designer writes the sections of a new project in this order:

`[Design]`, `[Preferences]`, `[Document<n>]`…, `[GeneratedDocument<n>]`…, `[Parameter<n>]`…, `[Configuration<n>]`…,
`[Generic_…]`…, `[OutputGroup<n>]`…, `[Modification Levels]`, `[Difference Levels]`, `[Electrical Rules Check]`,
`[ERC Connection Matrix]`, `[Annotate]`, `[PrjClassGen]`, `[LibraryUpdateOptions]`, `[DatabaseUpdateOptions]`,
`[Comparison Options]`, `[SmartPDF]`, then `[ProjectVariant<n>]` and `[Parameter<v>_<k>]` sections and the rare
sections. The position of the rare sections relative to each other and to the variant sections is not specified.

When it re-saves an existing file it keeps the file's own order (§3.4).

### 5.3 What is stored where

| Information | Where | § |
|---|---|---|
| list of documents and their order | `[Document<n>]` `DocumentPath` | 6.3, 7 |
| PCB document(s) | `[Document<n>]` whose path ends in `.PcbDoc` | 9.4 |
| top sheet, sheet hierarchy | not stored; derived from the sheets (§9.3); cached in `.PrjPcbStructure` | 8.1, 9.3 |
| sheet numbers | not stored in the project; in `.PrjPcbStructure` and the sheets | 8.1 |
| net identifier scope | `[Design] HierarchyMode` | 6.1 |
| variants and the current variant | `[ProjectVariant<n>]`, `[Design] CurrentVariant` | 6.12 |
| alternate-part symbols of variants | `.PrjPcbVariants` | 8.2 |
| how not-fitted and varied components are drawn | not stored in the project; per-user preferences | 9.7 |
| project parameters | `[Parameter<n>]` | 6.11 |
| output files listed in the project | `[GeneratedDocument<n>]` | 6.4 |

---

## 6. Section reference

Each table lists the keys in the order Altium Designer writes them. Keys that occur only in some files are marked
"optional" or "rare". Meanings follow Altium Designer's option names.

### 6.1 `[Design]`

| Key | Value | Meaning |
|---|---|---|
| `Version` | `1.0` | file format version (§1.4) |
| `HierarchyMode` | 0–4 | net identifier scope (Appendix A.1). Absent in some old files: treat as 0 |
| `ChannelRoomNamingStyle` | 0–4 | room naming style for multi-channel designs |
| `ReleasesFolder` | path | releases folder |
| `ChannelDesignatorFormatString` | text with `$` macros, default `$Component_$RoomName` | designator format for multi-channel designs |
| `ChannelRoomLevelSeperator` | text, default `_` | separator of room levels (spelling as written) |
| `OpenOutputs` | 0/1 | open outputs after generation |
| `ArchiveProject`, `TimestampOutput`, `SeparateFolders` | 0/1 | output options |
| `TemplateLocationPath` | path | |
| `PinSwapBy_Netlabel`, `PinSwapBy_Pin` | 0/1 | pin swap options |
| `AllowPortNetNames`, `AllowSheetEntryNetNames`, `AppendSheetNumberToLocalNets` | 0/1 | netlist options |
| `NetlistSinglePinNets` | 0/1 | |
| `DefaultConfiguration` | name of a `[Configuration<n>]` (`Sources` in new projects, `Default Configuration` in older ones, may be empty) | default configuration |
| `UserID` | `0xFFFFFFFF` | |
| `DefaultPcbProtel`, `DefaultPcbPcad` | 0/1 | default PCB type |
| `ReorderDocumentsOnCompile` | 1 | see §9.2 |
| `NameNetsHierarchically`, `PowerPortNamesTakePriority` | 0/1 | net naming options |
| `AutoSheetNumbering` | 0/1 | 1: number the sheets automatically, shown as `[n]` in the Projects panel; 0: the panel shows no numbers and `.PrjPcbStructure` takes each sheet's own `SheetNumber` parameter (§8.1, §9.2) |
| `AutoCrossReferences`, `NewIndexingOfSheetSymbols` | 0/1 | |
| `PushECOToAnnotationFile` | 0/1 | |
| `DItemRevisionGUID` | GUID or empty | managed item revision |
| `ReportSuppressedErrorsInMessages` | 0/1 | |
| `FSMCodingStyle`, `FSMEncodingStyle` | enumeration names | state-machine options (FPGA) |
| `IsProjectConflictPreventionWarningsEnabled` | 0/1 | |
| `ConstraintManagerFlow` | 0/1 | the project uses the Constraint Manager |
| `IsVirtualBomDocumentRemoved` | 0/1 | 1: Altium Designer does not add the virtual ActiveBOM document to the project (§1.4) |
| `OutputPath` | path, may be empty | output folder (default `Project Outputs for <project name>`, §7.5) |
| `LogFolderPath` | path | |
| `ManagedProjectGUID`, `LinkedManagedProjectGUID`, `VaultGUID`, `ItemGUID`, `ReleaseVaultGUID`, `ReleaseVaultName` | GUID / text | Workspace (server) project links |
| `IncludeDesignInRelease` | 0/1 | |
| `CrossRefSheetStyle`, `CrossRefLocationStyle`, `CrossRefPorts`, `CrossRefCrossSheets`, `CrossRefSheetEntries`, `CrossRefFollowFromMainSettings` | integers | cross-reference options |
| `CurrentVariant` | a variant `Description` | the current variant (optional); absent = no variations |
| `Template` | path or `dxp://` URL | project template the project was created from (optional) |
| `XNetsSourceDestinationPrefixes`, `XNetsDiscretesPrefixes` | text | xSignal options (optional) |

When the keys are missing, Altium Designer gives a project `AutoSheetNumbering=0`, `AutoCrossReferences=0`,
`NewIndexingOfSheetSymbols=0` and `IsProjectConflictPreventionWarningsEnabled=1` on save. A library package differs: a
missing `AutoCrossReferences` is not added (`LIBPKG-FORMAT.md` §5.1).

### 6.2 `[Preferences]`

`PrefsVaultGUID`, `PrefsRevisionGUID`: GUIDs of managed preferences, usually empty.

### 6.3 `[Document<n>]`

One section per project document, in project order (§3.5, §9.2).

| Key | Value | Meaning |
|---|---|---|
| `DocumentPath` | path (§7) | the document |
| `AnnotationEnabled` | 0/1 | include in annotation |
| `AnnotateStartValue` | integer | |
| `AnnotationIndexControlEnabled` | 0/1 | |
| `AnnotateSuffix` | text | |
| `AnnotateScope` | `All`, … | |
| `AnnotateOrder` | integer, −1 = default | |
| `DoLibraryUpdate`, `DoDatabaseUpdate` | 0/1 | include in update-from-library |
| `ClassGenCCAutoEnabled`, `ClassGenCCAutoRoomEnabled` | 0/1 | component class generation for the sheet |
| `ClassGenNCAutoScope` | `None`, … | net class generation scope |
| `DItemRevisionGUID` | GUID or empty | |
| `GenerateClassCluster` | 0/1 | |
| `DocumentUniqueId` | 8 letters or empty | the document's own 8-letter id, by kind (below). Altium Designer adds it to every document section on save, keeps it as written even when it does not match the document (except a duplicate, below), and does not use it to find a moved document |
| `AnnotationIgnoreSelected` | 0/1 | rare |

The same keys are written for every document kind, not only for schematic sheets. Rare keys: `AnnotationStartValue`,
`DesignatorManagerEnabled`, `UniqueId`, `DocumentType`.

Where `DocumentUniqueId` holds 8 letters, it is the id the document itself stores:

| Document kind | Id stored in the document |
|---|---|
| `.SchDoc` | `UniqueID` (older files: `UNIQUEID`) of the header record of `FileHeader` (`SCHDOC-FORMAT.md` §3.3) |
| `.PcbDoc` | `UNIQUEID` of the `Board6` record (`PCBDOC-FORMAT.md` §5.6) |
| `.PcbLib` | the token of the `FileHeader` stream (`PCBLIB-FORMAT.md` §2.3; `LIBPKG-FORMAT.md` §5.3) |
| `.SchLib` | `UniqueID` of the library header (`LIBPKG-FORMAT.md` §5.3) |

A section may name an id that the document does not hold (an id written in the file is kept as it is). Library
documents often have an empty id. When Altium Designer adds a missing id on save, it writes the document's own id only
for a document it has loaded (opened or compiled); for any other document it writes the key empty.

When two document sections would hold the same non-empty id on save (two documents that store the same id, or the same
id already written in both sections), the first document in project order keeps the id and each later one gets a new
8-letter id that matches neither document. Library packages are treated the same way (`LIBPKG-FORMAT.md` §5.3). Empty
ids are not duplicates. The new id is not written into the document.

### 6.4 `[GeneratedDocument<n>]`

| Key | Value |
|---|---|
| `DocumentPath` | path of an output file, usually in the output folder (`Project Outputs for <project name>`, §7.5) |
| `DItemRevisionGUID` | GUID or empty |

Generated documents are outputs (Gerber, drill, reports, BOM, PDF) that Altium added to the project when it generated
them; they appear under *Generated* in the Projects panel. A path may be an `https://` URL of a cloud-synchronised
folder: readers MUST NOT assume a file path.

### 6.5 `[DeviceSheet<n>]` and `[DeviceSheetFolder<n>]`

`[DeviceSheet<n>]`: `DocumentPath` (a sheet, often in a managed-sheets folder named by a GUID), `ClassGenCCAutoEnabled`,
`ClassGenCCAutoRoomEnabled`, `ClassGenNCAutoScope`, `GenerateClassCluster`. Device sheets are reusable sheets
referenced by sheet symbols; they are part of the hierarchy but not project documents.
`[DeviceSheetFolder<n>]`: `Path`, `IncludeSubFolders` (0/1).

### 6.6 `[SearchPath<n>]`

`Path` (a folder with a file mask, e.g. `<folder>\*.*`), `IncludeSubFolders` (0/1). Library search paths of older
releases.

### 6.7 `[Configuration<n>]`

| Key | Value |
|---|---|
| `Name` | `Sources`, `Default Configuration`, `Assembly`, `Fabrication`, user names |
| `ParameterCount` | integer |
| `ConstraintFileCount` | integer; `ConstraintFilePath<k>` per file |
| `ReleaseItemId` | text |
| `Variant` | `[No Variations]` or a variant `Description` |
| `OutputJobsCount` | integer; `OutputJobFileName<k>`, `DocumentReferenceClass<k>` per output job |
| `ContentTypeGUID` | GUID |
| `ConfigurationType` | `Source`, `Assembly`, `Fabrication`, `Custom`, or empty |
| `CurrentRevision`, `GenerateBOM`, `LocalReleaseTarget` | rare |
| `VaultGUID<k>`, `VaultHRID<k>`, `ItemGUID<k>`, `ItemHRID<k>`, `RevisionGUID<k>`, `RevisionHRID<k>`, `Cached_*<k>` | managed output job links (rare) |

`OutputJobFileName<k>` names an output job file (`OUTJOB-FORMAT.md`) assigned to the configuration (see also
`OUTJOB-FORMAT.md` §9.3); an output job names a configuration by its `Name` in `CurrentConfigurationName`
(`OUTJOB-FORMAT.md` §8.3).

Every Altium-written file has at least one configuration. `[PCBConfiguration<n>]` (older releases): `ReleaseItemId`,
`CurrentRevision`, `Name`, `Variant`, `GenerateBOM`, `OutputJobFileName<k>`.

### 6.8 `[Generic_<tool>]`

Settings saved by individual tools under their own name: `Generic_EDE` (`OutputDir`), `Generic_SmartPDF`,
`Generic_SmartPDFSettings` (Smart PDF wizard, booleans as `-1`/`0`), `Generic_SimulationProfiles`,
`Generic_SignalIntegrity*`, `Generic_SCH`, `Generic_PCB`, `Generic_ScriptingSystem`, `Generic_CoDesigner Mechatronic
Panel` and others. Readers that do not use them MUST keep them unchanged when re-writing a file (§10).
`[Generic_IntLibOptions]` does not occur in a `.PrjPcb`; it is a section of library packages (`LIBPKG-FORMAT.md` §5.6).

### 6.9 `[OutputGroup<n>]`

One section per output group (Netlist Outputs, Simulator Outputs, Documentation Outputs, Assembly Outputs,
Fabrication Outputs, Report Outputs, …).

| Key | Value |
|---|---|
| `Name`, `Description` | text |
| `TargetPrinter` | printer name |
| `PrinterOptions` | property list `Record=PrinterOptions\|Copies=…\|Duplex=…\|TrueTypeOptions=…\|Collate=…\|PrintJobKind=…\|PrintWhat=…` |
| `OutputType<k>`, `OutputName<k>`, `OutputDocumentPath<k>`, `OutputVariantName<k>`, `OutputDefault<k>` | one output generator k |
| `OutputEnabled<k>` | 0/1 (newer files) |
| `PageOptions<k>` | property list (`Record=PageOptions\|…`) of print outputs |
| `Configuration<k>_Name<j>`, `Configuration<k>_Item<j>` | option j of output k (name, property-list value) |

There is no count key: the output generators are numbered from 1 without gaps (§3.5). Altium Designer adds the default
output generators of a standard output group that the group lacks after those it read. `OutputType<k>` takes the tokens of
`OUTJOB-FORMAT.md` Appendix A.1; project files also hold `BOM_ReportManufacturing` and `BOM_ReportCompare`, which are
not known in output jobs.

An output job's single `[OutputGroup1]` (`OUTJOB-FORMAT.md` §6.2–§6.4) has the keys above and further keys that the
output groups of a project file never hold: the medium keys, `TargetOutputMedium`, `VariantName`, `VariantScope`,
`CurrentConfigurationName`, `IncludedInRelease`, `OutputCategory<k>`, `OutputEnabled<k>_OutputMedium<j>` and
`PcbPrintPreferences<k>`.

### 6.10 `[Modification Levels]`, `[Difference Levels]`

`Type<k>=0|1`: switches for ECO modification kinds and comparator difference kinds; k runs to at least 171 and 95.
The kinds are the enumerations `TModificationKind` and `TDifferenceKind`.

* `[Difference Levels]` `Type<k>` is the level of `TDifferenceKind` ordinal **k − 1**.
* `[Modification Levels]` `Type<k>` is the level of `TModificationKind` ordinal **k − 1**. For example, setting
  *Add Rooms* to *Ignore Differences* on the *ECO Generation* tab of the project options changes `Type36=1` to
  `Type36=0` (`eModification_AddRoom` is ordinal 35). In that dialog the value is shown as *Generate Change Orders* (1)
  or *Ignore Differences* (0); the list starts with one row with an empty description. The names of the kinds whose
  ordinals exceed 160 are not specified (§12).

### 6.11 `[Parameter<n>]`

| Key | Value |
|---|---|
| `Name` | parameter name |
| `Value` | parameter value |

Project parameters, available to sheets as special strings (`=Name`). Altium Designer keeps them on save. No count
key; numbered from 1 (§3.5).

### 6.12 `[ProjectVariant<n>]` and `[Parameter<v>_<k>]`

| Key | Value |
|---|---|
| `UniqueID` or `UniqueId` | GUID; added on save when missing (written empty); a new variant gets a lower-case GUID (§4.3) |
| `Description` | the variant name shown to the user |
| `AllowFabrication` | 0/1 |
| `ParameterCount` | number of variant parameters |
| `VariationCount` | number of `Variation<k>` keys |
| `Variation<k>` | property list: `Designator=<designator>\|UniqueId=<path>\|Kind=<kind>\|AlternatePart=<part>` + `AltLibLink_*` keys when Kind is 2 |
| `ParamVariationCount` | number of `ParamVariation<k>` keys |
| `ParamVariation<k>` | property list `ParameterName=<name>\|VariantValue=<value>` |
| `ParamDesignator<k>` | designator of the component whose parameter ParamVariation<k> changes |
| `AllowVariationPastMask`, `OverwritePCBFootprint` | 0/1 (rare) |

* `Kind` is a `TVariationKind` ordinal: 0 none (fitted, with parameter variations), 1 not fitted, 2 alternate part
  (Appendix A.3).
* `UniqueId` in a variation is the component's unique-ID path: `\` + the 8-letter `UniqueID` of each sheet symbol on
  the path from the top sheet + `\` + the component's `UniqueID` (`\ABCDEFGH`, `\ABCDEFGH\IJKLMNOP`). A component on a
  child sheet has the path `\<sheet symbol UniqueID>\<component UniqueID>`, a component on the top sheet
  `\<component UniqueID>`. A component used through several sheet symbols has one path per instance.
* `AltLibLink_*` keys describe the alternate part's library link (`AltLibLink_LibIdentifierKind`,
  `AltLibLink_LibraryIdentifier`, `AltLibLink_DesignItemID`, `AltLibLink_Footprint`, …).
* `ParamVariation<k>` and `ParamDesignator<k>` are read by `ParamVariationCount` (§3.5). How Altium Designer assigns a
  parameter variation to a component variation when a variant has several component variations is not specified (§12).
* **Variant parameters** are in sections `[Parameter<v>_<k>]` with `Name` and `Value`, where **v = n + 1** for
  `[ProjectVariant<n>]` and k runs from 1 to its `ParameterCount`. Altium keeps them on save and writes them with the
  same offset: `[ProjectVariant1]` has `[Parameter2_1]`, `[Parameter2_2]`, …. Whether Altium Designer reads them back
  into the variant is not specified (§12).
* Layout written by Altium Designer 26 for new variants: each `[ProjectVariant<n>]` is followed directly by its
  `[Parameter<n+1>_<k>]` sections; keys in the order `UniqueId`, `Description`, `AllowFabrication`, `ParameterCount`,
  `VariationCount`, `Variation<k>`…, then `ParamVariation<k>`/`ParamDesignator<k>` pairs, then `ParamVariationCount`. A
  project parameter added at the same time is written after all variant sections.
* Variants are read from `[ProjectVariant1]` up to the first gap. The variant list order is the number order.
* `[Design] CurrentVariant` names the current variant by its `Description`. The `Description` is the variant's name
  for display.
* With `CurrentVariant` absent, or naming no variant, the base design is current, with no message.
* The Projects panel lists `[No Variations]` (the base design) followed by the variants (§9.5).
* Alternate-part symbol data is not in the project file but in `.PrjPcbVariants` (§8.2).

`[Variant<n>]` (`VariantName`, `Description`) is an older form; its meaning is not specified (§12).

### 6.13 `[Electrical Rules Check]`

`Type<k>=<level>`: the report level of the ERC violation kind with `TErrorKind` ordinal **k − 1**, as a `TErrorLevel`
ordinal (Appendix A.4): 0 no report, 1 warning, 2 error, 3 fatal. k runs to at least 167. Two further keys:
`MultiChannelAlternate`, `AlternateItemFail`.

### 6.14 `[ERC Connection Matrix]`

`L1` … `L17`: 17 rows of 17 letters, each N (no report), W (warning), E (error) or F (fatal). Key `L<i+1>` is the row
of the pin, port or sheet-entry type with `TConnectionCode` ordinal i (Appendix A.5), and letter j + 1 of the row is the
level for a connection to type j; N, W, E, F are the levels 0–3.

The *Connection Matrix* tab of the project options draws only one triangle of the matrix, and changing one cell there
changes both symmetric letters: setting *Input Pin* × *Output Pin* from *No Report* to *Warning* changes letter 3 of
`L1` and letter 1 of `L3` from `N` to `W`. Altium therefore keeps the matrix symmetric, and a writer SHOULD write it
symmetric. When a file holds an asymmetric pair, the compiler uses the letter in the row of the type with the higher
ordinal (the lower triangle: letter i + 1 of row `L<j+1>` for types i < j) and ignores the other letter, whichever
object comes first in the sheet; loading does not rewrite the file. For example, for *Input port* × *Output port* the
level is that of `L10` letter 9, never that of `L9` letter 10. A reader that needs one level per pair SHOULD take the
lower-triangle letter.

### 6.15 `[Annotate]`

`SortOrder`, `SortLocation`, `ReplaceSubparts`, `MatchParameter<k>`/`MatchStrictly<k>` (parameters that keep parts
together, `Comment`, `Library Reference`), `PhysicalNamingFormat`, `GlobalIndexSortOrder`, `GlobalIndexSortLocation`;
per-document overrides `UniqueIDPath<k>`, `DocumentName<k>`, `IsEnabled<k>`, `SelectionScope<k>`, `Order<k>`,
`IndexEnabled<k>`, `IndexStartValue<k>`, `Suffix<k>`.

### 6.16 `[PrjClassGen]`

`CompClassManualEnabled`, `CompClassManualRoomEnabled`, `NetClassAutoBusEnabled`, `NetClassAutoCompEnabled`,
`NetClassAutoNamedHarnessEnabled`, `NetClassManualEnabled`, `NetClassSeparateForBusSections` (0/1).

### 6.17 `[LibraryUpdateOptions]`, `[DatabaseUpdateOptions]`

0/1 switches: `SelectedOnly`, `UpdateVariants`, `UpdateToLatestRevision`, `PartTypes`, and in the library section
`FullReplace`, `UpdateDesignatorLock`, `UpdatePartIDLock`, `PreserveParameterLocations`,
`PreserveParameterVisibility`, `DoGraphics`, `DoParameters`, `DoModels`, `AddParameters`, `RemoveParameters`,
`AddModels`, `RemoveModels`, `UpdateCurrentModels`.

### 6.18 `[Comparison Options]`

`ComparisonOptions<k>` numbered **from 0**: property lists `Kind=<object kind>|MinPercent=…|MinMatch=…|ShowMatch=…|UseName=…|InclAllRules=…`
for Net, Net Class, Component Class, Rule, Differential Pair, Structure Class.

### 6.19 `[SmartPDF]`

`PageOptions`: one property list `Record=PageOptions|CenterHorizontal=True|…|PaperKind=A4|PaperIndex=9`.

### 6.20 Rare sections

| Section | Keys |
|---|---|
| `[NetInfos]` | `Net<k>` = `NetName=…\|NetColor=…` |
| `[Release]` | `ReleaseTarget`, `ReleaseFolderPath`, `ReleaseZipPath` (with `[OutputPath]`, `[ProjectName]` macros) |
| `[ProjectReleaseNamings]` | `ProjectMarco` (spelling as written), `ProjectItemFolderPath`, `ProjectItemHRID`, `Sources`, `Fabrication`, `Assembly`, … |
| `[ManagedOutputJobs<n>]` | `VaultGUID`, `VaultHRID`, `ItemGUID`, `ItemHRID`, `RevisionGUID`, `RevisionHRID`, `Cached_*` |
| `[DiffPairSuffix<n>]` | `Positive`, `Negative` |
| `[HighlightMethod]` | `Zoom`, `Select`, `Filter`, `Graph` (0/1) |
| `[DisplayedObject]` | `Pin`, `NetLabel`, `Port`, `CrossSheet` (0/1) |
| `[ToDoManager]` | `ProjectToDo<k>` = `Name=…\|Document=…\|Category=…\|UID=…` |
| `[Parameter Manager Custom Column Order]` | `<Schematic>` = comma list of column names |

---

## 7. Document paths

### 7.1 Forms

`[Document<n>] DocumentPath` (and the other path keys) take these forms:

| Form | Example |
|---|---|
| file name | `<name>.SchDoc` |
| relative, below the project folder | `<folder>\<name>.SchDoc` |
| relative, above the project folder | `..\<folder>\<name>.PcbLib` |
| absolute with drive letter | `<drive>:\<folder>\<name>.SchLib` |
| UNC | `\\<server>\<share>\<name>.SchLib` |

The separator is always `\`; Altium reads `/` too and rewrites it as `\`. File name letter case is kept as written;
names are matched case-insensitively by the Windows file system.

### 7.2 Resolution

A reader MUST resolve a path as follows:

1. If it starts with a drive letter and `:\`, or with `\\`, it is absolute.
2. Otherwise it is relative to the folder that holds the `.PrjPcb` file (not to the current working folder).
   `.` and `..` segments are resolved normally.
3. On a case-sensitive file system the reader SHOULD match each path segment case-insensitively.
4. On a non-Windows system the reader MUST treat `\` as the separator.

### 7.3 Missing documents

A document that does not exist (a missing name, a missing drive, a missing UNC host) is left out of the project's
document list, with no message, and kept unchanged in the file on save. Readers SHOULD show a missing document
(greyed, or with a marker) rather than hide it, or at least MUST keep it when re-writing the file. A document listed
twice is shown once; both sections are kept.

### 7.4 How Altium writes paths

On save Altium Designer rewrites every path it can resolve:

* a document in the project folder or below → relative to the project folder (`<name>.SchDoc`,
  `<folder>\<name>.SchDoc`), even if the file held an absolute path;
* a document elsewhere on the same drive → relative with `..\` (`..\<folder>\<name>.SchDoc`);
* `.\` prefixes removed, `/` → `\`;
* a UNC path (`\\<server>\<share>\…`) → kept as UNC.

Absolute paths with a drive letter occur in Altium-written files. Which form Altium Designer writes for a document on
another drive is not specified (§12). Writers SHOULD write paths relative to the project folder.

### 7.5 Output paths

`[Design] OutputPath` and `LogFolderPath` are relative to the project folder or absolute; empty means the default
folder `Project Outputs for <project name>` in the project folder.

---

## 8. Companion files

### 8.1 `.PrjPcbStructure`

`<project name>.PrjPcbStructure`, beside the project file. It caches the sheet hierarchy found by the last compile;
Altium regenerates it on each compile and leaves it out of version control by default. It is not authoritative: a
reader MUST be able to work without it (§9.3), and SHOULD ignore it when it is older than any sheet of the project.

Encoding: text **without BOM**, in the ANSI code page, CRLF. One record per line, in the record syntax of §4.4.
Record kinds:

| Record | Keys | Meaning |
|---|---|---|
| `TopLevelDocument` | `FileName`, `SheetNumber` | the top sheet |
| `SheetSymbol` | `SourceDocument`, `Designator`, `SchDesignator`, `FileName`, `SheetNumber`, `SymbolType` (`Normal`), `RawFileName`, `DesignItemId`, `SourceLibraryName`, `ObjectKind` (`Sheet Symbol`), `RevisionGUID`, `ItemGUID`, `VaultGUID` | one sheet symbol on sheet `SourceDocument` that refers to sheet `FileName` (one record per symbol: a child used twice appears twice) |
| `NoMainPathDocument` | `SourceDocument`, `FileName`, `SheetNumber` | a sheet of the project that is not reached from the top sheet; `SourceDocument` is the top sheet |

* File names only, without folders (a project document `<folder>\<name>.SchDoc` is written `<name>.SchDoc`).
  `SheetNumber` is empty for sheets that are not project documents.
* Record order: `TopLevelDocument` first; then the sheet symbols of the top sheet, sorted by `Designator` (not by their
  order on the sheet, file name or project order); then those of each child sheet after its parent's;
  `NoMainPathDocument` records last.
* A `Repeat(<prefix>,<first>,<last>)` sheet symbol is written as one record per channel, with `Designator` =
  prefix + channel number (`<prefix>1`, `<prefix>2`, `<prefix>3`) and `SchDesignator` = the symbol's own designator
  text.
* `SheetNumber`: every record of a sheet carries the same number.
  * `AutoSheetNumbering=1`: the numbers Altium assigns, the same as the `[n]` of the Projects panel (§9.2). In
    projects whose sheets all lie on the main path the top sheet gets 1 and the other sheets follow in project order.
    The sheets' own `SheetNumber` parameters are ignored. NOTE: In projects with `NoMainPathDocument` sheets the
    numbers probably follow project order alone (§12).
  * `AutoSheetNumbering=0`: the value of each sheet's own `SheetNumber` parameter (`SCHDOC-FORMAT.md`
    §6.41.3), empty when the sheet has none.
* Example (two instances of one child sheet):
  ```
  Record=TopLevelDocument|FileName=<top>.SchDoc|SheetNumber=1
  Record=SheetSymbol|SourceDocument=<top>.SchDoc|Designator=<sym1>|SchDesignator=<sym1>|FileName=<child>.SchDoc|SheetNumber=2|SymbolType=Normal|RawFileName=<child>.SchDoc|DesignItemId= |SourceLibraryName= |ObjectKind=Sheet Symbol|RevisionGUID= |ItemGUID= |VaultGUID= 
  Record=SheetSymbol|SourceDocument=<top>.SchDoc|Designator=<sym2>|SchDesignator=<sym2>|FileName=<child>.SchDoc|SheetNumber=2|SymbolType=Normal|RawFileName=<child>.SchDoc|DesignItemId= |SourceLibraryName= |ObjectKind=Sheet Symbol|RevisionGUID= |ItemGUID= |VaultGUID= 
  ```
* The file can name sheets that the project's document list does not hold (a `[Document<n>]` after a numbering gap,
  and a dropped duplicate section, are written as `NoMainPathDocument` with `SheetNumber=1`). A reader MUST NOT add
  documents to the project from this file.
* Projects can list a `.PrjPcbStructure` as a document; readers treat it as an ordinary document.

Further record kinds may exist (device sheets, sheet symbols in harness or project-as-sheet designs; §12).

### 8.2 `.PrjPcbVariants`

`<project name>.PrjPcbVariants`, beside the project file, holds the symbol data of alternate parts chosen in variants
when the alternate component is not used elsewhere in the design; the variant definitions themselves stay in the
project file.

* It is an OLE2 compound file in the layout of a schematic library (`SCHLIB-FORMAT.md`): streams `FileHeader`, `Storage`
  (25 bytes, `|HEADER=Icon storage`) and one storage per component (`Component_1/Data`).
* `FileHeader` is a schematic-library header: `HEADER=Protel for Windows - Schematic Library Editor Binary File Version
  5.0`, `Weight=5`, `MinorVersion=9`, `UniqueID`, fonts, sheet keys, `CompCount=1`, `LibRef0`, `PartCount0`.
* The component's `Data` has a `RECORD=1` component record (`LibReference`, `PartCount`, `LibraryPath`,
  `SourceLibraryName`, `SheetPartFileName`, `TargetFileName`, `UniqueID`, …), a designator (34), a parameter (41) and an
  implementation list (44), as in a `.SchLib`.
* The file may be present when no variant of the project has a `Kind=2` (alternate part) variation. When Altium
  Designer writes, renames or empties the file, and how a component is matched to its variation, is not specified
  (§12).

A reader can open it with a `.SchLib` reader. A viewer does not need it to list variants.

### 8.3 Other files

* Local history: ZIP archives of earlier versions, named `<name>.~(<n>).PrjPcb`, in a history folder beside the
  project. Not project files.
* Constraint Manager data (`<name>.PrjPcb.CstrSchDoc`), the `Project Logs for <name>` and `Project Outputs for <name>`
  folders and the `__Previews` folder: other files Altium keeps beside a project. Not specified here.

---

## 9. Projects panel model (what a viewer shows)

This section collects what a viewer needs to show a project tree like Altium Designer's *Projects* panel.

### 9.1 Tree

```
<project file name>                         ← project node (file name without folder)
├─ Variants                                 ← only when the project has [ProjectVariant<n>]
│  ├─ [No Variations]
│  └─ <Description of each variant>          (current variant in bold)
├─ Source Documents
│  ├─ [1] <top sheet>                        ← hierarchy after compile (§9.3), else flat in project order
│  │  └─ [2] <child sheet> …
│  ├─ <other sheets not on the main path>
│  └─ <PCB and other source documents>       ← project order
├─ Settings
│  ├─ Annotation Documents
│  ├─ Harness Definitions Files
│  └─ Output Job Files
├─ Libraries
│  ├─ Compiled Libraries
│  ├─ Database Library Files
│  ├─ PCB Library Documents
│  └─ Schematic Library Documents
├─ Documentation
│  └─ Text Documents
├─ Generated                                 ← [GeneratedDocument<n>], grouped by type
│  └─ Text Documents …
├─ Components                                ← after compile; out of scope
└─ Nets                                      ← after compile; out of scope
```

The folder and subfolder names and their order above are those Altium Designer 26 shows; a folder appears only when it
holds a document. The order rule for subfolders is not specified (§12). Within a folder the documents are shown
in project order, and the user can drag them to another position. The current variant is shown in bold.

Folder by extension:

| Folder | Subfolder | Extensions | Specification |
|---|---|---|---|
| Source Documents | – | `.SchDoc`, `.PcbDoc`, `.BomDoc`, `.PCBDwf`, `.Stackup`, `.Cam`, `.LibPkg` | `SCHDOC-FORMAT.md`, `PCBDOC-FORMAT.md`, `BOMDOC-FORMAT.md`, `PCBDWF-FORMAT.md`, `STACKUP-FORMAT.md`, `CAM-FORMAT.md`, `LIBPKG-FORMAT.md` |
| Settings | Annotation Documents | `.Annotation` | – |
| Settings | Harness Definitions Files | `.Harness` | `HARNESS-FORMAT.md` |
| Settings | Output Job Files | `.OutJob` | `OUTJOB-FORMAT.md` |
| Libraries | Compiled Libraries | `.IntLib` | `INTLIB-FORMAT.md` |
| Libraries | Database Library Files | `.DbLib` | – |
| Libraries | PCB Library Documents | `.PcbLib` | `PCBLIB-FORMAT.md` |
| Libraries | Schematic Library Documents | `.SchLib` | `SCHLIB-FORMAT.md` |
| Documentation | Text Documents | `.txt`, `.pdf`, `.xlsx`, `.md`, `.Rul` | `RUL-FORMAT.md` (`.Rul`) |

The folder of other extensions (for example `.MbsDoc`, `.SchDot`, `.SVNDbLib`, `.DbLink`), and whether some PDF or
spreadsheet files go to another subfolder or to an "Other Documents" folder, is not specified (§12).

### 9.2 Document order

* The project order is the `[Document<n>]` number order (§3.5).
* Altium keeps that order on compile and save, whether `ReorderDocumentsOnCompile` is 1 or 0. What
  `ReorderDocumentsOnCompile` changes is not specified (§12).
* In the panel, a hierarchical design shows the sheets as a tree under the top sheet (§9.3); sheets outside the
  hierarchy and all other documents follow in project order within their folder.
* Sheet numbers `[n]` before the sheet names are shown only when `[Design] AutoSheetNumbering=1`. They are the
  automatic numbers of §8.1: the top sheet `[1]` (even when it is not first in the project), the other sheets of the
  hierarchy in project order. A sheet shown under several parents has the same number each time. With
  `AutoSheetNumbering=0` the panel shows no numbers, not even when the sheets have their own `SheetNumber` parameters.
* The panel shows the hierarchy and the numbers as soon as the project is opened, before any compile, and the same
  after a compile. It does not need `.PrjPcbStructure`, which Altium may write only later (for example when the
  project is closed). A viewer SHOULD therefore compute the tree and the numbers from the sheets (§9.3) rather than
  read them from `.PrjPcbStructure`.

### 9.3 Top sheet and hierarchy

The project file does not mark the top sheet. A reader determines it from the schematic sheets:

1. Read the sheet symbols of every project sheet (`SCHDOC-FORMAT.md` §6.15 sheet symbol, §6.32/§6.33 sheet name
   and sheet file name). A sheet symbol refers to its child by the `Text` of its sheet file name record, a file name
   normally without a folder (`SCHDOC-FORMAT.md` §6.33). Match it to a project sheet by file name, ignoring the
   sheet's folder (a symbol naming `<name>.SchDoc` finds the project document `<folder>\<name>.SchDoc`) and letter
   case; `.PrjPcbStructure` records only file names too (§8.1).
2. Candidates are the project sheets that no sheet symbol of another project sheet refers to.
3. If there is one candidate, it is the top sheet, wherever it is in the project order.
4. If no sheet has sheet symbols (a flat design), the first sheet in project order is the top sheet and all other
   sheets are listed beside it, not under it (`NoMainPathDocument` for every other sheet).
5. With several candidates, one is the top sheet and the other candidates and their children are
   `NoMainPathDocument`. It is **not** simply the first in project order: the candidate with the larger hierarchy is
   chosen, in either project order and even when its file name sorts later; between two candidates with identical
   hierarchies, the one whose file name sorts first is chosen. How the size of a hierarchy is measured (sheet symbols,
   sheet instances, sheets or components) is not specified (§12). A viewer SHOULD let the user pick another top
   sheet.
6. The hierarchy is the tree of sheet-symbol references from the top sheet.
7. **Children of a sheet in the panel**:
   * Each distinct child sheet appears **once per parent**, however many sheet symbols of that parent refer to it:
     two symbols to one child and a `Repeat(<prefix>,1,3)` symbol each give one entry. A sheet used by two different
     parents appears under each of them (with its own children under each).
   * The children are listed in **project order** (`[Document<n>]` number order, §9.2). The order in which the sheet
     symbols are stored, designated, named, placed or numbered (sheet parameters) on the parent sheet does not affect
     it. The order is the same before and after a compile.
   * `.PrjPcbStructure` differs on both points: one record per symbol or channel, sorted by `Designator` (§8.1). A
     viewer that builds the tree from that file MUST merge the records of one parent per `FileName` and order the
     children by project order to match the panel.

A reader MAY use `.PrjPcbStructure` (§8.1) instead when it is present and newer than the sheets.

`[Design] HierarchyMode` (Appendix A.1) only changes how nets connect between sheets; it does not change the tree.

### 9.4 PCB documents

The PCB documents are the `[Document<n>]` entries whose path ends in `.PcbDoc` (any case). A project has any number of
them, including none. With several, the primary implementation document is the first `.PcbDoc` in project order.
Readers MUST NOT assume exactly one.

### 9.5 Variants

List `[No Variations]` and then each `[ProjectVariant<n>]` by `Description`, in number order up to the first gap (§6.12).
The current variant is the one whose `Description` equals `[Design] CurrentVariant`; with no `CurrentVariant`, or one
that names no variant, the base design (`[No Variations]`) is current. For each variant a viewer can show which
components are not fitted (`Kind=1`) and which parameters change (`ParamVariation<k>`). How they are drawn is not part
of the project (§9.7).

### 9.6 Project parameters

`[Parameter<n>]` `Name`/`Value` pairs, in number order (§6.11). A schematic viewer substitutes them into sheet text
that refers to them (`=Name`). The precedence between a project parameter and a sheet parameter of the same name is
not specified (§12).

### 9.7 Variant drawing style (not stored in the project)

When a variant is current, Altium draws the components it does not fit, and the parameters it varies, in a style set in
the *Drawing Style* (*Variant Options*) dialog of the Variant Management dialog. Its schematic options:

* **Use Graphics**, with **Use Red Cross** or **Use Gray Box and Mesh**: graphics drawn over each not-fitted component.
  The component itself is always drawn as if masked.
* **Use Text**: a text, with font and colour, drawn over each not-fitted component.
* **Modify Text and Font**: varied parameters get a suffix and their own font and colour, in the compiled view and in
  prints. A component is never both not fitted and varied.

The PCB options (hide not-fitted components, or draw them in draft mode with a struck-through designator, a cross or mesh
box in a colour, and a text) apply to PCB drawing outputs such as assembly drawings.

**Where they are stored.** Not in the `.PrjPcb`: a project file has no key or section for them; `NotFitted=` occurs only
inside BOM output options of `[OutputGroup<n>]`. Altium Designer 26 keeps them as per-user preferences: named values in
the Windows registry, under the workspace preferences of the Altium Designer installation. Changing the options in the
dialog and saving the project adds nothing to the `.PrjPcb`; Altium Designer writes the registry values when it next
saves its preferences (for example when the Preferences dialog is closed with OK), not when the Drawing Style dialog
closes. So the same project shows the same not-fitted component differently on two users' machines, and a file carries
nothing a viewer could read about it.

**Values.** The table lists the values and the factory defaults of Altium Designer 26. Flags are strings `0`/`1`;
colours are DWORD decimal COLORREF (`0x00BBGGRR`, low byte red), as in `SCHDOC-FORMAT.md` Appendix A.16; `SZ` is a
registry string. Meanings marked † are inferred from the value names and are informative only (§12).

| Value | Type | Default | Meaning |
|---|---|---|---|
| `Variant_SCHUseGraphics` | SZ | `1` | Use Graphics on † |
| `Variant_SCHGraphics` | SZ | `Red Cross` | `Red Cross` = Use Red Cross, `Gray Box` = Use Gray Box and Mesh |
| `Variant_SCHUseText` | SZ | `0` | Use Text |
| `Variant_SCHText` | SZ | empty | overlay text |
| `Variant_SCHTextFontName` | SZ | `Times New Roman` | overlay text font |
| `Variant_SCHTextSize` | DWORD | 10 | overlay text size, points |
| `Variant_SCHTextItalic`, `…Bold`, `…Underline`, `…StrikeOut` | SZ | `0` each | overlay text style (all but `…Bold` †) |
| `Variant_SCHTextColor` | DWORD | 255 (#FF0000, red) | overlay text colour |
| `Variant_SCHParamModifyText` | SZ | `1` | Modify Text and Font |
| `Varient_SCHParamSuffix` | SZ | empty | varied-parameter Suffix; note the spelling `Varient`, as Altium writes it |
| `Variant_SCHParamFontName` | SZ | `Times New Roman` | varied parameter font |
| `Variant_SCHParamSize` | DWORD | 10 | varied parameter size, points |
| `Variant_SCHParamItalic`, `…Bold` | SZ | `1` each | varied parameters italic, bold |
| `Variant_SCHParamUnderline`, `…StrikeOut` | SZ | `0` each | varied parameters underline, strike-out † |
| `Variant_SCHParamColor` | DWORD | 32768 (#008000, green) | varied parameter colour |
| `Variant_PCBShowComponent` | SZ | `0` | PCB: `0` = Hide Not Fitted Components, `1` = Display Not Fitted Components in Draft Mode |
| `Variant_PCBStrikeThroughDesignator` | SZ | `1` | PCB: strike-through designator † |
| `Variant_PCBUseGraphics`, `Variant_PCBGraphics` | SZ | `1`, `Red Cross` | PCB: Use Graphics †; `Red Cross` = Use Cross, `Gray Box` = Use Mesh Box |
| `Variant_PCBGraphicsColor` | DWORD | 65280 (#00FF00) | PCB: graphics colour |
| `Variant_PCBUseText`, `Variant_PCBText` | SZ | `0`, empty | PCB: Use Text, overlay text |
| `Variant_PCBTextColor` | DWORD | 65280 (#00FF00) | PCB: text colour |
| `Variant_PCBTextHeight`, `Variant_PCBTextStrokeWidth` | DWORD | 600000, 100000 | PCB: text height and stroke width in 1/10 000 mil (60 mil, 10 mil) † |
| `Variant_PCBTextUseTTFont`, `…StrokeFontName`, `…TTFontName` | SZ | `0`, `Default`, `Times New Roman` | PCB: `1` = TrueType font, its name; stroke font name † |
| `Variant_PCBTextTTBold`, `…TTItalic`, `…TTInverted` | SZ | `0` each | PCB: TrueType style (all but `…TTBold` †) |
| `Variant_PCBTextTTInvertedBorder` | DWORD | 0 | PCB: inverted text border † |

Colours set through the dialog are stored as `0x00BBGGRR`: blue 16711680, red 255, yellow 65535. Font sizes are stored
as the point size chosen in the font dialog.

**How Altium draws them** (schematic, compiled view of the current variant). The compiled view dims every object that
is not a component (wires, buses, power ports, sheet symbols, their texts); fitted components keep their colours. For a
not-fitted component:

* its designator and parameter texts are drawn dimmed like the non-component objects, and the overlay is drawn over
  the rest of it;
* the overlay covers a rectangle that encloses the component's pins and body graphics (pin tips included) but not its
  designator or parameter texts. For example, for a symbol whose pins run from x = 0 to 600 mil and whose graphics span
  y = −80 to +80 mil, the rectangle is 20 mil larger than the pins at each end and reaches ±90 mil. The general margin
  rule is not specified (§12);
* **Red Cross**: the two diagonals of that rectangle, red #FF0000, about 30 mil wide (Altium's *Medium* width), with
  round ends; no outline, no mesh;
* **Gray Box and Mesh**: the rectangle's outline and a mesh of diagonal lines at +45° and −45°, all in #A9A9A9 and
  drawn with the thinnest line (one pixel at any zoom). Lines of each direction are 50 mil apart along the x axis
  (35.4 mil apart square to the lines); where the mesh starts is not specified (§12);
* **Use Text**: the text centred in the rectangle, in the chosen font, size and colour, drawn over the graphics.

For a varied component (a fitted component with a varied parameter, or an alternate part), the varied parameter texts
are drawn in the Modify Text and Font font and colour; the designator and unvaried parameters are drawn as usual. The
**Suffix** is not appended in the compiled view; whether it appears in prints is not specified (§12).

**Viewer.** A viewer that shows a current variant SHOULD draw not-fitted components with the defaults above: the
component's designator and parameter texts dimmed, and a red cross 30 mil wide with round ends joining the corners
of the rectangle around its pins and body, with no text. It SHOULD draw varied parameter values bold italic in green
(#008000), Times New Roman 10 pt, with no suffix. It MAY let its user change these, as Altium does per user. A writer
MUST NOT add these values to a `.PrjPcb` expecting Altium to use them (no such key is known).

---

## 10. Writer checklist

### 10.1 Minimum file

A minimum project; Altium Designer opens it without a message and finds the top sheet:

```
[Design]
Version=1.0

[Document1]
DocumentPath=<top sheet>.SchDoc

[Document2]
DocumentPath=<child sheet>.SchDoc
```

Altium fills every other key and section with defaults on its next save.

### 10.2 Rules

1. Write UTF-8 with BOM and CRLF (§2).
2. Write `[Design]` first, with `Version=1.0` (§1.4).
3. Number every section family and key family without gaps, with count keys equal to the number of members (§3.5).
4. Use the letter case of this document for section and key names (§3.2); no spaces around `=` (§3.3).
5. Write document paths relative to the project folder with `\` (§7.4).
6. When re-writing an existing file, keep every section and key you do not change, in place (§3.4), as Altium does.
7. Write variant parameters as `[Parameter<n+1>_<k>]` for `[ProjectVariant<n>]` (§6.12).
8. Do not write a `.PrjPcbStructure`; Altium regenerates it (§8.1).

---

## 11. Reader checklist

1. Check that the file starts with `[` after an optional BOM; reject ZIP and other files (§2.1).
2. Decode UTF-8 with BOM; without BOM, UTF-8 when valid, else the ANSI code page (§2.2). Accept CRLF and LF (§2.3).
3. Parse sections and keys: split at the first `=`, trim key names, keep the first of duplicate sections (§3).
4. Read numbered section families and key families from their first number up to the first gap, in number order (key
   families at most up to their count key; `ParamVariation<k>` by its count); read the `Type<k>` keys of the level
   sections by number (§3.5).
5. Resolve document paths against the project folder (§7.2); keep missing documents (§7.3).
6. Do not depend on any key except `[Design] Version` and `DocumentPath`; tolerate a missing or unknown `Version`
   (§1.4).
7. Determine the top sheet from the sheets (§9.3); use `.PrjPcbStructure` only as a cache (§8.1).
8. Accept `UniqueID` and `UniqueId` in variants; find variant parameters in `[Parameter<n+1>_<k>]` (§6.12).

---

## 12. Unresolved aspects

The following aspects are not determined by this specification.

| Topic | What is undetermined | Section |
|---|---|---|
| Encoding | Which encoding Altium Designer uses for a file without BOM on a system whose ANSI code page is not cp1252 (e.g. 936) | §2.2 |
| Variant parameters | Whether Altium Designer reads `[Parameter<n+1>_<k>]` sections back into the variant | §6.12 |
| Document order | What `ReorderDocumentsOnCompile` reorders | §6.1, §9.2 |
| Panel folders | The folder of other extensions, of non-empty PDF and spreadsheet files, the "Other Documents" folder, and the order rule for subfolders | §9.1 |
| Paths | The path form Altium Designer writes for a document on another drive | §7.4 |
| Modification kinds | The names of the modification kinds with ordinals above 160 | §6.10 |
| `.PrjPcbStructure` | Records for device sheets, harnesses and project-as-sheet designs; the automatic numbering rule when `NoMainPathDocument` sheets exist | §8.1 |
| `.PrjPcbVariants` | When Altium Designer writes, renames and empties the file, and how a component is matched to its variation | §8.2 |
| Top sheet | How the size of a hierarchy is measured when several top-sheet candidates exist | §9.3 |
| Variant drawing | The rectangle's margin rule, where the mesh starts, whether the cross width scales with zoom, the Suffix in prints | §9.7 |
| Project parameters | The precedence between a project parameter and a sheet parameter of the same name | §9.6 |
| Property lists | How a `\|` inside a property-list value is encoded | §4.4 |
| `[Variant<n>]` | The origin and meaning of the `[Variant<n>]` section | §6.12 |
| Drawing-style values | The meanings of the registry values marked † | §9.7 |
| Key order | Whether Altium Designer accepts keys of a section in an order other than §6 | §3.4 |
| Key-family gaps | Whether Altium Designer stops reading `OutputJobFileName<k>` at a gap | §3.5 |
| Parameter variations | How Altium Designer assigns a `ParamVariation<k>` to a component variation when a variant has several component variations; whether it uses `ParamDesignator<k>` for this | §6.12 |

---

## Appendix A. Enumerations

### A.1 `HierarchyMode` (net identifier scope)

| Value | Internal name (`TFlattenMode`) | Options dialog |
|---|---|---|
| 0 | `eFlatten_Smart` | Automatic (based on project contents) |
| 1 | `eFlatten_Flat` | Flat (only ports global) |
| 2 | `eFlatten_Hierarchical_GlobalPorts` | Hierarchical (sheet entry ↔ port connections, power ports global) |
| 3 | `eFlatten_Global` | Global (net labels and ports global) |
| 4 | `eFlatten_Hierarchical_Strict` | Strict Hierarchical (power ports local) |

### A.2 `ConfigurationType`

`Source`, `Assembly`, `Fabrication`, `Custom`, or empty in older files.

### A.3 Variation `Kind` (`TVariationKind`)

| Value | Name |
|---|---|
| 0 | `eVariation_None` (fitted; parameter variations only) |
| 1 | `eVariation_NotFitted` |
| 2 | `eVariation_Alternate` (alternate part) |

### A.4 Error levels (`TErrorLevel`)

0 no report, 1 warning, 2 error, 3 fatal. Matrix letters: N, W, E, F = 0–3 (§6.14).

### A.5 `[ERC Connection Matrix]` rows (`TConnectionCode`, §6.14)

| Row key | Ordinal | Type |
|---|---|---|
| `L1` | 0 | Input pin |
| `L2` | 1 | I/O pin |
| `L3` | 2 | Output pin |
| `L4` | 3 | Open collector pin |
| `L5` | 4 | Passive pin |
| `L6` | 5 | Hi-Z pin |
| `L7` | 6 | Open emitter pin |
| `L8` | 7 | Power pin |
| `L9` | 8 | Input port |
| `L10` | 9 | Output port |
| `L11` | 10 | Bidirectional port |
| `L12` | 11 | Unspecified port |
| `L13` | 12 | Input sheet entry |
| `L14` | 13 | Output sheet entry |
| `L15` | 14 | Bidirectional sheet entry |
| `L16` | 15 | Unspecified sheet entry |
| `L17` | 16 | Unconnected |

Letter j of each row is the column for the type with ordinal j − 1.

---

## Appendix B. Glossary

* **Project order**: the order of `[Document<n>]` by n.
* **Top sheet**: the schematic sheet at the root of the sheet hierarchy (§9.3).
* **Variant**: a set of changes to the base design (not fitted components, alternate parts, parameter values).
* **Generated document**: an output file listed in the project (§6.4).

## Licence

MIT License

Copyright (c) 2026 the PRJPCB-FORMAT contributors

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
