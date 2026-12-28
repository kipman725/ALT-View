# Altium Designer `.PrjGrp` / `.DsnWrk` File Format Specification (unofficial)

Version 0.5 (draft)

**Origin of the information.** This specification is based on publicly available information and on analysis of
project group files saved by Altium Designer. No Altium program code was decompiled or examined.

**Status.** Unofficial draft. Not produced, endorsed or reviewed by Altium. Altium, Altium Designer, CircuitMaker and
Protel are trademarks of Altium LLC and its affiliates, used here only to identify the file format. Provided as is,
without warranty: it may be incomplete or wrong, and later versions of Altium Designer may change the format.

**Licence.** MIT License, Copyright (c) 2026 the PRJGRP-FORMAT contributors; full text in the Licence section at the end.

## Contents

1. Introduction
2. Container and text encoding
3. INI grammar
4. Section reference (4.1 `[ProjectGroup]`, 4.2 `[Project<n>]`)
5. Project paths
6. Project kinds a group can list
7. Project files of other kinds (`.PrjScr`, `.PrjEmb`, `.PrjFpg`, `.PrjCor`, and pointers)
8. Project groups in the Projects panel (what a viewer shows)
9. Writer checklist
10. Reader checklist
11. Unresolved aspects

Appendix A. Project kinds · Appendix B. Glossary · Licence

---

## 1. Introduction

### 1.0 Scope

This document specifies the **project group** file of Altium Designer: the `.DsnWrk` file ("design workspace", the
name Altium Designer uses today) and the `.PrjGrp` file (the name used by earlier releases and by Protel DXP). Both
have one format. A project group lists projects; it holds no design data and no settings of its own. The document gives
the text encoding, the grammar, the two section kinds, how project paths are written and resolved, and what a viewer
needs to show a project group like Altium Designer's *Projects* panel.

It also describes the project file kinds that `PRJPCB-FORMAT.md` leaves out: script projects (`.PrjScr`), embedded
software projects (`.PrjEmb`), FPGA projects (`.PrjFpg`) and core projects (`.PrjCor`) (§7). Their grammar is the
`.PrjPcb` grammar; §7 lists only what differs.

Not in scope: the `.PrjPcb` project itself (`PRJPCB-FORMAT.md`), the multi-board project (`.PrjMbd`), the harness
project (`.PrjHar`) and the library package (`.LibPkg`, `LIBPKG-FORMAT.md`); §7.6 says what a project group needs to
know about them.
Workspace projects (managed online) are not covered (§11).

§2–§5 apply to every reader and writer of a project group; §6 and §7 cover the projects it lists; §8 describes the
panel; §9 and §10 collect the requirements for writers and readers; §11 lists what is not yet determined.

### 1.1 Overview

A project group file is a Windows INI text file with one header section and one section per project:

```
[ProjectGroup]
Version=1.0
[Project1]
ProjectPath=<folder1>\<project1>.PrjPcb
[Project2]
ProjectPath=<folder2>\<project2>.PrjPcb
[Project3]
ProjectPath=<folder3>\<package>.LibPkg
```

Each `[Project<n>]` section names one project file by path (§5). The group stores nothing else: not which project is
active, not the documents of a project (those are in the project's own file), not window layout (§4.1).

A project is "in the group" because the group lists it, not because it sits in a folder: the listed projects may be in
any folder, on any drive (§5.1), and one project can be listed in several groups.

### 1.2 Conventions

**Requirement keywords.** The key words MUST, MUST NOT, REQUIRED, SHALL, SHALL NOT, SHOULD, SHOULD NOT, RECOMMENDED,
MAY and OPTIONAL are to be interpreted as described in RFC 2119.

**Informative notes.** Paragraphs and table cells beginning "NOTE:" are informative, as is any statement qualified
by "probably"; they describe a probable interpretation that is not part of the specification.

**Normative references.** RFC 2119; `PRJPCB-FORMAT.md` (grammar, paths and project kinds).

**Citations.** Other specifications of this set are cited by file name, e.g. `SCHDOC-FORMAT.md` §6.1.

**Notation.** `[Name]` is a section header. `<n>` in a section or key name stands for a decimal number written without
leading zeros, starting at 1. A *key family* is a set of keys that differ only in such a number.

### 1.3 Conformance

* A **conforming reader** MUST read every project group file that follows §2–§5 and MUST follow §10.
* A **conforming writer** MUST produce files that follow §2–§5 and §9. The minimum content is defined in §9.1.

### 1.4 Versions

`[ProjectGroup] Version` is `1.0`. There is no other version marker, and files saved by different releases differ in
structure only in the number of projects (§4.2) and in blank lines (§3.1).

The two extensions hold the same structure: the same two section kinds and the same keys. Current Altium Designer
documentation names only `.DsnWrk`; `.PrjGrp` is the older name. The extension changed and nothing else did (§2.1).

---

## 2. Container and text encoding

### 2.1 File

A project group is one text file. It is not a compound file and has no binary header.

| Extension | Used by |
|---|---|
| `.DsnWrk` | Altium Designer, current name (Altium calls the file the design Project Group document) |
| `.PrjGrp` | older name (§1.4) |

The extension may be written in any letter case. Altium Designer has one document kind for project groups,
`PROJECTGROUP` (§6.1); whether Altium Designer treats `.PrjGrp` like `.DsnWrk` is not specified (§11). The
default project group Altium Designer shows when none has been opened is named `Project Group 1.DsnWrk`.

The file name (without the extension) is the group's name in the *Projects* panel (§8). It is not stored inside the
file (§4.1).

A reader MUST check that the text starts with `[ProjectGroup]` (§10).

### 2.2 Character encoding and BOM

* A project group file has **no** byte order mark. Its text is 7-bit ASCII where every path is ASCII.
* By contrast, `.PrjPcb` files written by recent releases start with a UTF-8 BOM (`PRJPCB-FORMAT.md` §2.2).
* Altium Designer 26 writes a group without BOM. Altium Designer saves the active project group when it exits.
* The encoding of a path with non-ASCII characters is not specified (§11).

A reader MUST accept a UTF-8 BOM and ignore it, and SHOULD decode text without BOM as `PRJPCB-FORMAT.md` §2.2
specifies: as UTF-8 when the bytes are valid UTF-8, otherwise in the ANSI code page of the machine (cp1252 on Western
systems). A writer SHOULD write plain ASCII without BOM.

### 2.3 Line ends

Altium Designer writes CRLF line ends and ends the file with a line end after the last line. Files that have passed
through version-control systems may use LF instead; a file does not mix the two. Readers MUST accept CR LF, LF and
mixed line ends. Writers SHOULD write CRLF and end the file with a line end.

---

## 3. INI grammar

### 3.1 Lines

The grammar is that of `PRJPCB-FORMAT.md` §3.1: section headers `[Name]`, key lines `Key=Value` split at the **first**
`=`, no comments, no quoting, no continuation lines. Differences in project group files:

| Aspect | Project group | `.PrjPcb` |
|---|---|---|
| blank line after each section | see below | one blank line after each section |
| first line | always `[ProjectGroup]` | `[Design]` |
| spaces around `=` | none | none |

Files saved by earlier releases contain no blank lines. Altium Designer 26 writes one blank line between
`[ProjectGroup]` and `[Project1]` and none after the last section (`[ProjectGroup]`, `Version=1.0`, empty line,
`[Project1]`, `ProjectPath=…`). Whether it writes a blank line between two `[Project<n>]` sections is not specified
(§11). Readers MUST ignore blank lines.

### 3.2 Names and letter case

Section and key names are written in fixed letter case: `ProjectGroup`, `Version`, `Project<n>`, `ProjectPath`.
Whether Altium Designer matches them case-sensitively in a project group is not specified (§11); a reader
SHOULD match names case-sensitively, as for `.PrjPcb`, where Altium Designer ignores lowercase section names
(`PRJPCB-FORMAT.md` §3.2).

### 3.3 Numbered sections

`[Project<n>]` sections are numbered from 1 without gaps. The order of the projects in the group is the number order
(§4.2). Altium Designer reads a numbered family of a `.PrjPcb` by counting up from 1 and stops at the first missing
number (`PRJPCB-FORMAT.md` §3.5); whether it does the same for `[Project<n>]` is not specified (§11). Readers
SHOULD read from 1 up to the first gap and MAY warn about sections after it; writers MUST number without gaps.

---

## 4. Section reference

### 4.1 `[ProjectGroup]`

The header section; always the first section of the file.

| Key | Value |
|---|---|
| `Version` | `1.0` |

No other key occurs in `[ProjectGroup]`. In particular the file does **not** store the group's name, the active
(focused) project, the order in which documents were last open, the primary project, or any project-independent option
(§8). The group has no per-project state either: closing and re-opening a group gives the same list of projects.

### 4.2 `[Project<n>]`

One section per listed project, `n` from 1.

| Key | Value |
|---|---|
| `ProjectPath` | path of the project file (§5); the only key |

A project section has exactly one key. A group may list any number of projects. The empty group (a header only,
`[ProjectGroup]` and `Version=1.0`) is a valid group.

Files saved by Altium Designer do not list the same project twice (compared by case-insensitive path); how a duplicate
entry is handled is not specified (§11).

---

## 5. Project paths

### 5.1 Forms

`ProjectPath` takes these forms:

| Form | Example |
|---|---|
| file name only (project in the group's folder) | `<project>.PrjPcb` |
| relative, below the group's folder | `<folder>\<project>.PrjPcb` |
| relative, above the group's folder | `..\<folder>\<package>.LibPkg` |
| absolute with drive letter | `<drive>:\<folder>\<project>.PrjPcb` |
| UNC | `\\<server>\<share>\<project>.PrjPcb` (not known to be written by Altium Designer) |

The folder separator is always `\`. Paths may contain spaces and are never quoted.

The group's folder is the folder that holds the `.DsnWrk` or `.PrjGrp` file, not the current directory. A common
layout lists projects in subfolders named after the project (`<name>\<name>.PrjPcb`).

The file name of a listed project keeps the letter case it has on disk; the extension of a PCB project occurs as
`.PrjPCB`, `.PrjPcb`, `.PRJPCB` and `.prjpcb`. Letter case therefore carries no meaning (§6).

### 5.2 Resolution

A reader MUST resolve a path as `PRJPCB-FORMAT.md` §7.2 does for a document path:

1. A path that starts with a drive letter and `:\`, or with `\\`, is absolute.
2. Otherwise it is relative to the folder that holds the group file. `.` and `..` segments are resolved normally.
3. On a case-sensitive file system the reader SHOULD match each segment case-insensitively.
4. On a non-Windows system the reader MUST treat `\` as the separator.

Absolute paths of another machine occur and will not resolve on another computer. Relative paths with several `..\`
segments also occur. A reader MUST NOT treat an unresolvable path as a format error (§5.3).

A folder name may itself end in a project extension (for example `..\<folder>.PrjPcb\<project>.PrjPcb`); such
paths resolve normally.

### 5.3 Missing projects

A group may list a project file that does not exist; this is not a format error. How Altium Designer shows such a
project, and whether it keeps it when it saves the group, is not specified (§11). Readers SHOULD show a missing
project rather than hide it, and MUST keep it when re-writing the file.

### 5.4 How Altium writes paths

Altium Designer writes paths in the group relative to the group's folder where it can. Absolute paths occur for
projects outside the design folder. Altium Designer 26 writes an absolute path (drive letter, `\` separators) for a
project on the same drive whose folder shares no folder below the drive root with the group's folder. A writer SHOULD
write paths relative to the group's folder.

---

## 6. Project kinds a group can list

The group does not store the kind of a project. The kind follows from the **extension** of the project file, and the
group lists projects of any kind (§1.1).

### 6.1 Extension to kind

The kind names in the fourth column are Altium Designer's internal document kinds. Which kind Altium Designer assigns
to each extension when it reads a group is not specified (§11).

| Extension | Project kind | Altium document kind | Spec |
|---|---|---|---|
| `.PrjPcb` | PCB project | `PCBPROJECT` | `PRJPCB-FORMAT.md` |
| `.LibPkg` | library package | (an integrated-library project) | `LIBPKG-FORMAT.md` |
| `.PrjMbd` | multi-board project | (a multi-board kind) | out of scope, §7.6 |
| `.PrjScr` | script project | `SCRIPTPROJECT` | §7.2 |
| `.PrjCor` | core project | `COREPROJECT` | §7.5 |
| `.PrjEmb` | embedded software project | `EMBEDDEDPROJECT` | §7.3 |
| `.PrjFpg` | FPGA project | `FPGAPROJECT` | §7.4 |
| `.PrjHar` | harness project | (a harness kind) | §7.6 |

Every `.PrjScr` file is a script project and every `.PrjPcb` file lists schematic and PCB documents. Whether a group
can list `.PrjEmb`, `.PrjFpg` or `.PrjHar` projects is not specified (§11).

A project group and a free-documents list are the two containers above projects: the *Projects* panel also shows a
**Free Documents** node for documents that are open but belong to no project. It is a panel construct and is not
stored (§8).

---

## 7. Project files of other kinds

All project kinds below are INI text files with the grammar of `PRJPCB-FORMAT.md` §2–§4: `[Design]` first, then the
`[Document<n>]` family, then the option sections. What differs is the **set of sections and keys** present, the kind
of document listed, and the extension. Section and key meanings that are the same as in `.PrjPcb` are not repeated; a
reader of this document is expected to have `PRJPCB-FORMAT.md`.

In the section tables of this chapter, "always" marks a section present in every file of the kind and "optional" a
section that may be absent.

### 7.1 Common frame

All four kinds share with `.PrjPcb`:

* `[Design]` is the first section and `Version=1.0` its first key; `HierarchyMode=0` follows where present (it may be
  absent in a `.PrjScr`). The file has no `[ProjectGroup]` section and no `[Project<n>]` sections.
* The documents are listed in `[Document<n>]` sections with the per-document annotation keys of `PRJPCB-FORMAT.md` §6.3
  (`DocumentPath` first), and the generated outputs in `[GeneratedDocument<n>]`.
* The option sections `[OutputGroup<n>]`, `[Modification Levels]`, `[Difference Levels]`, `[Electrical Rules Check]`,
  `[ERC Connection Matrix]`, `[Annotate]`, `[PrjClassGen]`, `[LibraryUpdateOptions]`, `[DatabaseUpdateOptions]`,
  `[Comparison Options]` and `[SmartPDF]` occur in the same form as in a `.PrjPcb`. Their effect on a project kind that
  has no schematic or PCB documents is not specified.
* The same path rules as `PRJPCB-FORMAT.md` §7 apply to `DocumentPath`.
* The extension of the project file is the only thing that tells the kind (§6.1); nothing in the file's own text names it.

The kind-specific content is a set of `[Generic_<tool>]` sections that hold the options of the tool that builds the
project (`PRJPCB-FORMAT.md` §6.8), and a few kind-specific keys in `[Design]` and `[Configuration<n>]`.

### 7.2 `.PrjScr` (script project)

A script project holds scripts (DelphiScript and VBScript source files, and forms); it is the usual home of scripts in
Altium Designer. It is the smallest project kind. Altium Designer opens a `.PrjScr` consisting of `[Design]`
(`Version=1.0`, `HierarchyMode=0`) and one `[Document1]` (`DocumentPath=<file>.pas`), and runs a procedure of it,
without a message.

Every file begins with `[Design]` and `Version=1.0`. Files with a `[Preferences]` section start with a UTF-8 BOM;
files without one have no BOM. Line ends are CRLF or LF. A minimal file has `[Design]` (with `Version=1.0` as its only
key or with the §7.1 keys) and one `[Document1]` only. Sections:

| Section | Presence | Notes |
|---|---|---|
| `[Design]` | always | `Version` only in a minimal file; otherwise the `.PrjPcb` `[Design]` keys |
| `[Document<n>]` | always | `DocumentPath` = a script (`.pas`, `.vbs`) or a resource the script uses (for example `.odt`, `.bmp`) |
| `[Generic_ScriptingSystem]` | optional | `StartProcName=<file>>[<procedure>]` (see below) |
| `[PCBConfiguration<n>]` | optional | `Name=Default Configuration`, `Variant=[No Variations]`, `ReleaseItemId`, `CurrentRevision`, `GenerateBOM=0` |
| `[Generic_Watches]`, `[Generic_ScriptingSystemBreakpoints]` | optional | debugger watches (`<n>=<expression>`) and breakpoints (`ModuleName<n>`, `Line<n>`, `Condition<n>`, `Enabled<n>`) |
| `[Preferences]` | optional | `PrefsVaultGUID`, `PrefsRevisionGUID` (both empty) |
| the option sections of §7.1 | optional | defaults |

`[Generic_ScriptingSystem] StartProcName` holds the module and procedure the project's *Run* command starts, joined by
`>`: `<module>.pas><procedure>`; the procedure may be empty (`<module>.pas>`), and a `.vbs` module is accepted
(`<module>.vbs><procedure>`). The same notation names the procedure in the command-line run
(`-RScriptingSystem:RunScript(ProjectName=…|ProcName=<file>>[<procedure>])`).

The document list of a script project is the list of the script files and resources; Altium Designer's document kinds
for script files are the `EDITSCRIPT` family (`EDITSCRIPTDS`, `EDITSCRIPTDSFORM`, `EDITSCRIPTVBS`, …); the extension
decides.

What Altium Designer writes when it saves a script project (the keys it adds, BOM and line ends) is not specified
(§11).

### 7.3 `.PrjEmb` (embedded software project)

An embedded project lists C, C++ and assembler sources for a processor core, and holds the settings of the toolchain
that compiles them.

Files are LF text without BOM. Sections:

| Section | Presence | Notes |
|---|---|---|
| `[Design]` | always | the §7.1 set |
| `[Document<n>]` | always | documents: `.c`, `.h`, `.SwPlatform`, `.asm`, `.lsl`, `.map`, `.Constraint`, `.cpp`, `.jpg`, `.oil` |
| `[Configuration<n>]` | always | `Name`, `ParameterCount`, `ConstraintFileCount`, `ConstraintFilePath<n>` |
| `[Generic_EDE]` | always | the *embedded development environment* options: `ToolchainName`, `TCCVersion`, `DeviceName`, `SaveFiles`, `KeepTmpFiles`, `StopAfterError`, `AbsolutePathNames`, `UseMakeOptions`, `UserMakefile`, `Memory_Configuration`, `SwPlatformDefaultVersion`, … |
| `[Generic_DefaultOptions]` | always | compiler (`Comp…`), linker (`Lk…`), C++ (`Cpp…`) and assembler options of the toolchain: `LkStackSize`, `LkHeapSize`, `CompOptim`, `CompOL<n>`, `LkMapFile…` |
| `[Generic_Options]`, `[Generic_Directories]` | optional | `FileList`; `BinDir<n>`, `IncDir<n>`, `LibDir<n>` |
| `[Generic_CHCOptions]` | optional | per-device options of the C-to-hardware compiler (`Configuration_<name>_DeviceName`, `ASP_Width`, …) |
| `[PCBConfiguration<n>]` | optional | as in §7.2 plus `BlankBoardConfig`, `ConfigType`, `FolderName` |

The content of a `.SwPlatform` document is not specified. The toolchain option names are not specified here; a reader
MUST keep them unchanged.

### 7.4 `.PrjFpg` (FPGA project)

An FPGA project lists the schematic sheets, VHDL or Verilog sources and constraint files of an FPGA design, and holds
the settings of the tools that build it.

Files are text without BOM, with LF or CRLF line ends. Sections:

| Section | Presence | Notes |
|---|---|---|
| `[Design]` | always | the §7.1 set plus `VHDL<n>` and `Verilog<n>` library lists, `IncludePaths`, `OutputPath` |
| `[Document<n>]` | always | documents: `.Constraint`, `.SchDoc`, `.Harness`, `.vhd`, `.OpenBus`, `.c`, `.ucf`, `.tcl`, `.synthlog`, `.vhdtst`, `.edf`, others |
| `[Configuration<n>]` | optional | `Name`, `ParameterCount`, `ConstraintFileCount`, `ConstraintFilePath<n>`: one configuration per target board or device |
| `[Generic_VHDLSynthesis…]` | optional | synthesizer settings: `Tool`, `Entity`, `Architecture`, `SchematicNetlister`, `SettingsModified`, and the options of the tool (`Optimization Goal`, `Maximum Fanout`, …) |
| `[Generic_<tool>]` | optional | one section per vendor tool and step: `Generic_VHDLSimulation`, `Generic_LogicAnalyser` (`U<n>`, `U_LAX`), `Generic_Place & RoutePAR`, `Generic_Timing Analysistrce`, `Generic_MapMAP`, `Generic_NGDBuild`, `Generic_PromGen`, `Generic_Quartus_sh`, `Generic_FPGAToPCBWizard`, … |
| `[Parameter<n>]`, `[SearchPath<n>]` | optional | as in `PRJPCB-FORMAT.md` §6.11 and §6.6 |
| `[PCBConfiguration<n>]` | optional | as in §7.3 |

A **section name may contain spaces and `&`** (`[Generic_Place & RoutePAR]`, `[Generic_Timing Analysistrce]`) and a
key name may contain spaces (`Insert IO Buffers`, `Ram Style`, `Don't push Tristates across Process/Block boundaries`):
the name is everything between the brackets or before the first `=` (`PRJPCB-FORMAT.md` §3.1). The tool name is the
tool's display name followed directly by its file extension, so the same step appears under several spellings
(`Generic_Mapmap`, `Generic_MapMAP`, `Generic_MAP`). Readers MUST NOT merge them.

### 7.5 `.PrjCor` (core project)

A core project lists the sources of an IP core that an FPGA project can instantiate: VHDL or Verilog sources, a
schematic sheet and constraint files, and holds the synthesis settings.

Files are text without BOM, with LF or CRLF line ends. Sections: `[Design]`, `[Document<n>]` (documents: `.vhd`,
`.SO`, `.SchDoc`, `.vhdtst`, `.Constraint`, `.edn`), `[GeneratedDocument<n>]`, `[Generic_VHDLSynthesis]`,
`[Generic_VHDLSimulation]`, `[Generic_VHDLSimulationWatches]`, `[SmartPDF]`, `[Preferences]` and the option sections
of §7.1. There is no `[Configuration<n>]`. Further content of the kind is not specified.

### 7.6 Kinds a group lists that are specified elsewhere

* **`.LibPkg`**, the library package, is a project that lists libraries (`.SchLib`, `.PcbLib`, …). It has the
  `.PrjPcb` grammar and is specified in `LIBPKG-FORMAT.md`.
* **`.PrjMbd`**, the multi-board project, lists `.PrjPcb` projects and `.MbsDoc`/`.MbaDoc` documents. It has the
  `.PrjPcb` grammar, with `[Design]` then `[Preferences]`, and may start with a UTF-8 BOM. A group lists a `.PrjMbd`
  next to the PCB projects it joins. Not specified here.
* **`.PrjHar`**, the harness project, has the `.PrjPcb` grammar, starts with a UTF-8 BOM and lists `.WirDoc`,
  `.LdrDoc`, `.HarDwf` and `.BomDoc` documents (`BOMDOC-FORMAT.md`). Not specified here.

### 7.7 Legacy project kinds

Current Altium Designer documentation does not describe `.PrjEmb`, `.PrjFpg` or `.PrjCor`; files of these kinds come
from earlier releases. Whether Altium Designer 26 opens such a project for editing is not specified (§11). A
reader that only lists projects needs none of this content.

---

## 8. Project groups in the Projects panel (what a viewer shows)

* The group is the **root** of the panel: its entry is shown with the name of the file (`Project Group 1.DsnWrk`) and a
  group icon, and its children are the listed projects in `[Project<n>]` order.
* Only **one project group is open at a time**. Opening another group closes the current one; Altium Designer prompts
  to save unsaved documents and project changes first.
* When no group has been opened, Altium Designer shows the default group `Project Group 1.DsnWrk`. Projects opened in
  that session are listed under it and the group is saved with **File » Save Project Group As**.
* A project becomes a member by being opened and the group saved, or by **Add Existing Project**. How removing a
  project from the panel changes the file is not specified.
* The **Save** command on the group saves only the group file; it does not save the member projects or their
  documents. Closing or removing a project does not delete its files.
* A project of the group is shown with its own tree (`PRJPCB-FORMAT.md` §9). A project that is not a local file (a
  Workspace-managed project) is shown above the group, under its Workspace; it is not a group member.

A viewer SHOULD show each listed project by its file name and resolve its path as in §5.2; a viewer SHOULD NOT open the
project files unless asked, because the group does not store any of their content.

---

## 9. Writer checklist

### 9.1 Minimum file

```
[ProjectGroup]
Version=1.0
[Project1]
ProjectPath=<folder>\<project>.PrjPcb
```

### 9.2 Rules

1. Start the file with `[ProjectGroup]` and `Version=1.0` (§4.1).
2. Write `[Project<n>]` / `ProjectPath=` for each project, numbered from 1 without gaps, in the order the projects are to
   appear (§3.3, §4.2). Write nothing else (§4).
3. Write no blank lines except, optionally, one between `[ProjectGroup]` and `[Project1]`, and end the file with a line
   end (§3.1, §2.3).
4. Write plain ASCII, no BOM, CRLF line ends (§2).
5. Write project paths relative to the group's folder, with `\` (§5.4).
6. Use the extension `.DsnWrk` for a file that Altium Designer should treat as a current project group; `.PrjGrp` is
   the older name (§2.1).
7. When re-writing an existing group, keep every `[Project<n>]` whose file is missing (§5.3).

---

## 10. Reader checklist

1. Check that the text, after an optional BOM, starts with `[ProjectGroup]` (§2.1).
2. Decode ASCII, UTF-8 (BOM) or the ANSI code page (§2.2). Accept CRLF, LF and mixed line ends (§2.3).
3. Parse as INI: sections, keys split at the first `=`; ignore blank lines (§3).
4. Read `[Project<n>]` from 1 up to the first gap, in number order; use only `ProjectPath` (§3.3, §4.2).
5. Resolve each path against the group's folder, `\` as separator, accept absolute and `..\` forms (§5.2).
6. Use the project file's **extension** (case-insensitive) to decide its kind (§6.1); do not read the project to learn it.
7. Do not fail on a missing project file, an empty group, an unknown extension or an unknown section (§5.3, §4.2).

---

## 11. Unresolved aspects

The following aspects are not determined by this specification.

| Topic | What is undetermined | Section |
|---|---|---|
| Loading | Whether Altium Designer loads a `.PrjGrp` file like a `.DsnWrk` file, and which document kind it assigns to each project extension | §2.1, §6.1 |
| Encoding | The encoding of a project path with non-ASCII characters | §2.2 |
| Blank lines | Whether Altium Designer 26 writes a blank line between two `[Project<n>]` sections | §3.1 |
| Numbering | What Altium Designer does with a gap in the numbering (`[Project1]`, `[Project3]`) | §3.3 |
| Letter case | Whether section and key names of a group are case-sensitive | §3.2 |
| Missing and duplicate projects | How Altium Designer shows a missing project, whether it keeps it when it saves the group, and how it handles a duplicate entry | §4.2, §5.3 |
| Other keys | Whether keys other than `ProjectPath` are tolerated and kept | §4.2 |
| Workspace projects | Whether, and how, a group can list a Workspace project | §1.0, §8 |
| Legacy kinds | Whether Altium Designer 26 opens a `.PrjEmb`, `.PrjFpg` or `.PrjCor`; the content of the `[Generic_…]` sections of those kinds | §7.3, §7.4, §7.7 |
| Script projects | What Altium Designer writes when it saves a script project: keys added, BOM, line ends | §7.2 |
| Listed kinds | Whether a group can list `.PrjEmb`, `.PrjFpg` or `.PrjHar` projects | §6.1 |

---

## Appendix A. Project kinds

| Extension | Altium name | Notes | § |
|---|---|---|---|
| `.PrjPcb` | PCB project | the common project | `PRJPCB-FORMAT.md` |
| `.LibPkg` | library package | libraries compiled to an integrated library | `LIBPKG-FORMAT.md` |
| `.PrjScr` | script project | scripts, forms | 7.2 |
| `.PrjMbd` | multi-board project | boards, harnesses, enclosure | 7.6 |
| `.PrjHar` | harness project | wiring and layout drawings | 7.6 |
| `.PrjEmb` | embedded project | software for a processor core | 7.3 |
| `.PrjFpg` | FPGA project | FPGA design | 7.4 |
| `.PrjCor` | core project | soft IP core | 7.5 |
| `.DsnWrk` | project group | list of projects | 4 |
| `.PrjGrp` | project group (older name) | same format | 2.1 |

The kind names Altium Designer uses internally are `PCBPROJECT`, `SCRIPTPROJECT`, `EMBEDDEDPROJECT`, `FPGAPROJECT`,
`FPGAWORKSPACE`, `COREPROJECT`, `FREEDOCSPROJECT` and `PROJECTGROUP`. No file kind is specified for `FPGAWORKSPACE`;
`FREEDOCSPROJECT` is the Free Documents node of the panel (§6.1).

## Appendix B. Glossary

* **Project group**: a list of projects opened together, stored in a `.DsnWrk` or `.PrjGrp` file (§1).
* **Project**: a file that lists the documents of one design (a `.PrjPcb`) or of one tool set (`.PrjScr`, `.LibPkg`, …).
* **Group folder**: the folder that holds the group file; relative project paths are resolved against it (§5.2).
* **Free Documents**: the panel's node for open documents that belong to no project (§6.1).

## Licence

MIT License

Copyright (c) 2026 the PRJGRP-FORMAT contributors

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
