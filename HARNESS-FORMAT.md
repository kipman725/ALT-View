# Altium Designer `.Harness` File Format Specification (unofficial)

Version 0.6 (draft)

**Origin of the information.** This specification is based on publicly available information and on analysis of
harness definition files saved by Altium Designer. No Altium program code was decompiled or examined.

**Status.** Unofficial draft. Not produced, endorsed or reviewed by Altium. Altium, Altium Designer, CircuitMaker and
Protel are trademarks of Altium LLC and its affiliates, used here only to identify the file format. Provided as is, without warranty: it may
be incomplete or wrong, and later versions of Altium Designer may change the format.

**Licence.** MIT License, Copyright (c) 2026 the HARNESS-FORMAT contributors; full text in the Licence section at the end.

## Contents

1. Introduction
2. Container and text encoding
3. Grammar
4. Document model
5. Definition reference (5.1 type name … 5.6 order of the definitions)
6. Relation to the schematic sheet
7. How Altium Designer maintains the file
8. Writer checklist
9. Reader checklist
10. Unresolved aspects

Appendix A. Examples · Appendix B. Related sheet records · Appendix C. Glossary · Licence

---

## 1. Introduction

### 1.0 Scope

This document specifies the **harness definition file** (extension `.Harness`) of Altium Designer: its text encoding,
its line grammar, the meaning of each part of a definition, how the file relates to the harness connectors, harness
entries and harness ports of the schematic sheet it belongs to, and how Altium Designer creates, updates and reads it.
Its purpose is interoperability: to allow independently developed software to read the harness types a sheet defines,
to write sheets whose harness definitions Altium Designer accepts without a violation, and to write definition files
that predefine harness connectors. It describes the data in the files only, not the Altium Designer program.

The schematic records that use harness types (harness connector 215, harness entry 216, harness type label 217, signal
harness 218, and the `HarnessType` key of ports and sheet entries) are specified in `SCHDOC-FORMAT.md` §6.215–6.218,
§6.18, §6.16 and §8.7; the way a project lists a definition file is in `PRJPCB-FORMAT.md` §6.3 and §9.1. This document
refers to them only where the definition file depends on their content (§6).

### 1.1 Overview

A harness (signal harness) bundles several nets, buses and other harnesses into one object drawn on a schematic sheet
as a thick line. Every such bundle has a **harness type**: a name together with the ordered list of **entries** (the
member names) the bundle carries. The graphical part of a harness is stored in the sheet (`.SchDoc`); the **list of
harness types** is stored in a separate small text file, the harness definition file, with one line per type:

```text
JTAG=TCK,TDI,TDO,TMS
Lanes={LANE0:SERDES},{LANE1:SERDES}
```

The file is plain text, one definition per line, `Type=Entry,Entry,…`. A harness connector is defined textually by
such a line, and Altium Designer writes a line for every harness type a harness connector of the sheet carries.

| Aspect | Value |
|---|---|
| Container | plain text file, no header, no sections |
| Extension | `.Harness` (the Projects panel folder is "Harness Definitions Files" under "Settings") |
| One file per | schematic sheet; named like the sheet (`<name>.SchDoc` ↔ `<name>.Harness`), in the sheet's folder |
| Line | `[LOCKED;]TypeName=Entry1,Entry2,…` |
| Entry | a member name, or `{Member:NestedType}` for a nested harness |
| Encoding | system ANSI code page, no byte order mark; Altium Designer writes CR LF line ends |

### 1.2 Conventions

**Requirement keywords.** The key words MUST, MUST NOT, REQUIRED, SHALL, SHALL NOT, SHOULD, SHOULD NOT,
RECOMMENDED, MAY and OPTIONAL are to be interpreted as described in RFC 2119.

**Informative notes.** Paragraphs and table cells beginning "NOTE:" are informative, as is any statement qualified by
"probably"; they describe a probable interpretation that is not part of the specification.

**Notation.** `⏎` stands for the line end (CR LF). `<x>` is a placeholder. A *definition* is one line of the file.

**Normative references.** RFC 2119; ABNF (RFC 5234) for the notation of §3; Windows ANSI code pages;
`SCHDOC-FORMAT.md` (the sheet records of §6).

**Citations.** Other specifications of this set are cited by file name, e.g. `SCHDOC-FORMAT.md` §8.7.

### 1.3 Conformance

* A **conforming reader** MUST follow §9.
* A **conforming writer** MUST produce files that follow §2–§5 and §8. It SHOULD write definitions the way Altium
  Designer does (§7.2) so that a file re-saved by Altium Designer compares cleanly.

### 1.4 Versions

There is **no version marker** in the file; all known files, of all Altium Designer versions, follow one grammar (§3). A
reader MUST NOT expect one.

---

## 2. Container and text encoding

### 2.1 File

A `.Harness` file is a plain text file with no header and no section structure. It is 0 bytes long or a sequence of
lines (§2.3).

**Name and place.** The file belongs to one schematic sheet and has the sheet's file name with the extension
`.Harness`, in the same folder; the set of harness types in the file is the set of connector types of that sheet
(§6.2). Altium Designer creates the file when a sheet with a harness connector is opened and its project compiled
(§7.1), and re-creates it if it is missing. A definition file listed in the project is a `[Document<n>]` section whose
`DocumentPath` names the `.Harness` file (`PRJPCB-FORMAT.md` §6.3; path forms §7.1); the Projects panel shows it under
*Settings* › *Harness Definitions Files* (`PRJPCB-FORMAT.md` §9.1). The project does not have to list it: Altium Designer creates and uses definition files next to the sheets of projects that do not list them.

### 2.2 Character encoding and byte order mark

* **No byte order mark.** Altium Designer writes none.
* Most files are ASCII. Non-ASCII bytes in type or entry names are in a single-byte or double-byte ANSI code page: `µ`
  (0xB5) as Windows-1252, and Chinese names as GBK double-byte sequences. The file therefore uses **the ANSI code page
  of the system that wrote it**; no code page is recorded. A reader SHOULD decode with the system ANSI code page and
  SHOULD fall back to Windows-1252 when it has no other information; a writer SHOULD keep names ASCII.
* Altium Designer loads a file with a UTF-8 BOM, a UTF-16 LE file with BOM and a Windows-1252 file without error, and
  rewrites the file on compile as ASCII/ANSI without BOM (§7.3). Whether it decodes the contents of BOM or UTF-16 files
  correctly is not specified. A writer MUST NOT emit a BOM or UTF-16. Altium Designer writes non-ASCII names as single
  ANSI bytes (`Ä` = 0xC4).

### 2.3 Line ends

Altium Designer writes **CR LF** after every line including the last. Files with LF-only line ends exist; Altium
Designer reads such a file and rewrites it with CR LF. A reader MUST accept CR LF and LF, and SHOULD accept a last line
without a line end. A writer MUST write CR LF and a line end after the last line.

An **empty file** (0 bytes) is valid: it defines no type. Altium Designer lists such a file as a harness definition
document in the Projects panel.

---

## 3. Grammar

```text
file        = *( line )
line        = [ blank ] / definition
definition  = [ lock ] type-name "=" [ entry *( "," entry ) ] CRLF
lock        = "LOCKED;"                          ; letter case: see §5.2
type-name   = 1*( any character except "=" )
entry       = member-name / nested
nested      = "{" member-name ":" type-name "}"
member-name = 1*( any character except "," and "{" and "}" )
blank       = CRLF
```

(ABNF-like; `CRLF` may be LF in a file that was not written by Altium Designer, §2.3.)

| Rule | Detail |
|---|---|
| One definition per line | blank lines may occur and define nothing |
| Split at the first `=` | type names contain no `=`; entry text after the first `=` contains no further `=` |
| Entries separated by `,` with no space | a space after a comma does not occur; a space *inside* a name does (§5.3) |
| No quoting or escaping | there is no way to write `,`, `{`, `}` or a line end inside a name; the backslash is not an escape (§5.3) |
| An empty entry list is legal | `ADC=⏎` |
| A trailing comma is not syntax | `BUS_A=A1,A2,A3,⏎` gives an empty last entry; Altium Designer does not write one |
| Comments | none: there is no comment syntax; Altium Designer reads comment-like lines as unlocked types and drops them at the next rewrite |

Names are compared as written; letter case, spaces and punctuation are part of the name (§5.1, §5.3).

---

## 4. Document model

The file is a **set of harness type definitions**:

* a definition has a **type name** (a harness type; the key), an optional **lock** flag and an ordered list of
  **entries**;
* each entry is either a **leaf** (a net, bus or other signal name) or a **nested harness** (a named member whose
  content is another harness type, §5.5);
* the **order of the definitions** and the **order of the entries** are stored and have meanings (§5.4, §5.6);
* each type name may appear once per file; the same type may appear in the files of several sheets and then MUST have
  the same entries (§6.4).

Nothing else is stored: no colours, positions, connector side or sizes. Those live in the sheet.

---

## 5. Definition reference

### 5.1 Type name

The text before the first `=` (after the optional lock prefix). It is the **harness type**: the value of the `Text` of
the harness type label (217 marked −1) of every connector of that type, and of the `HarnessType` key of the
harness entries (216), ports (18) and sheet entries (16) that carry the bundle (§6). Type names of connectors are
merged case-insensitively (see below).

| Fact | Detail |
|---|---|
| Characters | letters, digits, `_`, space, `-`, `.`, `/`, `+`, `&`, `*` |
| Empty type | a connector whose type is empty is written `=E1,E2` and raises *Harness Connector Type cannot be blank* |
| Spaces | a type name with a space is written as is: `A B=x.y,…` |
| `*` as a type name | a connector with no harness type (its −1 label holds `*`) is written as type `*` (`*=E1,E2`) |
| Case | two connectors whose types differ only in case (`alpha`, `Alpha`) give **one** line, that of the first (`alpha=z`): types are matched case-insensitively and the first spelling is written |

### 5.2 Lock prefix

A definition may start with the keyword **`Locked;`**, which protects the definition from Altium Designer's automatic
updates (§7.2). Altium Designer's documentation writes the keyword as `Locked;` and as `LOCKED`.

* Altium Designer **reads** `Locked;`, `locked;` and `LOCKED;` and a space after the semicolon (`Locked; Sp=S1`), and
  **always writes `LOCKED;`**. `Locked ;X=…` (space before the semicolon) is not a lock: it is read as a type with that
  name and dropped.
* No space between the keyword and the semicolon, or between the semicolon and the type name, is written.
* A locked definition is **not rewritten by Altium Designer**: a locked line `Alpha=A1` on a sheet whose connector
  has A1,A2 stays `LOCKED;Alpha=A1` and the compile reports the violation *Conflicting Harness Definition for Alpha*.
  Of several locked lines with the same type the first is kept and the others are dropped.
* A locked type is kept in the file even when no connector or port uses it, and even when the sheet has no harness
  connector at all. An unlocked line that no connector of the sheet uses is **removed** at the next compile. A locked
  type defines a harness for ports without connector: a port with `HarnessType=Solo` and a locked `Solo` line raises no
  violation.

### 5.3 Entry names

An entry is the name of one member of the harness. In a sheet it is the `Name` of a harness entry (216). At compile
time a member net is named `<bundle>.<entry>` only when a net label on the signal harness, or a harness port with
*Allow Ports to Name Nets* on, names the bundle; otherwise the member nets keep their pin-based names
(`SCHDOC-FORMAT.md` §8.7).

| Fact | Detail |
|---|---|
| Characters used inside names | letters, digits, `_`, `.`, `[`, `]`, `\`, `-`, `+`, `/`, `#`, `(`, `)`, space |
| Bus entries | bus notation is a literal part of the name: `SPARE[1..4]`, `D[7..0]`, `A[15..0]` |
| Overbar (active-low) names | the sheet's overbar convention appears literally: a backslash after each barred character, `C\S\` for CS with an overbar; `E\N\A\B\L\E\` is written literally |
| Spaces | inside a name only (e.g. `Data In`); never around `,` or `=` |
| Duplicate entries | `Dup=D1,D1` in a locked line is rewritten `Dup=D1` by Altium Designer; definitions that repeat an entry name exist |
| Case | preserved as written (e.g. `CLK_nREQ`, `Osc_En`); no case folding |
| Non-ASCII | ANSI code page bytes (§2.2) |

The backslash is data, not an escape; a reader MUST NOT interpret it.

### 5.4 Order of the entries

The entries of a definition are written in the order of the entries on the connector **from top to bottom**, i.e. in
ascending `DistanceFromTop` order, which may differ from the stored order of the entry records, for a connector whose
entries sit on its left or right side. The order for connectors whose entries sit on the top or bottom side is not
specified. A file that Altium Designer has not rewritten since the entries were moved on the sheet lists the same
members in an older order (§7.2); a reader MUST take the file's order as the member order of the *definition*.

### 5.5 Nested entries

An entry that carries another harness (a harness entry 216 with a `HarnessType`) is written `{Member:NestedType}`
where `Member` is the entry's `Name` and `NestedType` its `HarnessType`:

```text
DEBUG={MAIN:JTAG},{AUX:JTAG},DETECT
FIELD={CAN1:CAN1},{CAN2:CAN2}
```

* The member name may differ from the nested type (`{MAIN:JTAG}`) or equal it (`{CAN1:CAN1}`); a definition may consist
  of nested items only or mix nested and plain entries.
* The nested type is itself defined by a line of the same file or of a file of another sheet of the project
  (otherwise Altium Designer's documentation describes the project violation *Unknown Harness Type*).
* Altium Designer writes a harness entry with a `HarnessType` as `{Name:Type}`: `Outer=E1,{E2:Alpha}` for a connector
  `Outer` with entry `E1` and entry `E2` whose `HarnessType` is `Alpha`. A locked hand-written `{E1:Alpha}` line is
  kept unchanged; an unlocked one is removed when no connector uses it.
* A nested type is a separate definition, so the file has no recursive structure and no brace may be nested inside a
  brace.

### 5.6 Order of the definitions

The definitions of a file are written **sorted by type name** in the Windows "word sort" order (the culture-aware
comparison of Windows, `CompareStringEx` with default flags, identical for the en-US locale and the invariant locale);
neither ordinal (byte) order nor case-insensitive ordinal order gives the same result in general. Example: `MEM_ADDR`
is listed before `MEM1_CK`, which byte order puts the other way round. Locked lines are sorted with the others,
ignoring the `LOCKED;` prefix (§6.2). A reader MUST NOT depend on the order. A writer SHOULD sort the way Altium
Designer does to avoid a spurious difference; sorting in byte order is harmless.

---

## 6. Relation to the schematic sheet

### 6.1 Harness types in the sheet

A sheet holds the harness objects in its `Additional` stream (`SCHDOC-FORMAT.md` §2.4, §6.215–6.218):

* a **harness connector** (215) with child **harness entries** (216, `Name`, optional `HarnessType`) and exactly one
  harness type label (217, `IndexInSheet=-1`, `Text` = harness type, `*` for none);
* a **signal harness** (218) line joining a connector to a port or another connector.

The objects that pass a bundle to another sheet are ordinary records of the `FileHeader` stream: **ports** (18) and
**sheet entries** (16) with `HarnessType` set (`SCHDOC-FORMAT.md` §6.18, §6.16).

The definition file records the *shape* of the harness types those objects use. The compiler resolves a harness
reached through a port or sheet entry by looking its `HarnessType` up in the definition files of the project.

### 6.2 What Altium Designer writes (the pairing rule)

For a sheet `<name>.SchDoc`, the definition file `<name>.Harness` contains **one line for each distinct harness type
label of the harness connectors of the sheet**, with the entries of that connector (§5.4, §5.5). The lines are written
sorted by type name with locked lines in the same sequence, ignoring the `LOCKED;` prefix (`Alpha`, `Beta`,
`LOCKED;Keep`). Several connectors of type `*` give one line `*=…`. Two connectors of the same type with the same
entries give one line; with different entries they conflict (§6.4).

A harness **port** whose `HarnessType` has no connector on the same sheet contributes no line to this sheet's file;
its type is defined in the file of the sheet that holds the connector, or by a locked line (§5.2). A port with an
undefined type raises no *Unknown Harness Type* violation in a one-sheet project, so the compiler's check is not simply
"type absent from the files".

### 6.3 Sheets without connectors

A sheet with no harness connector gets no definition file. An existing file next to such a sheet is rewritten at the
compile to its locked lines only; it is not deleted. Unlocked lines without a connector are removed (§5.2).

### 6.4 One type, one shape

The same type name used in several connectors, sheets or files must carry the **same entries** across the whole
project. Two connectors of one type that carry different entries, or a locked line that differs from a connector, make
Altium Designer report *Conflicting Harness Definition*. Two connectors of one type with different entries on one sheet
give *Conflicting Harness Definition for Alpha* and the file gets the **union** of the entries in first-seen order
(`Alpha=A1,A2,A3`); the same across two sheets of a project gives the violation and each sheet's file keeps its own
entries; a locked line that differs from the sheet gives it as well.

The **order** of the entries may differ between the files of one project: the same type may be defined in two sheets'
files with the same members in a different order (`CLK=P,N` in one file, `CLK=N,P` in another), each file listing the
members in the order of its own sheet's connector (§5.4). Such a permutation does **not** raise *Conflicting Harness
Definition*. Entry names are also compared **case-insensitively**: entries `TXD,RXD` / `TxD,RxD` of one type on two
sheets give no conflict and each file keeps its own spelling, and type names differing only in case on two sheets
(`Bus` / `bus`) give none either, each file writing its own sheet's spelling (within one sheet the first spelling is
written, §5.1). So the conflict check compares the entry lists of one type as sets of names without regard to case. How
nested entries and duplicate names within one list are compared is not specified. A writer SHOULD still write the same
order and spelling everywhere; a reader checking for conflicts MUST compare the lists that way.

---

## 7. How Altium Designer maintains the file

### 7.1 Creation

Altium Designer **creates** the file automatically: when a sheet with harness connectors is opened and its project
compiled, a `.Harness` file with the sheet's name appears beside it, for example `*=E1,E2⏎` for connectors of no type
with entries `E1`, `E2`, or `Pair=P,N⏎` for a connector of type `Pair` with entries `P` and `N`. Sheets without a
harness connector get no file. Altium Designer's documentation states that a deleted file is re-created on the next
opening.

### 7.2 Updating

* Altium Designer **rewrites the definition file at every compile** (§7.3).
* A harness definition is generated when a harness connector is built with entries, and the definition follows later
  changes of the connector.
* A definition can be protected by locking it with the prefix of §5.2; a locked definition is not updated, and entries
  added graphically afterwards are not added to it and conflict with it.
* A definition file is created and managed automatically for every sheet that has harness connectors.
* A harness connector can also be defined **textually**: a line in a definition file defines a connector that can then
  be placed with *Place » Harness » Predefined Harness Connector*. Such a definition must be locked, because Altium
  Designer otherwise rewrites the file from the sheets (§5.2). According to Altium Designer's documentation, the
  *Predefined Harness Connector* dialog lists the harness types of the definition files of all open projects and of the
  Device Sheet folders.
* The file appears in the Projects panel folder *Settings* › *Harness Definitions Files* (`PRJPCB-FORMAT.md` §9.1).

### 7.3 Rewrite rules

At every compile Altium Designer rewrites the file of each sheet as follows:

| Situation | Result |
|---|---|
| connectors `Alpha` (A1,A2), `Beta` (B1..B3), no file | file created: `Alpha=A1,A2⏎Beta=B1,B2,B3⏎` |
| existing file with a reordered `Beta`, an unused `Zeta` and `Locked;Keep` | `Alpha`, `Beta` regenerated in connector order, `Zeta` removed, `LOCKED;Keep=K1,K2` kept and sorted with the others |
| `Locked;Alpha=A1`, connector A1,A2 | kept as `LOCKED;Alpha=A1`; violation *Conflicting Harness Definition for Alpha* |
| two `Alpha` connectors, entries A1,A2 / A1,A3 | `Alpha=A1,A2,A3`; same violation |
| lines starting `#`, `//`, `;`, blank lines, `Alpha = A1 , A2`, `Locked ;Sp2=…`, `Gamma=G1,G2,`, `Delta=D1;D2` | dropped; `Alpha=A1,A2` regenerated from the connector; `locked;`, `LOCKED;` and `Locked; ` lines kept as `LOCKED;` |
| connector `Outer` (E1, E2 with `HarnessType=Alpha`), connector `Alpha` | `Alpha=A1,A2⏎Outer=E1,{E2:Alpha}⏎` |
| port with `HarnessType=Solo`, locked or unlocked `Solo`, unlocked `Unl` | locked `Solo` kept, unlocked `Solo` and `Unl` removed; no *Unknown Harness Type* violation |
| connector with an empty type, connector without entries | `=E1,E2⏎NoEnt=⏎`; violation *Harness Connector Type cannot be blank* |
| file next to a sheet without connectors | reduced to its locked lines |
| file with LF only, UTF-8 BOM, UTF-16 or ANSI | loaded; rewritten ASCII/ANSI with CR LF, without BOM |
| duplicate locked lines, `Dup=D1,D1` | first kept, second dropped, `LOCKED;Dup=D1` |

A compile also reports *Unconnected Harness Entry* warnings for entries without wires; they do not affect the file.

---

## 8. Writer checklist

1. Write one line per harness type, `TypeName=Entry1,Entry2⏎`, entries in connector order (§5.4), lines sorted (§5.6),
   CR LF after each line including the last (§2.3), no byte order mark (§2.2), ASCII names where possible.
2. Write the lines for exactly the types of the harness connectors of the sheet, named after the sheet (§6.2).
3. Use `*` for a connector without a type (§5.1); keep names free of `,`, `=`, `{`, `}` and line ends (§3).
4. Write a nested harness entry as `{Member:Type}` and define `Type` too (§5.5).
5. To keep a line that has no connector on the sheet, prefix it with `LOCKED;` (§5.2): Altium Designer removes unlocked
   lines without a connector at the next compile, and always rewrites the file, so a hand-made file is only stable if
   every line either matches a connector exactly or is locked.
6. Never write an empty entry (trailing comma) or a duplicate entry name unless the sheet really has one (§5.3).
7. When producing a sheet, use the same type name in every connector, port and sheet entry that must meet (§6.4), and
   the same entries wherever the type occurs.

## 9. Reader checklist

1. Accept CR LF and LF, an optional last line end, blank lines, an empty file (§2.3).
2. Strip an optional `LOCKED;` / `Locked;` prefix (case-insensitively, §5.2) and split at the **first** `=` (§3).
3. Split entries at commas that are **outside braces**; parse `{Member:Type}` items (§5.5); keep other text verbatim,
   including `[ ]`, `\` and spaces (§5.3).
4. Tolerate an empty entry list, an empty last entry (trailing comma) and unknown content; do not fail (§3).
5. Decode text with the system ANSI code page, Windows-1252 as the fallback; do not require ASCII (§2.2).
6. Do not depend on the order of lines or entries; use the order of entries as the member order of the bundle (§5.4).
7. Never assume the file is complete or current: it may be stale (§5.4) and may lack types a sheet uses (§6.2).

---

## 10. Unresolved aspects

The following aspects are not determined by this specification.

| Topic | What is undetermined | Section |
|---|---|---|
| Entry order | The entry order for connectors whose entries are on the top or bottom side. | §5.4 |
| Undefined types | Which violation a port with an undefined type raises in a project of several sheets; when the file is rewritten without a compile (on open, on save). | §6.2, §7 |
| Encodings | Whether the contents of BOM and UTF-16 files are decoded correctly; the code page on a system other than Windows-1252. | §2.2 |
| Entry case | Whether nets of entries that differ only in case are joined. | §6.4 |
| Conflict check | How nested entries and duplicate names within one list are compared. | §6.4 |
| Predefined connectors | How a connector placed with *Place Predefined Harness Connector* is stored in the sheet. | §7.2 |
| Search | How definitions in the Device Sheet folders and in sheets of other projects are found. | §7.2 |
| Renamed sheets | Whether the definition file follows a sheet saved under another name. | §2.1 |
| Lock removal | Whether the lock keyword is removed when a locked definition is changed from the graphical side. | §5.2 |

---

## Appendix A. Examples

```text
*=E1,E2⏎                                       (two entries, no type)
Pair=P,N⏎                                      (type Pair)
SPI=C\S\,SCK,MOSI,MISO⏎                        (overbar CS, active low)
CTRL={BUS1:I2C},{DBG:JTAG},SPARE[1..4]⏎        (nested items and a bus entry)
LOCKED;LINK=TX_P,TX_N,RX_P,RX_N⏎               (locked)
ADC=⏎                                          (no entries)
```

## Appendix B. Related sheet records

| Record | Key | Role |
|---|---|---|
| 215 harness connector | – | the object a definition describes |
| 216 harness entry | `Name`, `HarnessType` | an entry of the line; `HarnessType` ⇒ nested `{Name:Type}` |
| 217 harness type | `Text` (`IndexInSheet=-1`) | the type name (the key of the line) |
| 218 signal harness | – | the thick line carrying the bundle |
| 18 port, 16 sheet entry | `HarnessType` | the bundle passed to another sheet |

## Appendix C. Glossary

* **Harness type**: the name of a harness; the key of a definition.
* **Harness entry**: one member of a harness (a net, bus or nested harness).
* **Harness connector**: the schematic object that exposes the entries of a harness as pins.
* **Definition file**: the `.Harness` file of one sheet.
* **Lock**: the `LOCKED;` prefix that protects a line from automatic updates.

## Licence

MIT License

Copyright (c) 2026 the HARNESS-FORMAT contributors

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
