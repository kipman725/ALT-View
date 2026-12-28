# Altium Designer `.Stackup` Layer Stack File Format Specification (unofficial)

Version 0.8 (draft)

**Origin of the information.** This specification is based on publicly available information and on analysis of layer
stack files saved by Altium Designer. No Altium program code was decompiled or examined.

**Status.** Unofficial draft. Not produced, endorsed or reviewed by Altium. Altium, Altium Designer, CircuitMaker and
Protel are trademarks of Altium LLC and its affiliates, used here only to identify the file format. Provided as is,
without warranty: it may be incomplete or wrong, and later versions of Altium Designer may change the format.

**Licence.** MIT License, Copyright (c) 2026 the STACKUP-FORMAT contributors; full text in the Licence section at the end.

## Contents

1. Introduction
2. Container and text encoding
3. Text records (`.Stackup`, `.PcbStackup`)
4. Value encoding
5. Document model
6. Key reference of the text format
7. The XML format (`.StackupX`, and the copy inside a PCB document)
8. Relation to the PCB document
9. The material library (`AltiumLibrary.xml`)
10. Behaviour of Altium Designer (loading, saving, templates)
11. Writer checklist
12. Reader checklist
13. Unresolved aspects

Appendix A. Enumerations · Appendix B. Glossary · Licence

---

## 1. Introduction

### 1.0 Scope

This document specifies the layer stack files of Altium Designer: the **`.Stackup`** file (a text file that stores
one layer stack), its sibling **`.PcbStackup`** (the same text format, written next to a PCB document), the XML
**`.StackupX`** file (the same layer stack as an XML document, which is also what a PCB document stores inside its
`Board6` record), and the **material library** XML (`AltiumLibrary.xml`) from which layer materials are taken. Its
purpose is interoperability: to let independently developed software read the layer order, thicknesses, materials, via
spans and impedance profiles of a stack, and write stack files that Altium Designer loads. It describes the data in the
files only, not the Altium Designer program.

The layer stack of a board is also stored inside the PCB document (`PCBDOC-FORMAT.md` §6.1.6). This document defines
the stand-alone files and the XML document form, and says how they correspond to the PCB document's tables (§8).

### 1.1 Overview

A layer stack file describes the physical build-up of a board: the ordered list of copper, plane, dielectric (core,
prepreg), solder-mask, overlay (silkscreen), coverlay, surface-finish and similar layers with their thickness,
material and electrical properties, plus the via spans that connect them, impedance profiles and, for rigid-flex
boards, several sub-stacks and the "branches" that place them in the board.

Altium Designer knows three layer stack document kinds, registered under these extensions:

| Extension | Document kind | Format | This document |
|---|---|---|---|
| `.stackup` | Layer stack document (`LsmDoc`) | text record, `\|KEY=VALUE\|…` (§3) | §3, §6 |
| `.pcbstackup` | the layer stack of a PCB document (`LsmPcbDoc`), saved by the layer stack editor next to the PCB (`<name>.PcbDoc.pcbstackup`) | same text record | §3, §6 |
| `.stackupx` | layer stack document, XML form (`LsmDocX`) | XML, namespace `http://altium.com/ns/LayerStackManager` | §7 |

A fourth, unrelated file, `AltiumLibrary.xml`, is the material library (§9).

```
|STACKUPVERSION=1|STACKUPDOCUMENTID={…}|…|LAYERMASTERSTACK_V8ID={…}|…|LAYER_V8_0LAYERID=16973830|…        (.stackup, one line)

<StackupDocument SerializerVersion="1.1.0.0" Version="2.1.0.0" Id="…" … xmlns="http://altium.com/ns/LayerStackManager">   (.stackupx)
  <FeatureSet>…</FeatureSet> <TypeExtensions /> <Stackup Type="Standard" …><Stacks>…</Stacks>…</Stackup>
</StackupDocument>
```

The Layer Stack Manager offers the formats under *File » Save As* (`*.stackup`, `*.stackupx`) and *File » Load Stackup
From File* (`*.stackup`). Altium Designer lists the `*.stackup` files of its template folder in *Preferences » Data
Management » Templates*.

### 1.2 Conventions

**Requirement keywords.** The key words MUST, MUST NOT, REQUIRED, SHALL, SHALL NOT, SHOULD, SHOULD NOT, RECOMMENDED,
MAY and OPTIONAL are to be interpreted as described in RFC 2119.

**Informative notes.** Paragraphs and table cells beginning "NOTE:" are informative, as is any statement qualified by
"probably"; they describe a probable interpretation that is not part of the specification.

**Normative references.** RFC 2119; Extensible Markup Language (XML) 1.0; RFC 3629 (UTF-8); RFC 1950 (ZLIB compressed
data format); RFC 4648 (Base64 encoding); ISO 8601 (representation of dates and times); `PCBDOC-FORMAT.md` (V7 layer
ids and the PCB document's layer tables).

**Citations.** Other specifications of this set are cited by file name, e.g. `` `SCHDOC-FORMAT.md` §6.1 ``.

**Notation.** `<n>` in a key name stands for a decimal number written without leading zeros, starting at 0 unless
stated otherwise (`LAYER_V8_<n>NAME`). `{G}` stands for a GUID in braces. A *key family* is a set of keys that differ
only in such a number.

### 1.3 Conformance

* A **conforming reader** MUST read every file of §1.4 and MUST follow §12.
* A **conforming writer** MUST produce files that follow §2–§7 and §11. A writer SHOULD write the keys Altium Designer
  writes, in its order (§6), so that its files compare cleanly with files re-saved by Altium Designer.

### 1.4 Versions and eras

| Document | Value |
|---|---|
| `.stackup`, `STACKUPVERSION` | `1` |
| `.stackupx` / embedded XML, `StackupDocument@SerializerVersion` | `1.1.0.0` |
| `.stackupx` / embedded XML, `StackupDocument@Version` | `2.1.0.0`, `2.0.0.0`, `1.0.0.0` |
| written by Altium Designer 26 | `STACKUPVERSION=1`; `SerializerVersion="1.1.0.0"`, `Version="2.1.0.0"` (2.1.0.0 is the current XML version) |

The text format has two **eras** that differ in the keys present (both have `STACKUPVERSION=1`):

* **Era S1** (no byte-order mark, record ends with `|`): the stack of a whole board as it was saved by older Altium
  Designer releases: all layers of the board (stack layers, then Mechanical 1–32 or more), no `STACKUPDOCUMENTID`, no
  features, no `TYPEID`, no `$LSM$` keys. Era S1 files usually add `LAYERMASTERSTACK_VAULT_GUID` and
  `LAYERMASTERSTACK_REVISION_GUID`.
* **Era S2** (UTF-8 byte-order mark, no trailing `|`): written by releases that have the Layer Stack Manager of Altium
  Designer 20 and later: a document id, a revision id and date, the feature list, one `TYPEID` per layer, the `$LSM$`
  property mirror, via spans, impedance profiles and branches. Only the stack layers are listed.

The XML document versions: `Version` 1.0.0.0 has no roughness attributes, no `Branches`, no `IsShared`; 2.0.0.0 adds
the roughness attributes of `Stackup`; 2.1.0.0 adds `IsShared` and, optionally, `Branches` and `RealisticRatio`,
`CopperResistance`, `ViaPlatingThickness`, `AmbientTemperature` and `TemperatureRise` (§7.1, §7.2). `Branches` does not
occur in a document of `Version` 1.0.0.0 or 2.0.0.0.

---

## 2. Container and text encoding

### 2.1 Files

* `.stackup` and `.pcbstackup`: one line of text with no line terminator at all.
* `.stackupx`: an XML 1.0 document without an XML declaration. Altium Designer *Save As* writes a `.stackupx` with a
  UTF-8 byte-order mark, no XML declaration, CRLF line ends, two spaces of indentation per level and empty elements as
  `<X />`. Files from other sources may use LF line ends. The documents inside PCB documents have no declaration and use
  CRLF.
* The *Load Stackup From File* dialog of the Layer Stack Manager offers the filter `All Stackup Documents
  (*.stackup;*.stackupx;*.lsx)`. The content of a `.lsx` file is not specified (§13).
* The embedded XML form is stored as base64 of a zlib stream in the `V9_STACKCUSTOMDATA` key of `Board6` (§8.2).

None of the formats is a compound file or has a binary header. A reader MUST reject files that do not start with `|`
(text) or `<` (XML) after an optional byte-order mark.

### 2.2 Text encoding

* **Text record.** Era S2 files and `.pcbstackup` files start with the UTF-8 byte-order mark `EF BB BF`; era S1 files
  have none. Keys are ASCII. Altium Designer writes non-ASCII text as **UTF-8**: a layer named `Ünïcode` is saved as
  `LAYER_V8_<n>NAME=` and `LAYER_V8_<n>_{s}NAME=` followed by the bytes `C3 9C 6E C3 AF 63 6F 64 65`. A reader SHOULD
  decode era S2 files (with BOM) as UTF-8; for era S1 files (no BOM) the encoding of non-ASCII text is not specified,
  and a reader SHOULD try UTF-8 and fall back to the ANSI code page.
* **XML.** UTF-8. Files written by Altium Designer carry a BOM; files from other sources may have none. Non-ASCII names
  are written as UTF-8 characters, not as character references. The copy inside a PCB document starts with a
  replacement character: usually the single byte `?` (0x3F) where a byte-order-mark character stood before the text was
  converted to the PCB document's ANSI code page; a true UTF-8 BOM and the bytes `EF BF BD 3F` also occur. Altium
  Designer 26 writes the `?` form. A reader MUST skip a leading `?`, a UTF-8 BOM or a U+FEFF before `<`.

---

## 3. Text records (`.Stackup`, `.PcbStackup`)

### 3.1 Grammar

```
file   = [BOM] "|" { key "=" value "|" } 
```

* The record is a single line: it begins with `|`, every field is `KEY=VALUE`, every field is followed by `|`
  (the last one too, in era S1: those files end in `|`; era S2 files end after the last value without a closing `|`).
  This is the "property text" grammar that `Board6` of a PCB document uses (`PCBDOC-FORMAT.md` §3.2).
* The key ends at the first `=`; the value runs to the next `|`. A value cannot contain `|`; no escaping is used.
* Key names are upper-case, except the property mirror `$LSM$<Name>` (§6.7), whose name keeps the camel-case of the XML
  property it mirrors, and `Zdif`, `Ze`, `Zo` in `_ELECTRICPARAMS_` keys.
* Keys are not unique by position but by name: `LAYERMASTERSTACK_V8ID` is written twice with the same value in era S1.
  A reader MUST accept a repeated key and use the last (or first) value.
* Numbers inside key names (`LAYER_V8_<n>…`) count from 0 without gaps. Keys of one object are adjacent (§6).

### 3.2 Key order

The order of the key groups is fixed within an era (§6): header, features, master stack, substacks, layers, via spans,
impedance profiles, trace impedances, branches. Within a layer group the order depends on the layer type (§6.5).
Altium Designer does not need the order on reading (§10.2).

---

## 4. Value encoding

### 4.1 Lengths

A length is a decimal number immediately followed by a unit: `mil`, `mm`, `um` or `m`. The unit of the layer lengths
(`DIELHEIGHT`, `COPTHICK`, `$LSM$Thickness`, …) is the document's length unit, `DISPLAYUNIT` (§6.1): 0 → `mm`,
1 → `mil`; a file with `DISPLAYUNIT=1` may still hold some values in `mm`. Altium Designer 26 writes every `.stackup`
with `DISPLAYUNIT=1` and all lengths in `mil`, whatever the loaded file had and whatever unit the Layer Stack Manager
shows; a file with `DISPLAYUNIT=0` and `mm` lengths, saved unedited, is written with `DISPLAYUNIT=1` and the same
lengths in `mil`, and it opens showing mil. A reader MUST accept both units in every length key. Other units:
`um` (`$LSM$Thickness`, `ROUGHNESSFACTORSR`) and `m` (`0m`, intrusions). Numbers have an optional fractional part and
up to 15 significant digits (`0.1118671245mm`, `3.937mil`, `0.190090908691406mm`); a reader MUST convert at
1 mil = 0.0254 mm.

### 4.2 Other dimensioned values

| Form | Example | Used by |
|---|---|---|
| mass | `1oz`, `0.5oz`, `2oz`, `28.34952g` | `$LSM$Weight` (§6.7) |
| frequency | `1GHz`, `1MHz` | `$LSM$Material.Frequency` |
| temperature | `180C`, `20C` | `$LSM$Material.GlassTransTemp`, `…AMBIENTTEMPERATURE`, `…TEMPERATURERISE` (`356F` also occurs in XML) |
| percentage | `62%`, `2%`, `10%` | `…Resin`, `…ROUGHNESSFACTORRF`, `TOLERANCE`, `IMPEDANCEERROR` |
| resistance | `17.24nohm` | `COPPERRESISTANCE` |
| impedance | `50ohm`, `100.76579ohm`, with `Z`/`Zo`/`Ze`/`Zdif` | impedance profiles and calculated results |
| per-length electrical | `146.274ps/in`, `6.98ns/m`, `349nH/m`, `139pF/m` | `_ELECTRICPARAMS_TP`, `_L`, `_C` |
| plain numbers | `4.4`, `0.02`, `3` | `DIELCONST`, `LossTangent`, enumerations |
| booleans | `True` / `False` (S2), `TRUE` / `FALSE` (S1, and the `USEDBYPRIMS` and `SERVICE` keys of the S1 layer tables) | bool keys |
| GUID | `{00000000-0000-0000-0000-000000000000}` | all ids, upper-case with braces in the text format; lower-case without braces in XML |
| date | `01/02/2025 03:04:05` | `STACKUPDOCUMENTREVISIONDATE`: `MM/DD/YYYY HH:MM:SS` (§6.1) |

A reader MUST read booleans case-insensitively (`True`, `TRUE`, `False`, `FALSE` all occur).

### 4.3 Identifiers

* Ids are GUIDs: upper-case with braces in the text format, lower-case without braces in the XML format. A converter
  MUST change the form.
* Layer ids (`LAYER_V8_<n>ID`) are stable identities that other keys refer to by GUID (§5.2).
* `LAYERID` is the V7 layer id of the physical layer, in the numbering of `PCBDOC-FORMAT.md` §5.7.2; Appendix A.6
  lists the known values. In the files of this document Altium Designer 26 assigns the copper ids by position (§6.6),
  so an internal plane can carry a mid-layer (signal family) id; the layer's `TYPEID` (A.5), not the id's family,
  tells a plane from a signal layer.

---

## 5. Document model

### 5.1 Objects

```
Stack document
 ├── features                         (which Layer Stack Manager features are enabled)
 ├── master stack                     (document-wide settings: style, units, roughness, copper, temperatures)
 ├── sub-stacks (1..n)                (one "Board Layer Stack" for a normal board; several for rigid-flex)
 ├── layers (n × stack layers)        (one list; each layer is "in" each sub-stack through a context)
 ├── via spans (per sub-stack)        (thru, blind, buried, micro vias: first layer → last layer)
 ├── drill spans                      (back-drill spans; XML only)
 ├── impedance profiles (1..n)        (single / differential, impedance goal, tolerance)
 │    └── trace impedances            (one calculation per profile, sub-stack and signal layer)
 └── branches (1..n)                  (rigid-flex: where each sub-stack applies on the board)
      └── branch sections → section stacks
```

The text format writes these objects as parallel key families (§6); the XML format nests them (§7). §7.6 gives the
mapping.

### 5.2 Cross-references

| Reference | Key (text) | Refers to |
|---|---|---|
| layer → sub-stack | `LAYER_V8_<n>_{substack}CONTEXT` etc. (the GUID is part of the key) | `LAYERSUBSTACK_V8_<s>ID` |
| via span → layers | `VIASPAN_V8_{substack}_<i>FIRSTLAYERID`, `…LASTLAYERID` | `LAYER_V8_<n>ID` |
| trace impedance → profile, layer, sub-stack, reference planes | `PROFILEID`, `LAYERID`, `SUBSTACKID`, `TOPREFID`, `BOTREFID` | `IMPEDANCEPROFILE_V8_<p>ID`, `LAYER_V8_<n>ID`, `LAYERSUBSTACK_V8_<s>ID` |
| branch section stack → sub-stack | `BRANCHSECTIONSTACK_V8_…LAYERSTACKID` | `LAYERSUBSTACK_V8_<s>ID` |
| master id = document id | `LAYERMASTERSTACK_V8ID` = `STACKUPDOCUMENTID` | (era S2) |

### 5.3 Layers and sub-stacks

All layers of the document are written in **one list** from the top of the board to the bottom (top overlay, top solder,
top copper, dielectrics and copper, bottom copper, bottom solder, bottom overlay; era S1 adds Top Paste before and
Bottom Paste after, and the mechanical layers last). Each sub-stack uses a subset of the list:

* `LAYER_V8_<n>_{substack}CONTEXT` = 0 when the layer belongs to that sub-stack, 1 when it does not. The value 1 is
  rare in stand-alone files (it can occur on the paste and mechanical layers of an era S1 file). In a PCB document a
  flex sub-stack has 1 on the layers it leaves out (`PCBDOC-FORMAT.md` §6.1.6.2);
* `LAYER_V8_<n>_{substack}USEDBYPRIMS`: the layer is used by primitives of the PCB;
* `LAYER_V8_<n>_{substack}NAME`: the layer's name in that sub-stack (era S2);
* `LAYER_V8_<n>_{substack}SHARED` = 0: era S2, rigid-flex; the XML equivalent is `Layer@IsShared`.

A normal board has one sub-stack named `Board Layer Stack`. The sub-stack table is optional in era S1: a file can lack
the `LAYERSUBSTACK_V8_…` keys although its layers carry `_{substack}CONTEXT` keys (§6.4). In a rigid-flex board the
rigid and flex sub-stacks share layers (the same copper layer GUID appears in both with `CONTEXT` 0).

### 5.4 Heights and the stack summary

The heights of the stack layers add up to the board thickness. Altium stores, per layer, the thickness in two places
(§6.6): the dielectric/copper keys (`DIELHEIGHT`, `COPTHICK`) and the property mirror (`$LSM$Thickness`); the two
normally hold the same value. §10.3 describes what happens when they differ.

---

## 6. Key reference of the text format

### 6.1 Header

| Key | Era | Values | Meaning |
|---|---|---|---|
| `STACKUPVERSION` | S1, S2 | `1` | format version |
| `STACKUPDOCUMENTID` | S2 | `{G}` | document id; equals `LAYERMASTERSTACK_V8ID` |
| `STACKUPDOCUMENTREVISIONID` | S2 | `{G}` | id of this revision: new when a stack edited in the session is saved; a save of an unedited stack keeps the loaded id and date |
| `STACKUPDOCUMENTREVISIONDATE` | S2 | `MM/DD/YYYY HH:MM:SS` | time of that revision. Altium Designer writes it in UTC for a new revision (equal to the XML `RevisionDate` of the same save). A `.stackupx` loaded and saved as `.stackup` gets the XML `RevisionDate` converted to **local** time, so the zone of this key depends on the source; a reader SHOULD NOT rely on it |
| `FEATURE_<n>ID`, `FEATURE_<n>NAME` | S2 | n = 0, 1; 0..2 in rigid-flex; 0..3 with *Rigid/Flex (Advanced)* | enabled features (A.9): `Standard Stackup` or `Printed Electronics`, `Impedance Calculator`, `Rigid/Flex`, `Rigid/Flex (Advanced)` |
| `DISPLAYUNIT` | S1, S2 | `0`, `1` | the unit of the lengths in the file: 0 `mm`, 1 `mil` (§4.1). Not the editor's display unit: Altium Designer 26 ignores it on load (opens in mil) and always writes `1` (§4.1) |

### 6.2 Master stack

| Key (prefix `LAYERMASTERSTACK_V8`) | Era | Values | Meaning |
|---|---|---|---|
| `ID`, `NAME` | S1, S2 | `{G}`, `Master layer stack` | master stack id and name |
| `TYPE` | S2 | `0`, `1` | the stackup type (A.13): 0 = standard stack; 1 with the *Printed Electronics* feature, the text form of `Stackup@Type="Printed"` |
| `ISFLEX` | S1, S2 | `False` | |
| `SHOWTOPDIELECTRIC`, `SHOWBOTTOMDIELECTRIC` | S1, S2 | `True`/`False` | show the top/bottom solder dielectric in the editor |
| `STYLE` | S1, S2 | `0`, `1`, `3` | layer stack style (A.1) |
| `SYMMETRIC` | S2 | `True` | the stack is mirror-symmetric (editing aid) |
| `LIBRARYCOMPLIED` | S2 | `False` | layers checked against the material library |
| `ROUGHNESSTYPE`, `ROUGHNESSFACTORSR`, `ROUGHNESSFACTORRF` | S2 | `NoRoughness`; `0.1um`/`0um`; `2%`/`1%` | copper roughness model (A.8) |
| `REALISTICRATIO`, `COPPERRESISTANCE`, `VIAPLATINGTHICKNESS`, `AMBIENTTEMPERATURE`, `TEMPERATURERISE` | S2 | `True`, `17.24nohm`, `0.6mil`, `20C`, `50C` | board-level analysis settings; also at the same names in the XML `Stackup` element |
| `LAYERMASTERSTACK_VAULT_GUID`, `LAYERMASTERSTACK_REVISION_GUID` | S1 | empty value | The meaning of these keys is not specified (§13). NOTE: they probably identify a Workspace *Layerstack* item and its revision; stackups can be stored as Workspace items of that type (*File » Load Stackup From Server*, *Save to Server*). |

### 6.3 Features

`FEATURE_<n>ID`/`NAME` pairs (S2). GUIDs in Appendix A.9.

### 6.4 Sub-stacks

| Key (prefix `LAYERSUBSTACK_V8_<s>`) | Values | Meaning |
|---|---|---|
| `ID`, `NAME` | `{G}`, `Board Layer Stack` | |
| `SYMMETRIC` | `True` | S2 only |
| `ISFLEX` | `False` | |
| `SHOWTOPDIELECTRIC`, `SHOWBOTTOMDIELECTRIC` | bool | |
| `TYPE` | `1` (S1), `0` (S2) | S1 writes 1 and S2 writes 0 for the ordinary board sub-stack. In the PCB document's `V9_SUBSTACK<s>_TYPE` the ordinary board substack is 1 (`PCBDOC-FORMAT.md` §6.1.6.1). The value belongs to the container, not to the stack: *Save As* from the Layer Stack Manager of a PCB whose sub-stack has `V9_SUBSTACK0_TYPE=1` writes the same sub-stack (same `ID`) with `TYPE=0`, and a `.stackupx` loaded into a PCB is saved there with `V9_SUBSTACK0_TYPE=1`. A writer of a `.stackup` writes 0. What 0 and 1 name is not specified (§13) |
| `USEDBYPRIMS` | `TRUE` (S1), `False` (S2) | |
| `SERVICE` | `FALSE` (S1), `False` (S2) | |
| `LIBRARYCOMPLIED`, `TEMPLATEID` | S2 | template id `{G}` the sub-stack was made from |

The sub-stack table is optional in S1: a file may have no `LAYERSUBSTACK_V8_` keys although its layers have
`_{substack}CONTEXT`/`USEDBYPRIMS` keys with a substack GUID.

### 6.5 Layers (`LAYER_V8_<n>…`)

Written in this order, `n` from 0:

| Key | Era | Meaning |
|---|---|---|
| `LAYERID` | S1, S2 | V7 layer id, decimal (A.6). In S1 files it can be **absent** for inner layers, which write `TYPE=SIGNAL` or `TYPE=DIELECTRIC` in its place (§6.6). Altium Designer 26 writes `LAYERID` for every layer, also for layers just added in the Layer Stack Manager, and assigns the ids by position (§6.6) |
| `ID` | S1, S2 | layer GUID |
| `TYPEID` | S2 | layer type GUID (A.5) |
| `NAME` | S1, S2 | display name |
| `ISHIDDEN` | S2 | `False` for ordinary layers; `True` for the hidden layers of a printed-electronics stack (A.5) |
| `USEDBYPRIMS` | S1, S2 | `TRUE/FALSE`, `True/False` |
| dielectric keys, copper keys (§6.6) | | |
| `$LSM$<Property>` (§6.7) | S2 | property mirror |
| `_{substack}CONTEXT`, `…USEDBYPRIMS`, `…NAME`, [`…SHARED`] | S1 (first two), S2 (all) | per sub-stack (§5.3) |
| `MECHENABLED`, [`MECHKIND`] | S1 mechanical layers | layer enabled in the board |

In S1 the per-substack keys come before the dielectric/copper keys, in S2 after the `$LSM$` keys.

### 6.6 Dielectric and copper keys

| Key | Layers | Values |
|---|---|---|
| `DIELTYPE` | dielectrics, solder masks | dielectric type (A.3): solder masks 3, prepregs 2, cores 1, other dielectrics 0 |
| `DIELHEIGHT` | same | length (§4.1) |
| `DIELCONST` | same | relative permittivity (`3.5`, `3.8`, `4.4`, `4.05`, `4.5`, `4.6` …) |
| `DIELMATERIAL` | same | material name (`Solder Resist`, `FR-4`, `2313`, `7628`, `2116`, empty) |
| `COPTHICK` | signal and plane layers | copper thickness (`1.378mil` = 1 oz is the commonest) |
| `COMPONENTPLACEMENT` | signal and plane layers | `0` none, `1` top (body up), `2` bottom (body down) (A.4) |
| `COPPERORIENTATION` | signal and plane layers (S2) | `0` / `1` (A.7) |
| `PULLBACKDISTANCE` | planes | length |
| `COVERLAY_EXPANSION` | solder-mask layers | `0mm`/`0mil` |
| `TYPE` | S1 only | `SIGNAL` or `DIELECTRIC`: written as the **first** key of a layer group in place of `LAYERID`, for inner copper layers (`Mid Layer 1`, `Mid Layer 2`) and cores (`Core 1`) that have no V7 id. Altium Designer 26 never writes it, also not for layers added in the Layer Stack Manager |

**V7 ids written by Altium Designer 26** (§10.2, §10.4): on every save the ids are numbered by position from the top:
the top copper layer 16777217, the inner copper layers 16777218, 16777219, … in order, the bottom copper layer
16842751, the dielectrics (cores, prepregs and other dielectrics alike) 17039361, 17039362, … in order; overlays and
solder masks keep their fixed ids. A `TYPE=SIGNAL` layer of an S1 file therefore becomes the next mid-layer id and a
`TYPE=DIELECTRIC` layer the next dielectric id; a layer inserted in the middle shifts the ids of the layers below it
(e.g. `Layer 2`, 16777219 before, 16777221 after two copper layers were added above it). A V7 id is not a stable
identity of a layer in these files; the layer `ID` GUID is (it is kept for all existing layers when a layer is
inserted). This numbering by position belongs to the stand-alone files: in a PCB document the dielectric ids are
identities that need not follow the layer order (`PCBDOC-FORMAT.md` §5.7.2, §6.1.6.2).

S1 files list `DIEL*` keys only for solder masks and dielectrics and `COPTHICK` for copper; S2 writes a layer's
`TYPEID` and the `$LSM$` mirror in addition. The keys `DIELTYPE`, `DIELCONST`, `DIELHEIGHT`, `DIELMATERIAL`,
`COPTHICK`, `COMPONENTPLACEMENT`, `COPPERORIENTATION`, `PULLBACKDISTANCE`, `COVERLAY_EXPANSION` are the same names that
the `V9_STACK_LAYER<i>_` family of the PCB document uses (`PCBDOC-FORMAT.md` §6.1.6.2).

### 6.7 Property mirror `LAYER_V8_<n>$LSM$<Property>` (S2)

One key per property of the layer; the name and value are those of the XML `Property` element (§7.5), the value
written as text with a unit:

`Thickness`, `Material`, `DielectricConstant`, `LossTangent`, `Weight`, `Process`, `ComponentPlacement`,
`CopperOrientation`, `CoverlayExpansion`, `PullbackDistance`, `Material.Description`, `Material.Manufacturer`,
`Material.Frequency`, `Material.Constructions`, `Material.Resin`, `Material.GlassTransTemp`, `Material.Color`,
`Material.Solid`, `MaterialDescription`.

Which properties a layer type has is in §7.5. Where a key exists in both forms the values normally agree:
`$LSM$Thickness` = `DIELHEIGHT` or `COPTHICK`, `$LSM$DielectricConstant` = `DIELCONST`, `$LSM$Material` =
`DIELMATERIAL` for dielectrics, `$LSM$ComponentPlacement` = `COMPONENTPLACEMENT`. `LossTangent` and `Weight` exist only
in the mirror: the text form has no `DIELLOSSTANGENT` key, although the PCB document has one (§8.1); Altium Designer
does not write it to a `.stackup`, also for stacks with a loss tangent.
The order of the mirror keys within one layer is not stable: two saves of the same stack by Altium Designer can write
`$LSM$Material` before and after `$LSM$DielectricConstant`; readers MUST NOT depend on it.

### 6.8 Via spans (S2)

`VIASPAN_V8_{substack}_<i>…`, one group per via span of the sub-stack, `i` from 0:

| Suffix | Values | Meaning |
|---|---|---|
| `ID` | `{G}` | |
| `NAME` | `Thru 1:6`, `Thru 1:2`, `Thru 1:4`, `Buried 2:7` | automatic name: type and layer numbers (copper layer index from the top, 1 based) |
| `TYPE` | `0`…`4` | via span type (A.10): 0 through, 1 blind, 2 buried, 3 stacked micro, 4 skip micro |
| `FIRSTLAYERID`, `LASTLAYERID` | `{G}` | layer ids of the first and last copper layer of the span |
| `SYMMETRIC` | `False` | |
| `CUSTOMNAME` | `Via1` | user name (XML `CustomName`) |

### 6.9 Impedance profiles (S2)

`IMPEDANCEPROFILE_V8_<p>…`:

| Suffix | Values | Meaning |
|---|---|---|
| `ID`, `NAME` | `{G}`, `S50`, `D90`, `D100` | automatic name: `S` single or `D` differential plus the impedance |
| `DESCRIPTION` | free text | user description |
| `TYPE` | `0` single, `1` differential | impedance profile type (A.11); the coplanar types 2, 3 are known in XML only |
| `IMPEDANCE`, `TOLERANCE` | `50ohm`, `10%` | goal impedance and tolerance |

### 6.10 Trace impedances (S2)

`TRACEIMPEDANCE_V8_<t>…`, one group per (profile, sub-stack, signal layer):

| Suffix | Values | XML attribute (§7.7) |
|---|---|---|
| `LAYERID` | `{G}` of the signal layer | `LayerId` |
| `SUBSTACKID` | `{G}` | `StackId` |
| `PROFILEID` | `{G}` | the enclosing `ImpedanceProfile` |
| `DIFFERENTIAL` | bool | `IsDifferential` |
| `TOPREFID`, `BOTREFID` | `{G}` of the reference planes | `TopRefLayerId`, `BottomRefLayerId` |
| `WIDTH`, `GAP` | lengths | `TraceWidth`, `TraceGap` |
| `CALCMODE` | `1`, `3` | `CalcMode` (A.12): 1 trace width, 3 impedance |
| `IMPEDANCEERROR` | `0.98%` | `ImpedanceError` |
| `TLTYPENAME` | `Offset Stripline`, `Coated Microstrip`, `Edge-Coupled Coated Microstrip`, `Edge-Coupled Offset Stripline` | `TLTypeName` (transmission-line model) |
| `HASPLATING`, `USESOLDERMASK` | bool | `HasPlating`, `UseSolderMask` |
| `CLEARANCETOPLANE` | `5mil` | `ClearanceToPlane` |
| `COATEDHEIGHT1`, `COATEDHEIGHT2` | `0.4mil` | `CoatedHeight1`, `CoatedHeight2` |
| `ETCH` | `5` | `EtchFactor` |
| `_ELECTRICPARAMS_Z`, `_Zo`, `_Ze`, `_Zdif`, `_TP`, `_L`, `_C` | impedance, per-length values | `ElectricParameters@Z/Zo/Ze/Z…/TP/L/C` (the results of the calculation) |

### 6.11 Branches (S2)

For rigid-flex placement; a normal board has one branch `Board` with one section `Branch Section-1` and one section
stack that points at the board's only sub-stack:

| Key | Values |
|---|---|
| `BRANCH_V8_<b>ID`, `…NAME` | `{G}`, `Board` |
| `BRANCHSECTION_V8_{branch}_<c>ID`, `…NAME` | `{G}`, `Branch Section-1` |
| `BRANCHSECTIONSTACK_V8_{branch}_{section}_<d>` + `ID`, `SOURCE` (0), `DESCRIPTION`, `ISLEFTINTRUSUONSLINKED` (sic), `INTRUSIONLEFTBOTTOM`, `INTRUSIONLEFTTOP`, `ISRIGHTINTRUSIONLINKED`, `INTRUSIONRIGHTBOTTOM`, `INTRUSIONRIGHTTOP` (`0m`), `LAYERSTACKID`, `MATERIALUSAGE` (0) | the section stack, referring to its sub-stack by `LAYERSTACKID` |

The key name `ISLEFTINTRUSUONSLINKED` is misspelled; a writer MUST keep the spelling. The XML names are
`IsLeftIntrusionsLinked` etc. (§7.8). `MATERIALUSAGE` 0 = `Common`, 1 = `Individual` (the substack's *Material Usage*
property, §7.8).

### 6.12 `.PcbStackup` files

`.pcbstackup` files are named `<board>.PcbDoc.pcbstackup` and stored next to PCB documents. They use the era-S2
grammar and keys of this section (BOM, no trailing `|`) and add nothing the `.stackup` files lack; their layer list
holds the board's stack layers only, in the board's stack. Their `STACKUPDOCUMENTID` equals `LAYERMASTERSTACK_V8ID` as
in a `.stackup`. How these ids relate to the PCB document's `V9_MASTERSTACK_ID` is not specified (§13); the XML
document `Id` of an embedded document is **not** the PCB document's `V9_MASTERSTACK_ID` (§8.1).

---

## 7. The XML format (`.StackupX`, and the copy inside a PCB document)

The same stack as an XML document in the namespace `http://altium.com/ns/LayerStackManager`.

### 7.1 Document skeleton

```xml
<StackupDocument SerializerVersion="1.1.0.0" Version="2.1.0.0" Id="…" RevisionId="…" RevisionDate="2025-01-02T03:04:05.1234567Z"
                 xmlns="http://altium.com/ns/LayerStackManager">
  <FeatureSet>
    <Feature Id="c8939e8a-fd0e-4d52-8860-b7a98f452016">Standard Stackup</Feature>
    <Feature Id="e3df2b86-5f1b-49ca-b266-d1ae57f0ba6f">Impedance Calculator</Feature>
  </FeatureSet>
  <TypeExtensions />
  <Stackup Type="Standard" IsSymmetric="True" RoughnessType="NoRoughness" RoughnessFactorSR="0.1um" RoughnessFactorRF="2%">
    <Stacks>
      <Stack Id="…" Name="Board Layer Stack" IsSymmetric="True" TemplateId="…">
        <Layers> <Layer Id="…" TypeId="…" Name="Top Overlay" IsShared="True"> <Properties />  </Layer> … </Layers>
        <ViaSpans> <ViaSpan Id="…" AutoName="Thru 1:4" Type="ThruVia" StartLayerId="…" StopLayerId="…" /> </ViaSpans>
        <DrillSpans />
      </Stack>
    </Stacks>
    <ImpedanceProfiles />
    <Branches> <Branch Id="…" Name="Board" Description=""> <Sections> … </Sections> </Branch> </Branches>
  </Stackup>
</StackupDocument>
```

Element order: `StackupDocument` holds `FeatureSet`, `TypeExtensions`, `Stackup`; `Stackup` holds `Stacks`,
`ImpedanceProfiles` and, optionally, `Branches`, in this order; each `Stack` holds `Layers`, `ViaSpans`, `DrillSpans`.
A writer SHOULD write this order; a reader SHOULD NOT depend on it.

| Element | Occurrence | Notes |
|---|---|---|
| `FeatureSet/Feature` | always | `Id` GUIDs of A.9; text is the feature name |
| `TypeExtensions` | always | empty |
| `Stackup` | always | `Type` `Standard` or `Printed` (printed-electronics stack, A.13) |
| `Stacks/Stack` | one or more | |
| `ImpedanceProfiles` | always | may be empty |
| `Branches` | optional | `Version` 2.1.0.0 only |

### 7.2 `StackupDocument` and `Stackup` attributes

| Attribute | Values | Meaning |
|---|---|---|
| `SerializerVersion` | `1.1.0.0` | |
| `Version` | `2.1.0.0`, `2.0.0.0`, `1.0.0.0` | document version (§1.4) |
| `Id`, `RevisionId` | GUID (lower-case) | document and revision ids; `Id` is the master stack id |
| `RevisionDate` | ISO 8601 UTC with 7 fraction digits, `Z` | revision time (§6.1). Altium Designer writes e.g. `2025-01-02T03:04:05.1234567Z` for a new revision; when it saves an unedited stack loaded from a `.stackup`, it writes the loaded text date in the form `2025-01-02T03:04:05.0000000` (7 zero digits, **no** `Z`). A reader MUST accept both |
| `Stackup@Type` | `Standard`, `Printed` | stackup type 0, 1 (A.13) |
| `Stackup@IsSymmetric` | `True` | optional; Altium Designer 26 does not write it (it writes `Stack@IsSymmetric`) |
| `Stackup@RoughnessType`, `RoughnessFactorSR`, `RoughnessFactorRF` | `NoRoughness`, `MHammerstad`, `HuraySnowball`, `Hemispherical`; `0.1um`, `0um`, `0.0001mm`, `0m`, `8um`; `2%`, `1%` | copper roughness (Version ≥ 2.0.0.0) |
| `Stackup@RealisticRatio` | `True`, `False` | |
| `Stackup@CopperResistance`, `ViaPlatingThickness`, `AmbientTemperature`, `TemperatureRise` | `17.24nohm`; `0.6mil`, `18um`, `0.7086614173228345mil`, …; `20C`; `50C` | analysis settings (optional) |

### 7.3 `Stack`

| Attribute | Values | Meaning |
|---|---|---|
| `Id`, `Name` | GUID, `Board Layer Stack` or a user name | sub-stack (text `LAYERSUBSTACK_V8_<s>`) |
| `IsSymmetric` | `True` | |
| `TemplateId` | GUID | template the stack was created from |
| `IsFlex` | `True` | flex sub-stack |
| `Type` | `BoardRegionLayerStack` | board-region stack of a rigid-flex board (sub-stack type 1, A.2) |

Children: `Layers`, `ViaSpans`, `DrillSpans` (each possibly empty).

### 7.4 `Layer`

| Attribute | Values | Meaning |
|---|---|---|
| `Id` | GUID | |
| `TypeId` | GUID (A.5) | layer type |
| `Name` | text | display name |
| `IsShared` | `True`, `False` | Version 2.1: the layer is shared with the other sub-stacks (rigid-flex) |
| `IsEnabled` | `False` | layer of a flex stack disabled in this sub-stack |
| `IsAdhesive` | `True` | adhesive dielectric |
| `IsStiffener` | `True` | stiffener |

Child `Properties` with zero or more `Property` (§7.5). Layer order is top to bottom.

### 7.5 `Property`

`<Property Name="…" Type="…" [Dimension="…"]>text</Property>`.

* `Type` is one of the *value kinds*: `String`, `Int32`, `LengthValue`, `MassValue`, `FrequencyValue`,
  `TemperatureValue`, `DimensionlessValue`, `EntityReference` (a material-library entity: text is
  `<entity guid>:<name>`), `DimValue` (a generic dimensioned value whose `Dimension` attribute names the quantity:
  `Length`, `Mass`, `Dimensionless`, `Frequency`, `Temperature`, `Relative`) or a **.NET type name** of an enumeration
  or structure (`Altium.LayerStackManager.LayerSchema.ComponentPlacement, Altium.LayerStackManager.Abstractions, …`
  with text `BodyUp`, `BodyDown`, `None`; `…CopperOrientation` with `Above`/`Below`; `Altium.Data.Dimensional.MassOunceValue, …`
  for a weight; `Altium.Data.Dimensional.RelativePercentValue, …` for a resin content; `System.Windows.Media.Color, …`
  with text `#AARRGGBB`). The name is data in the file: a writer that writes these properties writes the type strings
  exactly as Altium Designer writes them.
* A `Property` MAY use `Type="String"` for any value; Altium Designer accepts it (§7.9).
* Property names by layer type:

| Layer type | Properties |
|---|---|
| signal (`f4eccd87…`) | `Thickness`, `Weight`, `ComponentPlacement`, `CopperOrientation`, `Material`, `Material.Manufacturer`, `Process`, `Material.Description`, `PullbackDistance` |
| plane (`f59fab94…`) | `Thickness`, `Weight`, `PullbackDistance`, `CopperOrientation`, `Material`, `Process`, `Material.Manufacturer`, `Material.Description`, `ComponentPlacement` |
| prepreg (`1a79611a…`) | `DielectricConstant`, `Thickness`, `Material`, `Material.Manufacturer`, `LossTangent`, `Material.Constructions`, `Material.Resin`, `Material.Frequency`, `Material.GlassTransTemp` |
| core (`136c62ef…`) | same as prepreg; `Constructions`/`Resin` may be absent |
| dielectric (`92b02d5e…`) | `Thickness`, `Material`, `DielectricConstant` |
| solder mask (`7b384237…`) | `Thickness`, `Material`, `DielectricConstant`, `CoverlayExpansion`, `LossTangent`, `Material.Color`, … |
| coverlay (`8de65238…`) | `Material`, `DielectricConstant`, `Thickness`, `Material.DielectricStrength`, `Material.VolumeResistivity`, `Material.Color`, `Material.Frequency`, `LossTangent`, `Material.Manufacturer`, `Material.Description`, `CoverlayExpansion` |
| surface finish (`b0827674…`) | `Material`, `Process`, `Thickness`, `Material.Color` |
| overlay (`c7ef040e…`) | normally none (`<Properties />`) |

A reader MUST ignore unknown properties, and a writer MUST write the properties of the layer type it writes.

### 7.6 Text ↔ XML correspondence

| Text key | XML |
|---|---|
| `STACKUPDOCUMENTID`, `…REVISIONID`, `…REVISIONDATE` | `StackupDocument@Id`, `@RevisionId`, `@RevisionDate` |
| `FEATURE_<n>ID` / `NAME` | `Feature@Id` / text |
| `LAYERMASTERSTACK_V8…` | `Stackup@…` (`STYLE` has no XML counterpart; `SYMMETRIC` → `IsSymmetric`, `ROUGHNESS…` → `Roughness…`) |
| `LAYERSUBSTACK_V8_<s>…` | `Stack@…` |
| `LAYER_V8_<n>ID`, `TYPEID`, `NAME` | `Layer@Id`, `@TypeId`, `@Name` |
| `LAYER_V8_<n>$LSM$<P>` | `Property[@Name=P]` |
| `LAYER_V8_<n>_{s}CONTEXT` | (an XML layer belongs to a `Stack` by position; `IsEnabled`) |
| `VIASPAN_V8_{s}_<i>…` | `ViaSpan` of the `Stack` with `Id` s |
| `IMPEDANCEPROFILE_V8_<p>…` | `ImpedanceProfile` (`NAME` → `AutoName`, user name → `CustomName`) |
| `TRACEIMPEDANCE_V8_<t>…` | `TransmissionLine` inside its `ImpedanceProfile/TransmissionLines` |
| `BRANCH…` | `Branch`, `BranchSection`, `BranchSectionStack` |

The XML form holds more than the text form: `DrillSpans`, the `IsAdhesive`/`IsStiffener` flags, `ParentLayerId` and the
other rigid-flex source references, and the entity ids of `EntityReference` materials (§7.9). The text form holds the
`MECHENABLED` layers, the V7 layer ids (`LAYERID`), the master-stack `STYLE` and the length unit (`DISPLAYUNIT`), which
XML lacks: the XML has no unit attribute or element. A `.stackupx` loaded into Altium Designer and saved as `.stackup`
gets `DISPLAYUNIT=1` and V7 ids by position (§6.6); `1` is a fixed default (§4.1). The `.stackupx` itself is written
with lengths in the unit the Layer Stack Manager shows at save time (e.g. `0.1mm`, `0.2mm` with the view in mm); the
reloaded file opens showing mil.

### 7.7 `ImpedanceProfile` and `TransmissionLine`

`ImpedanceProfile`: `Id`, `AutoName`, `CustomName`, `Type` (`Single`, `Differential`, `SingleCoplanar`,
`DifferentialCoplanar`), `Impedance` (`50ohm`), `Tolerance` (`10%`); child `TransmissionLines` with `TransmissionLine`
elements: `LayerId`, `StackId`, `IsDifferential`, `TLTypeName` (`Coated Microstrip`, `Offset Stripline`,
`Edge-Coupled …`, `Coated Coplanar Waveguide With Ground`), `CalcMode` (`TraceWidth`, `Impedance`, `TraceClearance`;
A.12), `TopRefLayerId`, `BottomRefLayerId`, `TraceWidth`, `TraceGap`, `EtchFactor` (a number or `Infinity`),
`ImpedanceError`, `UseSolderMask`, `HasPlating`, `ClearanceToPlane`, `CoatedHeight1`, `CoatedHeight2`, and a child
`ElectricParameters` (`Z`, `Zo`, `Ze`, `TP`, `L`, `C`).

### 7.8 `ViaSpan`, `DrillSpan`, `Branch`

`ViaSpan`: `Id`, `AutoName`, `CustomName`, `Type` (`ThruVia`, `BlindVia`, `BuriedVia`, `StackedMicroVia`,
`SkipMicroVia`), `StartLayerId`, `StopLayerId`, `IsSymmetric`. `DrillSpan`: `Id`, `AutoName` (`BD 6:3`), `Type`
(`BackDrill`), `StartLayerId`, `StopLayerId`.

`Branch`: `Id`, `Name`, `Description`, `ParentBranchId`; `Sections/BranchSection` (`Id`, `Name`, `ParentSectionId`) with
`Stacks/BranchSectionStack` (`Id`, `LayerStackId`, `Description`, `MaterialUsage` (`Common`/`Individual`, see below), `Source`
(`Design`), `IsLeftIntrusionsLinked`, `IntrusionLeftBottom`, `IntrusionLeftTop`, `IsRightIntrusionsLinked`,
`IntrusionRightBottom`, `IntrusionRightTop`, and for derived stacks `ParentLayerId`, `ParentLayerStackId`,
`SourceLayerId`, `SourceLayerStackId`).

`MaterialUsage` is the substack's *Material Usage* property of the rigid-flex advanced mode (in the *Substack* group of
the Properties panel when a substack is selected): `Common` requires the layers of the substack with fewer layers to be
identical (with their properties) to the layers of the adjacent substacks; `Individual` allows different adjacent
materials (such as coverlays). `Common` is the default and is used in single-stack documents; `Individual` is chosen
per substack by the user, on flex and rigid substacks and on root and derived section stacks alike.

### 7.9 Files written by Altium Designer

Altium Designer *Save As* writes the skeleton of §7.1 with these differences from the embedded documents: UTF-8 BOM,
CRLF, no `Stackup@IsSymmetric`. `StackupDocument@Id` equals the text form's `STACKUPDOCUMENTID` and
`LAYERMASTERSTACK_V8ID` (lower-case, no braces), and every layer, via span and branch GUID equals the one written in a
`.stackup` saved from the same document. The only XML data missing from the text form are the entity ids of
`EntityReference` materials: layers added in the Layer Stack Manager take a library material, written in XML as
`Type="EntityReference"` with text `<entity guid>:CF-004`, and in the text form only as `$LSM$Material=CF-004` (and
`DIELMATERIAL=PP-006` for a prepreg); `CF-004`, `PP-006` and `NCI-001` are material names of the material library
shipped with Altium Designer (§9). A `ComponentPlacement` property of an inner layer can be written as `Type="String"`
with text `0` (copied from a loaded `.stackup`), the outer layers as the .NET type name with `BodyUp`/`BodyDown`; a
`.stackupx` can therefore mix both forms.

Stand-alone `.stackupx` files produced by other software may use LF line ends, omit the BOM and contain blank lines
between elements; a reader MUST accept them.

### 7.10 Typical two-layer stack

A two-layer board has one `Stack` with seven layers (top overlay, top solder, top copper, one dielectric, bottom
copper, bottom solder, bottom overlay) and normally one `ViaSpan` of type `ThruVia` from the top to the bottom copper
layer; a stack MAY have no via span.

---

## 8. Relation to the PCB document

### 8.1 Where the same data is stored in a PCB document

| In `Board6` (`PCBDOC-FORMAT.md` §6.1.6) | Content |
|---|---|
| `V9_MASTERSTACK_*`, `V9_SUBSTACK<s>_*` | master stack and sub-stacks (§6.2, §6.4) |
| `V9_STACK_LAYER<i>_…`, `LAYER_V8_<k>…`, `LAYER<n>…` (V6) | the layers; the V8 table uses the same key suffixes as this document's `LAYER_V8_<n>…` |
| `V9_STACKCUSTOMDATA` | base64 of a zlib stream of the XML document of §7 |
| `V9_STACK_LAYER<i>_DIELLOSSTANGENT`, `LAYER_V8_<k>DIELLOSSTANGENT` | loss tangent of a dielectric (written by Altium Designer when the layer has one, e.g. `0.031`); a PCB document can lack both this key and `V9_STACKCUSTOMDATA` |
| `V9_IMPEDANCEPROFILE<n>_*`, `V9_TRACEIMPEDANCE<n>_*` | impedance profiles and trace impedances (§6.9, §6.10) |

Identities shared between the XML document and the PCB tables: `Stack@Id` normally equals `V9_SUBSTACK<s>_ID`
(lower-case, no braces), but a reader MUST NOT rely on it. Every XML `Layer@Id` normally equals a
`V9_STACK_LAYER<i>_ID`, except that surface-finish layers may be missing from the V9 list, and the XML normally lists
the layers in the V9 order. `StackupDocument@Id` is not `V9_MASTERSTACK_ID`: the XML document id is its own.

The V8 tables of `Board6` and the text of a `.stackup` use one vocabulary (`LAYER_V8_<n>LAYERID`, `…ID`, `…NAME`,
`…DIELTYPE`, `…COPTHICK`, `_{substack}CONTEXT`); the text file has the additional `$LSM$` mirror and
`TYPEID` keys.

### 8.2 `V9_STACKCUSTOMDATA`

Decoded: base64 → zlib (RFC 1950) → bytes of the XML text (§2.2: a leading `?`, a BOM, or none), CRLF line ends. The
document is the same kind of document as a `.stackupx` file. It is saved with every save of the PCB. In a PCB document
the authoritative layer data are the `V9_STACK_LAYER<i>_…`/`V9_CACHE_LAYER<j>_…` keys: the V6, V7 and V8 tables are
rebuilt from the V9 ones, and a missing `V9_STACK_LAYER<i>_ID`/`_LAYERID` replaces the whole stack
(`PCBDOC-FORMAT.md` §6.1.6).

**What Altium Designer takes from the XML.** When the XML in `V9_STACKCUSTOMDATA` differs from the V9 keys, Altium
Designer opens the PCB document without a message, and its Layer Stack Manager shows and saves `Weight`,
`DielectricConstant` and `LossTangent` from the XML but the thickness from the V9 keys (`DIELHEIGHT`). A writer that
changes a PCB's stack MUST change both the V9/V8 keys and the XML consistently. Which source governs names, materials
and the other properties, and which value the PCB editor's own functions (impedance, 3D, reports) use when the two
disagree, is not specified (§13).

### 8.3 Embedded vs stand-alone

A `.stackup` or `.stackupx` is a template or a copy of a board's stack. Loading one into the Layer Stack Manager of a
board applies it to the board's stack; what is kept of the board's layers (mechanical layers, layers with primitives)
is described in the PCB specification, not here.

*Load Stackup From File* accepts a `.stackupx`. Loaded into the Layer Stack Manager of a PCB, a stack replaces the
board's stack with all its names and properties (`Weight`, `LossTangent` included), gives the sub-stack and every layer
**new** GUIDs (`V9_SUBSTACK0_ID` and the layer ids differ from those in the file), keeps the PCB's paste layers, and
marks both the stack and the PCB document as modified; *Save to PCB* and a save of the PCB write the new stack.
*Save As* from the Layer Stack Manager of a PCB writes the stack layers only (no paste layers), keeps the sub-stack id
and the layer GUIDs of the PCB, and gives the document (`STACKUPDOCUMENTID` = `LAYERMASTERSTACK_V8ID`) an id that is
not the PCB's `V9_MASTERSTACK_ID`.

---

## 9. The material library (`AltiumLibrary.xml`)

Altium Designer ships its material library as a data file, `AltiumLibrary.xml`, in its installation, and reads and
writes user libraries as `Material Library Database (*.xml)` with the *Load* and *Save* buttons of the *Altium
Material Library* dialog. A layer refers to a library entity through an `EntityReference` property
(`<entity id>:<name>`, §7.5).

### 9.1 Skeleton

```xml
<?xml version="1.0" encoding="utf-8"?>        (UTF-8 with BOM, LF)
<ExtensibleLibrary SerializerVersion="1.1.0.0" LibraryId="…" Version="1.1.0.0" xmlns="http://altium.com/ns/Data/ExtensibleLibraries">
  <Types>  <Type Id="…" [BaseTypeId="…"] [IsAbstract="True"] Name="PcbLayerMaterial" ShortDisplayNameProperties="Name" DisplayNameProperties="Name,Thickness">
             <DisplayName><Value lang="en-US">PCB layer material</Value></DisplayName>
             <Properties> <Property Name="Manufacturer" Type="String" [IsOptional="True"] DefaultOrdering="10" > … </Properties> </Type> … </Types>
  <TypeExtensions />
  <Entities> <Entity Id="…" TypeId="…" RevisionId="…" RevisionDate="2025-01-02T03:04:05.1234567+08:00">
               <Property Name="Name" Type="String">CF-004</Property> … </Entity> … </Entities>
  <EntityExtensions />
</ExtensibleLibrary>
```

### 9.2 Types

The types form an inheritance tree (`BaseTypeId`): the abstract `PcbLayerMaterial` (properties `Manufacturer`, `Name`,
`Description`, `Thickness`, `Note`) → `ConductiveLayerMaterial` → `FoilLayerMaterial` (`Weight`, an enumeration of
1/8, 1/4, 1/3, 1/2, 1, 2 and 3 oz) and the dielectric types (`DielectricLayerMaterial`, `SurfaceLayerMaterial`,
`CoreLayerMaterial`, with `DielectricConstant`, `LossTangent`, `Frequency`, `GlassTransTemp`, `Resin`, `Constructions`,
`Color`, …). A `Property` has `Name`, `Type` (`String`, `LengthValue`, `MassOunceValue`, `RelativePercentValue`,
`FrequencyValue`, `DimensionlessValue`, …), `DefaultOrdering` (column order), optional `Range`, `DisplayName`,
`Description`, `DefaultValue`, `DimUnitPreferences` and, for enumerations (`IsEnum="True"`), `EnumValues`.

### 9.3 Entities

Each `Entity` has a `TypeId`, a revision id and date and one `Property` element per value. In the shipped library every
property element has `Type="String"` (values such as `1oz`, `0.0175mm`, `FR-4`), and the entity's type fixes the
meaning. The entities (foil, dielectric and other materials) give the `Material` / `Manufacturer` strings that appear
in layer properties (`CF-004`, `Solder Resist`, `FR-4`, …). User libraries are not specified (§13).

---

## 10. Behaviour of Altium Designer (loading, saving, templates)

### 10.1 Documents and folders

* The *Layer Stack Manager* opens `.stackup` (kind `LsmDoc`), `.pcbstackup` (kind `LsmPcbDoc`, saves into the PCB it
  belongs to) and `.stackupx` (kind `LsmDocX`) documents. Registered load and save filters: `Layer Stack Files
  (*.stackup)` and `(*.stackupx)`.
* *File » Save As* writes a `.stackup` or `.stackupx` copy; *File » Load Stackup From File* applies a stack file to the
  open stack; *Tools » Presets* offers built-in stacks that cannot be edited; user templates are the `.stackup` files
  of the local template folder (*Preferences » Data Management » Templates*), or Workspace "Layerstack" items.
* *File » Open* opens a `.stackup` or `.stackupx` as a free document in the Layer Stack Manager; *Design » Layer Stack
  Manager* of a PCB opens a tab `<name>.PcbDoc [Stackup]` with *File » Save to PCB*. The *Save Stackup Document* dialog
  offers `Stackup Document (*.stackup)` and `Xml Stackup Document (*.stackupx)` (the former preselected) and writes a
  copy: the open document keeps its name and its modified state. Adding a signal layer to a symmetric stack adds a
  mirrored pair (two copper layers and two prepregs).

### 10.2 Loading and re-saving

Altium Designer opens a `.stackup` file and re-writes it in the current form (era S2, §1.4): UTF-8 BOM, one line, no
trailing `|`, no newline.

* **BOM, line ending, leading/trailing `|`:** an input without BOM, with a CRLF appended or without the leading `|`
  loads and is saved with BOM, a single line and no trailing `|`. All three are therefore tolerated on read.
* **`STACKUPVERSION=2`** is accepted and saved as `1`.
* **Era S2 file:** all existing keys keep their values and order, including `STACKUPDOCUMENTREVISIONID` and
  `…REVISIONDATE` (no new revision on re-save). Keys added by the save: `LAYERMASTERSTACK_V8REALISTICRATIO`,
  `…COPPERRESISTANCE`, `…VIAPLATINGTHICKNESS`, `…AMBIENTTEMPERATURE`, `…TEMPERATURERISE`,
  `LAYERSUBSTACK_V8_0LIBRARYCOMPLIED`, `…TEMPLATEID`, one `LAYER_V8_<i>_<context guid>SHARED` per layer, and the branch
  block (`BRANCH_V8_0ID/NAME`, `BRANCHSECTION_V8_<guid>_0ID/NAME`, `BRANCHSECTIONSTACK_V8_<guid>_<guid>_0ID/SOURCE/DESCRIPTION…`).
  The branch GUIDs are new random values on every save. `LAYERMASTERSTACK_V8SYMMETRIC` and
  `LAYERMASTERSTACK_V8LIBRARYCOMPLIED` (the master-stack copies) are dropped.
* **File without layers:** saved without layers, with the same additions (branch block included).
* **File without the `$LSM$` mirror:** loaded; the mirror keys (`LAYER_V8_<i>$LSM$Thickness`, `DielectricConstant`,
  `Material`, `ComponentPlacement`, `CopperOrientation`, `Weight`) are regenerated.
* **Era S1 file** (with paste and mechanical layers): saved as era S2 with the stack layers only (e.g. Top Overlay, Top
  Solder, Top Layer, Dielectric 1, Mid Layer 1, Core, Mid Layer 2, Dielectric 2, Bottom Layer, Bottom Solder, Bottom
  Overlay). The paste and mechanical layers are dropped, `VAULT_GUID`/`REVISION_GUID` are dropped, `TYPEID`,
  `ISHIDDEN`, `STACKUPDOCUMENTID`, `REVISIONID`, `REVISIONDATE` (the save time) and `FEATURE_n` are added,
  `DISPLAYUNIT` becomes 1, `LAYERMASTERSTACK_V8STYLE` can change from 0 to 3, and the layer GUIDs are regenerated.
  Loading an S1 file therefore converts it; layer ids are not preserved.

### 10.3 Which height key governs

When only `LAYER_V8_<n>DIELHEIGHT` or only `LAYER_V8_<n>$LSM$Thickness` of a layer is changed, Altium Designer discards
the change: the saved file holds the value of the unchanged key in both keys. A writer MUST therefore write the same
value to both keys of a layer (§11). Which of the two keys is read first is not specified (§13).

### 10.4 Editing in the Layer Stack Manager

* **Non-ASCII layer names.** The editor flags a layer name with non-ASCII characters ("Layer name contains illegal
  characters") but keeps the name and saves it as UTF-8 in both forms (§2.2), with a new revision id and date.
* **Adding a layer.** After a signal layer is added, every layer has a `LAYERID`, no `TYPE` key is written, the V7 ids
  are renumbered by position (§6.6), existing layer GUIDs are kept, the automatic via span name is updated (e.g.
  `Thru 1:6`), and the new layers carry library materials (§7.9).
* **Hand-edited `.stackupx`.** A `.stackupx` edited outside Altium Designer (a different `Weight`, an added
  `LossTangent`, a renamed layer) loads without a message; the edited values are shown and saved (`$LSM$Weight=2oz`,
  `$LSM$LossTangent=0.031` in a `.stackup` saved from it). The thickness is not recomputed from the weight. The
  revision id and date are kept when nothing is edited in the session.
* **Material Usage.** Setting a substack's *Material Usage* to *Individual* changes only `…MATERIALUSAGE` from 0 to 1
  (besides a new revision id and date).

---

## 11. Writer checklist

1. For a `.stackup`, write era-S2 content (§1.4): UTF-8 BOM, one line, no trailing `|`, keys in the order of §6.
2. Write `STACKUPVERSION=1`, a document id equal to `LAYERMASTERSTACK_V8ID`, a new revision id and date, the two
   features of A.9, the master stack, the sub-stack, the layers top to bottom with the `$LSM$` mirror, the via spans,
   and (if used) profiles and branches.
3. Give every layer a unique GUID; refer to layers by these GUIDs (§5.2).
4. Keep the length unit of each value explicit (`mil`, `mm`); write booleans as `True`/`False`.
5. Write the same thickness in `DIELHEIGHT`/`COPTHICK` and in `$LSM$Thickness` (§10.3).
6. For XML write the document of §7 with lower-case GUIDs without braces.
7. Do not invent `TypeId`s: use A.5.
8. Write non-ASCII names as UTF-8; give every layer a `LAYERID` numbered by position (§6.6), never `TYPE`; write the
   sub-stack `TYPE=0` in a `.stackup`.
9. In a PCB document, write the stack in the V9/V8 keys and in the `V9_STACKCUSTOMDATA` XML with the same values:
   Altium Designer takes `Weight`, `DielectricConstant` and `LossTangent` from the XML and the thickness from the V9
   keys (§8.2).

## 12. Reader checklist

1. Strip a BOM; accept `|` (text) or `<` (XML) as the first character; skip a leading `?` before `<` in a document taken from a PCB.
2. Split text at `|`, key at the first `=`; accept a repeated key, an absent trailing `|` and either boolean case.
3. Accept lengths in `mil`, `mm`, `um`, `m` (§4.1).
4. Order layers by index, not by name; take the layer type from `TYPEID` (S2) or, in S1, from the `LAYERID` family
   (A.6) and the presence of `COPTHICK`/`DIEL*`.
5. Ignore unknown keys, properties and attributes; keep them when rewriting.
6. Do not depend on the order of the key groups (§3.2) or of the children of `Stackup` (§7.1).
7. Treat the `_{substack}CONTEXT` value 1 as "not in this sub-stack".
8. Accept `RevisionDate` with or without `Z` (§7.2); do not use a V7 `LAYERID` as a layer identity (§6.6).

---

## 13. Unresolved aspects

The following aspects are not determined by this specification.

| Topic | What is undetermined | Section |
|---|---|---|
| Era S1 encoding | the encoding of non-ASCII text in era S1 files without BOM | §2.2 |
| `.lsx` files | the content of a `.lsx` file offered by the load dialog | §2.1 |
| Sub-stack `TYPE` | what the values 0 and 1 name, and why era S1 files write 1 | §6.4 |
| Layer `TYPE` key | which releases wrote `TYPE=SIGNAL`/`DIELECTRIC` in place of `LAYERID` | §6.6 |
| Material library | the material library of a user (`*.xml` saved by *Save*), and how an `EntityReference` whose entity is not in the library is resolved | §9 |
| Workspace keys | the meaning of `LAYERMASTERSTACK_VAULT_GUID` / `REVISION_GUID` | §6.2 |
| Printed electronics | the role of the hidden layer types `8590CC63…` and `743DE2F9…`, and which step creates the latter | Appendix A.5 |
| Rigid-flex | the rules that relate branches, sections and section stacks | §6.11, §7.8 |
| PCB stack data | which source governs names, materials and other properties when the XML and the V9 keys disagree; which value the PCB editor's own functions use | §8.2 |
| `.pcbstackup` ids | how `STACKUPDOCUMENTID` of a `.pcbstackup` relates to `V9_MASTERSTACK_ID` of its PCB | §6.12 |
| Height keys | which of `DIELHEIGHT` and `$LSM$Thickness` is read first | §10.3 |

---

## Appendix A. Enumerations

### A.1 `LAYERMASTERSTACK_V8STYLE` (layer stack style)

| Value | Name |
|---|---|
| 0 | layer pairs |
| 1 | inside layer pairs |
| 2 | build-up |
| 3 | custom |

### A.2 Sub-stack type (`Stack@Type`)

0 board layer stack, 1 board-region layer stack (`Stack@Type="BoardRegionLayerStack"` in XML; in a PCB document
`V9_SUBSTACK<s>_TYPE`, `PCBDOC-FORMAT.md` §6.1.6.1, Appendix A.6). The values of the text key `LAYERSUBSTACK_V8_<s>TYPE`
are those of §6.4. The master-stack key `LAYERMASTERSTACK_V8TYPE` is not this value but the stackup type of A.13 (§6.2).

### A.3 `DIELTYPE` (dielectric type)

0 none, 1 core, 2 prepreg, 3 surface material (solder mask, coverlay), 4 film.

### A.4 `COMPONENTPLACEMENT`

0 none, 1 body up (top layer), 2 body down (bottom layer). XML: `None`, `BodyUp`, `BodyDown`.

### A.5 Layer type ids (`TypeId`; XML lower-case)

| GUID | Type |
|---|---|
| `F4ECCD87-2CFB-4F37-BE50-4F3A272B4D01` | copper signal layer |
| `F59FAB94-C5ED-467D-94CD-F60A323C5D5B` | copper plane layer |
| `C7EF040E-8D00-490B-B00C-A7E7823FF174` | overlay (silkscreen) |
| `7B384237-13D8-4318-8BCB-ACCD8D9A51E7` | solder mask |
| `1A79611A-039D-4D40-A204-53C26C50F8B5` | prepreg |
| `136C62EF-1FA6-4897-AE71-7E797B632B92` | core |
| `92B02D5E-8D69-48A8-880E-AC4B77DB099D` | dielectric (generic) |
| `B0827674-798C-4CF8-807C-8E6C2A11C145` | surface finish / plating |
| `8DE65238-89ED-47C5-BBF8-0F6F02D1899C` | coverlay |
| `C558FE3F-D914-4761-9D82-A12591CEB133` | printed electronics: conductive layer (copper signal layers are called *conductive layers* in a printed-electronics stack); it has the signal-layer properties `Thickness`, `Weight`, `ComponentPlacement`, `CopperOrientation` and the signal-layer text keys |
| `8590CC63-42D8-48CB-8307-72991910BCC9` | printed electronics: hidden dielectric. When *Printed Electronics* is enabled on a board, Altium Designer retypes the board's generic dielectric to this id and writes it with `ISHIDDEN=True`, `DIELTYPE=0` and its material (e.g. `DIELMATERIAL=FR-4`, `DIELCONST=4.8`). Its exact role is not specified (§13) |
| `18BE3C27-BFEB-4BBA-8E9A-DF4CAEEE1731` | printed electronics: non-conductive layer; its `Material` is an entity of the material-library type `PENonConductiveMaterial` ("Non-Conductive Ink", §9). Text keys: `DIELTYPE=0`, `DIELMATERIAL=NCI-001`, `$LSM$Material.Description=Non-Conductive Ink`, `DIELHEIGHT` (e.g. `3.937mil`), a dielectric `LAYERID` |
| `743DE2F9-2902-4E35-B39C-BACD385F87DD` | printed electronics: hidden dielectric whose `Material` is an entity of type `PrepregLayerMaterial`. Altium Designer adds it to a printed-electronics stack with `ISHIDDEN=True`, `DIELTYPE=2`, `DIELMATERIAL=PP-006` and the full prepreg material properties; the step that creates it is not specified (§13) |

A layer's *name* is free text; `TypeId` decides its behaviour (`Dielectric` named layers occur with the prepreg, core and
generic dielectric ids).

### A.6 Layer ids (`LAYERID`, V7 layer ids)

| Id | Layer |
|---|---|
| 16777217 (0x01000001) | Top Layer (signal 1) |
| 16777218 … 16777223 | Mid-Layers 1 … (signal; also planes when written by S2) |
| 16842751 (0x0100FFFF) | Bottom Layer |
| 16842753, 16842754 | Internal Plane 1, 2 |
| 16908289 … 16908320 | Mechanical 1 … 32 (0x01020001 …; names user-defined; later ids up to Mechanical 91 can occur) |
| 16973830 / 16973831 | Top / Bottom Overlay |
| 16973832 / 16973833 | Top / Bottom Paste (S1 only) |
| 16973834 / 16973835 | Top / Bottom Solder |
| 17039361 … | Dielectric 1 … (0x01040001 …; numbered by position in the files of this document, §6.6; identities in a PCB document, `PCBDOC-FORMAT.md` §5.7.2) |

Surface-finish layers use 16973824 (0x01030000 = "no layer") in a PCB document (`PCBDOC-FORMAT.md` §5.7.2).

### A.7 `COPPERORIENTATION`

0 above, 1 below (S2 values `0`/`1`; XML `Int32` or the type name with `Above`/`Below`).

### A.8 Roughness model (`ROUGHNESSTYPE`)

`NoRoughness` 0, `MHammerstad` 1, `HuraySnowball` 2, `MGroiss` 3, `Hemispherical` 4, `HurayBracken` 5.

### A.9 Feature ids (`Feature@Id`, `FEATURE_<n>ID`)

| GUID | Name | Notes |
|---|---|---|
| `C8939E8A-FD0E-4D52-8860-B7A98F452016` | Standard Stackup | present in every stack except a printed-electronics stack |
| `E3DF2B86-5F1B-49CA-B266-D1AE57F0BA6F` | Impedance Calculator | present in every stack |
| `5277E6A4-9E5F-4F54-951F-DC18CFEB7530` | Rigid/Flex | |
| `4E697926-85C3-4C60-8B9B-E23CCB226764` | Rigid/Flex advanced; text name `Rigid/Flex (Advanced)` | *Tools » Features » Rigid/Flex (Advanced)* writes it as `FEATURE_2` and `Rigid/Flex` as `FEATURE_3`, with `SYMMETRIC=False` |
| `68E477FE-0406-4BD2-AD1D-6DD49217052C` | Printed Electronics | *Tools » Features » Printed Electronics* writes it as `FEATURE_0` **in place of** `Standard Stackup`, with `LAYERMASTERSTACK_V8TYPE=1`, `SYMMETRIC=False`, XML `Stackup@Type="Printed"`. In this mode the *Features* menu offers no rigid-flex feature and *Add* offers Conductive, Non-Conductive, Overlay and Solder Mask layers |

### A.10 Via span type

0 `ThruVia`, 1 `BlindVia`, 2 `BuriedVia`, 3 `StackedMicroVia`, 4 `SkipMicroVia`.

### A.11 Impedance profile type

0 `Single`, 1 `Differential`, 2 `SingleCoplanar`, 3 `DifferentialCoplanar`.

### A.12 Calculation mode

0 manual, 1 `TraceWidth`, 2 `TraceClearance`, 3 `Impedance`.

### A.13 `Stackup@Type`

0 `Standard`, 1 `Printed`.

---

## Appendix B. Glossary

* **Era S1 / S2**: the two key sets of the text format (§1.4).
* **Sub-stack**: one named layer stack (`Board Layer Stack`); a rigid-flex board has several.
* **Context**: the per-sub-stack membership flag of a layer (§5.3).
* **Property mirror**: the `$LSM$<Name>` keys that repeat the XML properties in the text format (§6.7).
* **Branch / section**: placement of sub-stacks along a rigid-flex board (§6.11).

## Licence

MIT License

Copyright (c) 2026 the STACKUP-FORMAT contributors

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
