# Altium Designer `.RUL` File Format Specification (unofficial)

Version 0.7 (draft)

**Origin of the information.** This specification is based on publicly available information and on analysis of
design rule files saved by Altium Designer. No Altium program code was decompiled or examined.

**Status.** Unofficial draft. Not produced, endorsed or reviewed by Altium. Altium, Altium Designer, CircuitMaker and
Protel are trademarks of Altium LLC and its affiliates, used here only to identify the file format. Provided as is,
without warranty: it may be incomplete or wrong, and later versions of Altium Designer may change the format.

**Licence.** MIT License, Copyright (c) 2026 the RUL-FORMAT contributors; full text in the Licence section at the end.

## Contents

1. Introduction
2. Container and text encoding
3. Record grammar
4. Relation to `Rules6`
5. File model (content, order)
6. Per-kind content
7. Legacy dialect (`route.rul`)
8. Related files
9. Writer checklist
10. Reader checklist
11. Import and export behaviour
12. Unresolved aspects

Appendix A. Reference tables · Appendix B. Glossary · Licence

---

## 1. Introduction

### 1.0 Scope

This document specifies the PCB rule file (`*.rul`) that Altium Designer's *PCB Rules and Constraints Editor* writes
with **Export Rules** and reads with **Import Rules**: the file framing, how a rule is written, and how the file differs
from the `Rules6` storage of a `.PcbDoc`. The meaning of every rule key is **not** repeated here: it is the one of
`PCBDOC-FORMAT.md` §6.6 (`Rules6`). Its purpose is interoperability: to
let independent software read the rules of a rule file, write rule files Altium Designer imports, and convert between
rule files and the rules of a PCB document.

### 1.1 Overview

A `.RUL` file is an 8-bit text file with one design rule per line. Each line is the property text of one `Rules6`
record (`KEY=VALUE` fields separated by `|`) followed by a single pilcrow byte (0xB6) and the line break. There is no
header, no count and no binary part. Altium Designer 26 appends the rule's rule set as a last key `CUSTOMRULESETNAME`
(§4); files of earlier versions do not have it.

```
SELECTION=FALSE|LAYER=TOP|LOCKED=FALSE|POLYGONOUTLINE=FALSE|USERROUTED=TRUE|KEEPOUT=FALSE|UNIONINDEX=0|RULEKIND=Width|NETSCOPE=AnyNet|LAYERKIND=SameLayer|SCOPE1EXPRESSION=All|SCOPE2EXPRESSION=All|NAME=Width|ENABLED=TRUE|PRIORITY=1|COMMENT= |UNIQUEID=ABCDEFGH|DEFINEDBYLOGICALDOCUMENT=FALSE|MAXLIMIT=71497.9375mil|MINLIMIT=3.5mil|PREFEREDWIDTH=3.5mil¶
```

(the `¶` stands for the byte 0xB6.) A second, much older dialect with keys such as `RuleKind=` and `Scope0=` is shipped
with Altium Designer for the autorouter (§7); it is not what the export command writes.

### 1.2 Conventions

**Requirement keywords.** The key words MUST, MUST NOT, REQUIRED, SHALL, SHALL NOT, SHOULD, SHOULD NOT, RECOMMENDED,
MAY and OPTIONAL are to be interpreted as described in RFC 2119.

**Informative notes.** Paragraphs and table cells beginning "NOTE:" are informative, as is any statement qualified by
"probably"; they describe a probable interpretation that is not part of the specification.

**Normative references.** RFC 2119; Windows code pages (Windows-1252 and others); `PCBDOC-FORMAT.md` (the keys and
values of `Rules6`).

**Citations.** Other specifications of this set are cited by file name, e.g. `` `SCHDOC-FORMAT.md` §6.1 ``.

### 1.3 Conformance

* A **conforming reader** MUST follow §10 and read files with or without `CUSTOMRULESETNAME`, in either rule order of §5.
* A **conforming writer** MUST follow §3 and §9.

### 1.4 Versions

No version information is stored in the file. Altium Designer 26 writes the key `CUSTOMRULESETNAME` (§4) and the
rule-tree order of §5. Earlier versions write the same format without `CUSTOMRULESETNAME`, in kind-number order, and may
lack keys that later versions added to a rule kind (for example `ISTENTINGTOP` of `SolderMaskExpansion`, `PCBDOC-FORMAT.md`
§6.6.4). Altium Designer 26 imports such a file and, exporting it again, writes the same lines except for the added
keys, the last key and the line order.

---

## 2. Container and text encoding

* The file is plain text: no OLE container, no compression, no BOM, no NUL byte.
* **Encoding: the system 8-bit code page of the writer** (for example Windows-1252). Apart from non-ASCII text, the only
  byte above 0x7F is the 0xB6 of §3, once per line. Altium Designer converts each character of a name or comment to the
  code page with Windows' best-fit mapping, and writes `?` for a character without one: on a Windows-1252 system a rule
  named `T_Ωµ中` with the comment `c_Ω中` is exported as `T_O`, 0xB5, `?` and `c_O?`. The conversion is lossy and there
  is **no** `UNICODE=EXISTS` / `UNICODE__` twin in the file, although the same rule's `Rules6` record has one
  (`PCBDOC-FORMAT.md` §4.7). On import, bytes are decoded in the code page: a name written as `E9 B0` is shown and stored as `é°`
  (the `Rules6` record then gets a `UNICODE` twin). A reader MUST NOT assume UTF-8 or UTF-16. The encoding written on a
  double-byte (DBCS) system is not specified (§12).
* **Scope expressions are converted the same way.** A `Clearance` rule scoped to a net named `NetA_µ°é1` (first
  object) and one named `NetB_Ω中` (second object) is exported on a Windows-1252 system as
  `SCOPE1EXPRESSION=InNet('NetA_` B5 B0 E9 `1')` (exact cp1252 bytes) and `SCOPE2EXPRESSION=InNet('NetB_O?')`
  (best fit, lossy), with no twin. The document's own `Rules6` record of that rule holds the same 8-bit text plus
  `UNICODE__SCOPE1EXPRESSION` and `UNICODE__SCOPE2EXPRESSION` (decimal code points, Ω = 937, 中 = 20013), so the
  twin is written for every non-ASCII scope, also when the 8-bit form is exact. Imported into another document, the
  first scope is decoded back to `InNet('NetA_µ°é1')`; the second stays `InNet('NetB_O?')`, now pure ASCII, and
  its saved `Rules6` record has no `UNICODE__SCOPE2EXPRESSION`: the original net name is lost and the scope no longer
  matches it. Altium Designer gives no message for a scope naming a net the document lacks.
* **The same text in `Rules6`.** In `Rules6`, names, comments **and scope expressions** with non-ASCII text are stored
  as 8-bit text in the writer's code page (single-byte or double-byte, e.g. cp1251, cp1252, cp936) plus a `UNICODE__`
  twin; older records without the `UNICODE` marker hold 8-bit text only. Since a rule line is the `Rules6` text without
  its twins (§4), a rule file holds names, comments and scope expressions in the writer's code page only, and is fully
  readable only with that code page.
* **Line break: CRLF**, every line including the last, so the file ends with `0xB6 0x0D 0x0A`. Altium Designer imports
  a file with LF line breaks and without a final line break. Readers MUST accept CR LF, LF and a missing final line
  break; writers SHOULD write CRLF.
* Lines are not wrapped; a `Width` rule of a 32-layer stack can be several kilobytes (`PCBDOC-FORMAT.md` §6.6.4). Readers MUST NOT
  limit the line length.

## 3. Record grammar

```
file    := line*
line    := field ( '|' field )* PILCROW EOL
field   := KEY '=' VALUE                    (split at the first '=')
PILCROW := 0xB6
EOL     := CR LF | LF
```

* One line = one rule. There is no blank line between rules and none at the end (the file ends with the line break of
  the last rule). A reader SHOULD skip empty lines.
* **No leading `|`**. Where a `Rules6` payload normally starts with `|` (`PCBDOC-FORMAT.md` §3.2), the line starts directly with the
  first key, `SELECTION`. Writers MUST NOT write a leading `|`: Altium Designer **silently skips** a line that starts
  with `|` on import; the rule is not listed in the import dialog and not imported, and the other lines are. A reader of
  its own MAY accept a leading `|`.
* **The pilcrow terminates the line's last field.** Every line ends with the byte 0xB6 directly after the last value,
  before the line break. It is not part of the last value: the last value of the `Width` rule above is `3.5mil`.
  Readers MUST strip one trailing 0xB6 before splitting, and MUST NOT treat it as a character of the value. Altium
  Designer imports a line **without** the 0xB6 the same as one with it: the rule's last value is stored unchanged. The
  purpose of the byte is not specified (§12). Writers MUST write it, as Altium Designer does.
* **Empty values are written as one space.** Every empty value of the `Rules6` record is written as one space, never
  as nothing; no key is ever empty (`COMMENT= `, `OBJECTCLEARANCES= `, each where the `Rules6` record of the same rule
  has the empty value). On import `COMMENT= ` and `COMMENT=` both give an empty comment in `Rules6`; `COMMENT=hello world`
  is kept. A reader SHOULD treat a value of exactly one space as empty; a real one-space comment cannot be represented.
  How Altium Designer imports a one-space value of a key other than `COMMENT` is not specified.
* There is no escape for `|` or `=` inside a value; they are written raw, as in `Rules6` (`PCBDOC-FORMAT.md` §3.2). Writers SHOULD
  NOT put `|` in a name, scope expression or comment.
* Keys are upper case; readers SHOULD compare them case-insensitively (`PCBDOC-FORMAT.md` §3.2).
* Numbers, units, booleans and enumerations are written as in `Rules6` (`PCBDOC-FORMAT.md` §6.6.3, §4.2–§4.4): `3.5mil`,
  `71497.9375mil`, `TRUE`/`FALSE`, `0.00000000000000E+0000` for angles, the `ClearanceObj_Arc-ClearanceObj_Hole:98425`
  list of `OBJECTCLEARANCES` in integer units of 1/10 000 mil.

## 4. Relation to `Rules6`

A `.RUL` line is the **current form** of a `Rules6` record's text (`PCBDOC-FORMAT.md` §3.3 and §6.6.1), followed in files of
Altium Designer 26 by one more key; the only other differences are the missing leading `|` and the empty values of §3:

* **`CUSTOMRULESETNAME`**: the name of the rule set the rule belongs to (`Default Rule Set` in a document with only that
  set), always the **last** key, after the kind-specific keys. It is not stored in the `Rules6` record. A file without
  it is imported into the *Default Rule Set*. Its use with several rule sets is not specified (§12).

1. **Same keys, same order.** For every rule kind, the key sequence of a line equals the key sequence of a `Rules6`
   record of the same kind written by Altium Designer, apart from the number of per-layer key groups (`Width` and
   `DiffPairsRouting` carry one group of keys per layer, `PCBDOC-FORMAT.md` §6.6.4). Key names, the common keys of `PCBDOC-FORMAT.md` §6.6.1
   (`SELECTION`, `LAYER`, … `DEFINEDBYLOGICALDOCUMENT`) and the kind-specific keys of `PCBDOC-FORMAT.md` §6.6.4/§6.6.5 are those
   of `Rules6` and are not repeated here.
2. **Differences from a `Rules6` record**:

| Aspect | `Rules6` binary record | `.RUL` line |
|---|---|---|
| framing | `u16 kind` + `u32 length` + text + NUL (`PCBDOC-FORMAT.md` §3.3) | text + 0xB6 + EOL; the kind is only in `RULEKIND` |
| leading `|` | present on most records | never |
| empty values | `COMMENT=` | `COMMENT= ` (one space), also `OBJECTCLEARANCES= ` |
| rule set | not in the record | `CUSTOMRULESETNAME=<set>` as last key (Altium Designer 26) |
| old-form keys | none in the binary record (the ASCII `.PcbDoc` writes the old form, `PCBDOC-FORMAT.md` §2.7) | none |
| `UNICODE=EXISTS` / `UNICODE__` twins | written for non-ASCII values (`PCBDOC-FORMAT.md` §4.7) | never; non-ASCII text is converted to the code page, lossily (§2) |
| record order | any; significant to violation records (`PCBDOC-FORMAT.md` §6.6) | rule-tree order (Altium Designer 26) or kind number (earlier versions), then `PRIORITY` (§5) |
| `PRIORITY` | the rule's priority in its kind in the document | the document's priority when all rules are exported |
| `UNIQUEID` | per document | the document's value on export; **kept** from the file on import, even when another rule of the document already has the same value (no message; the two rules then share it) |
| `LAYER` | `TOP` or `UNKNOWN`; for rooms `TOP` or `BOTTOM`, the room's side (`PCBDOC-FORMAT.md` §6.6.1, §6.6.6) | the same values |

3. **Rule values in an export are the values at the export**, not a reference to the document: a file and a document
   may hold different values for the same rule.
4. A rule's per-layer keys (`TOPLAYER_MINWIDTH`, `MIDLAYER<n>_MAXWIDTH`, `BOTTOMLAYER_PREFWIDTH`, …) use **fixed
   layer position names**, never the user's layer names. A `Width` rule writes the `_MINWIDTH`/`_MAXWIDTH`/`_PREFWIDTH`
   triple of a layer **only when it differs** from the rule's own `MINLIMIT`, `MAXLIMIT`, `PREFEREDWIDTH`; most `Width`
   rules carry no triple. So the keys do not list the stack: a 6-layer board's `Width` rule may carry `MIDLAYER5` …
   `MIDLAYER30` (mid layers its stack does not have, at a value other than the global one). A missing triple takes the
   rule's global values. `RoutingLayers` always writes all 32 keys `TOP LAYER_V5`, `MID LAYER 1_V5` …
   `MID LAYER 30_V5`, `BOTTOM LAYER_V5`. Rigid-flex boards add triples with a substack GUID (`TOPLAYER_{…}_MINWIDTH`,
   `PCBDOC-FORMAT.md` §6.6.4).

   A `Width` rule with the full 32-layer key set (`MIDLAYER1` … `MIDLAYER30`), imported into a board with fewer
   layers, is stored with all its keys, and exported again with them: the keys are matched by name and nothing is
   dropped or remapped. Whether a position the target stack lacks has any effect on DRC is not specified (§12).

   **Import recomputes the global limits from the layers of the target stack.** Example: file values `MINLIMIT` 8,
   `PREFEREDWIDTH` 10, `MAXLIMIT` 100 mil; `TOPLAYER` 5/12/50, `MIDLAYER1` 6/9/60, `MIDLAYER10` 50/55/90
   (min/pref/max), imported into a board whose stack has Top, Mid 1, Mid 2 and Bottom. The rule editor then shows Top
   5/12/50, Mid 1 6/9/60, Mid 2 and Bottom 8/10/100 mil (the file's globals) and no row for Mid 10; the summary values
   show N/A. Stored and exported: `MINLIMIT=5mil` (the smallest minimum over the **stack's** layers), `MAXLIMIT=100mil`,
   `PREFEREDWIDTH=10mil`, then each triple member written only where it differs from the new globals:
   `TOPLAYER_MINWIDTH` dropped (now equal), `MIDLAYER2_MINWIDTH` … `MIDLAYER30_MINWIDTH` and `BOTTOMLAYER_MINWIDTH` =
   8 mil added for every position without a key, present or not, and the `MIDLAYER10` triple kept unchanged although
   the stack lacks that layer and it did not enter the minimum. This happens on import alone, without opening the rule.
   Values of positions absent from the stack are therefore kept as data but ignored by the global limits.

## 5. File model

* **Content**: the rules the user ticked in the *Select Design Rules* dialog (a tree of rule set, category, kind and
  rule, all ticked by default). Disabled rules are exported (`ENABLED=FALSE`).
* **Rules without an editor page are not exported**: a rule of kind 59 `SilkToBoardRegionClearance` (only the common
  keys) is not in the dialog's tree and not in the file.
* **Order.** Altium Designer 26 writes the rules in the order of the rule editor's tree: by category (Electrical,
  Routing, SMT, Mask, Plane, Testpoint, Manufacturing, High Speed, Placement, …), within a category by kind in the tree's order, within a
  kind by `PRIORITY` ascending (the kind sequence is in A.1). Earlier versions sort by `TRuleKind` number (`PCBDOC-FORMAT.md`
  §6.6.4, Appendix A.10) ascending, then `PRIORITY`. `PRIORITY` values are contiguous per kind, starting at 1. Readers MUST NOT
  rely on the order; they MUST use `PRIORITY` for precedence (as for `Rules6`, `PCBDOC-FORMAT.md` §6.6.1). Writers MAY use either
  order; Altium Designer imports both.
* **Kinds**: the kinds of `PCBDOC-FORMAT.md` §6.6.4 (0–66) and the kinds 67 `RoutingNeckDown` and 68 `WireBonding`
  of `NewRules6` (`PCBDOC-FORMAT.md` §6.6.8); A.1 lists those found in rule files. A rule file has one line format for all
  kinds: rules of kinds 65–68 are written as lines of §3, with their own keys, among the other rules in rule-tree order,
  and are imported back unchanged. Where a rule is stored in the document (`Rules6` or `NewRules6`) is not visible in the
  file. Kind 69 `ZAxisClearance` has no entry in the Altium Designer 26 rule editor or in the *Select Design Rules*
  tree, so that version does not write it (§12).
* **Rooms are rules**: `RoomDefinition` (kind 22) rules are exported with the others, with their vertex list
  (`KIND<i>`, `VX<i>`, `VY<i>`, `CX<i>`, `CY<i>`, `SA<i>`, `EA<i>`, `R<i>`) exactly as in `PCBDOC-FORMAT.md` §6.6.6.
* **No names or counts for the file as a whole.** The number of rules is the number of lines.
* **Rule sets.** Altium Designer 26 has *rule sets* (an open-beta feature: rules grouped into named sets, imported
  **to** a chosen set or according to the rule-set information in the file, §11). It writes the set of each rule in
  the key `CUSTOMRULESETNAME` (§4). Whether a file can hold rules of several sets is not specified (§12).

## 6. Per-kind content

Every kind has the keys of `PCBDOC-FORMAT.md` §6.6.4/§6.6.5; this section lists the values of the common keys in rule files.

| Key | Values |
|---|---|
| `NETSCOPE` | `AnyNet`, `DifferentNets`, `DifferentPairs` |
| `LAYERKIND` | `SameLayer` |
| `SELECTION`, `LOCKED`, `POLYGONOUTLINE`, `UNIONINDEX` | `FALSE`, `FALSE`, `FALSE`, `0` |
| `USERROUTED`, `KEEPOUT` | `TRUE`, `FALSE`; `KEEPOUT` is present in every line, as written by Altium Designer 26 on re-save (`PCBDOC-FORMAT.md` §6.6.1) |
| `DEFINEDBYLOGICALDOCUMENT` | `FALSE` or `TRUE` |
| `COMMENT` | one space when empty; default rules carry default comments such as `Fanout_BGA (Default Rule)` |
| `UNIQUEID` | 8 upper-case letters |
| `ISADVANCED` | not present (a rule made in the Constraint Manager, `PCBDOC-FORMAT.md` §6.6.1, is not exported) |

## 7. Legacy dialect (`route.rul`)

Altium Designer installations include a file `route.rul` among the autorouter's data files, a 7-line file with other key
spelling:

```
RuleKind=Clearance|All=TRUE|Scope0=FromTo
RuleKind=Width|Scope0=Board|Scope1=Net|Scope2=NetClass
RuleKind=RoutingTopology|All=TRUE|ValueCount=1|ValueName0=Topology|Value0=Shortest
```

* Keys are mixed case (`RuleKind`, `All`, `Scope0`, `Scope1`, `ValueCount`, `ValueName<i>`, `Value<i>`), there is no
  pilcrow, CRLF line break, and the file ends with an empty line (`0D 0A 0D 0A`).
* It lists the kinds `Clearance`, `Width`, `RoutingCorners`, `RoutingLayers`, `RoutingPriority`, `RoutingTopology`,
  `RoutingVias` (the kinds the autorouter uses). `ScopeN` names an object class (`Board`, `Net`, `NetClass`, `FromTo`);
  `All=TRUE` marks a rule that applies to all objects.
* It is a template of which rule kinds and scopes exist, not a set of rules: it has no `NAME`, `PRIORITY`, limits or
  `UNIQUEID`. **Import Rules does not read it**: Altium Designer shows the error "Invalid RUL file!" and imports
  nothing. A reader that finds `RuleKind=` as the first key of a line SHOULD treat the file as this dialect; a writer
  MUST NOT use it for rule files meant for Import Rules.

## 8. Related files

* The ODB++ output writes a `.RUL` file named after the design into its `user` folder; its format is not described here.
* The rules of a PCB are stored in the `.PcbDoc` (`Rules6`, `NewRules6`) and in the ASCII `.PcbDoc` (`RECORD=Rule`,
  `PCBDOC-FORMAT.md` §2.7).
* The Constraint Manager's *Export To File* and its rule templates (`ConstraintsManager:SaveTemplateToFile`) also use
  `*.rul` files. Whether they are identical to the files of this specification is not specified (§12).

## 9. Writer checklist

1. Write one line per rule, grouped by kind and by `PRIORITY` within a kind (rule-tree or `TRuleKind` order, §5),
   CRLF line breaks.
2. Write each rule with the keys of `Rules6` in the order of `PCBDOC-FORMAT.md` §6.6.1/§6.6.4. Never a leading `|` (Altium Designer
   skips such a line, §3); no old-form keys; no `UNICODE` keys (Altium Designer writes none, §2).
3. End the last field of every line with 0xB6 before the line break.
4. Write every empty value as one space (`COMMENT= `).
5. Optionally end the line with `|CUSTOMRULESETNAME=<rule set>` (Altium Designer 26 writes it; without it the rule
   goes to the *Default Rule Set*, §4).
6. Give every rule a `UNIQUEID` of 8 upper-case letters that is unique in the target document (Altium Designer keeps
   the file's value even if it collides, §4), a `NAME` and an `ENABLED` key; make `PRIORITY` contiguous from 1 per kind.
7. Encode the file in the code page of the system (Windows-1252 for Western names); no BOM. Characters outside the code
   page cannot be represented.
8. Do not put `|` in names, scope expressions and comments.

## 10. Reader checklist

1. Read bytes, split at LF, remove one CR before it, skip empty lines.
2. Remove one trailing 0xB6 from each line; ignore a leading `|`.
3. Split the line at `|`, each field at its first `=`; keep the order and duplicates.
4. Detect the dialect of §7 by the first key (`RuleKind` against `SELECTION`).
5. Use `RULEKIND` as the kind (there is no kind word); map the renamed kinds of `PCBDOC-FORMAT.md` §6.6.2.
6. Treat unknown keys and kinds as data; keep them for a round trip.
7. Sort by kind and `PRIORITY` yourself; never rely on the record order.
8. Treat a value of exactly one space as empty (§3).
9. Take `CUSTOMRULESETNAME` as the rule's rule set, not as a `Rules6` key; absent means the default set (§4).
10. Do not limit the line length; decode in the writer's code page (Windows-1252 if unknown), not UTF-8.

## 11. Import and export behaviour

### 11.1 Altium Designer 26

* **Export**: right-click *All Rules* in the rule tree (menu: Add Rule Set…, Report…, Export Rules…, Import Rules…) ›
  **Export Rules…** › *Select Design Rules* (tree of rule set › category › kind › rule, all ticked; button **Export**) ›
  *Export Rules to File* (file type "PCB Rule Files (*.rul)", default name `<document name>.RUL` in the document's
  folder).
* **Import**: **Import Rules…** › *Import File* (file dialog) › *Select Design Rules* listing the rules read from the
  file under their rule set (button **Import**) › if the set exists, *Rule Set Already Exists* ("Rule Set "Default Rule
  Set" already exists. What would you like to do with the imported rules?") with **Add to existing rules** (duplicate
  names renamed), **Add and replace matching rules** (same names replaced), **Replace all** (all rules of the set
  removed). A file that is not in the format of §3 (e.g. §7) gives an error dialog "Invalid RUL file!".
* **Add to existing rules, priorities**: an imported rule keeps the `PRIORITY` of the file; rules of the same priority
  (imported and existing) end up in an order that is neither the file order nor the import order, and the kind's
  priorities are then renumbered 1…n. Example: existing rules `Clearance_A` 1 and `Clearance_B` 2, then rules of
  priority 1 imported: the nine priority-1 rules, imported and existing, take priorities 1–9 in a mixed order (the
  existing one becomes 5), and `Clearance_B` becomes 10. A writer that needs a definite order MUST give distinct priorities.
* **Add to existing rules, names**: an imported rule whose name already exists is renamed, and its `UNIQUEID` is kept
  even though it equals the existing rule's. A name that does not end in a digit gets the suffix `_1` (`Rule` →
  `Rule_1`). A name that ends in digits loses them and gets `_<n>`, where n counts such renames through the import in
  file order, across kinds (`K62`, `K65`, `K67` → `K_1`, `K_2`, `K_3`).
* **Add and replace matching rules**: rules of the same name are replaced, new names added; a rule written with
  `LAYER=UNKNOWN` comes back with `LAYER=TOP` after the import (`PCBDOC-FORMAT.md` §6.6.1).
* **Replace all** followed by export gives back the imported rules unchanged apart from the differences of §1.4;
  `UNIQUEID`, names, comments and values are kept.

### 11.2 Further documented behaviour

Altium Designer's documentation also describes the following; it is not confirmed by this specification:

* **Export**: a dialog may select the rule type(s) to export instead of individual rules. In the Constraint Manager the
  command is **File » Export To File**.
* **Import**: if rules of a chosen type exist the user is asked whether to clear them first (Yes: all existing rules of
  that type are deleted and replaced by those in the file; No: they stay, and an imported rule with the **same name**
  overwrites the existing one).
* With rule sets enabled: **Import to** chooses a rule set; **All Rules** imports according to the rule-set information
  in the file. In the *Rule Set Already Exists* dialog, **Add to existing rules** gives a conflicting rule the suffix
  `_<n>`.

## 12. Unresolved aspects

The following aspects are not determined by this specification.

| Topic | What is undetermined | Section |
|---|---|---|
| Pilcrow | The purpose of the 0xB6 byte. | §3 |
| One-space values | How a one-space value of a key other than `COMMENT` (e.g. `OBJECTCLEARANCES= `) is imported. | §3 |
| Double-byte systems | The encoding of names, comments and scope expressions in a file exported on a DBCS system. | §2 |
| Absent layer positions | Whether DRC, or a layer added later, uses per-layer values of positions the stack lacks. | §4 |
| Kind 69 | Whether any version exports or imports rules of kind 69 `ZAxisClearance`, and with which keys. | §5 |
| Rule sets | Files of a document with several rule sets; the *Import to* selector. | §4, §5, §11.2 |
| Duplicate `UNIQUEID` | Whether two rules sharing a `UNIQUEID` after an import have any later effect (DRC, Constraint Manager). | §4 |
| Priority ties | The order Altium Designer gives to imported and existing rules of equal priority. | §11.1 |
| Constraint Manager files | Whether the Constraint Manager's exported files and templates are identical to the files of this specification. | §8 |
| Kind order | The position in the rule-tree order of kinds not listed in A.1. | Appendix A.1 |

---

## Appendix A. Reference tables

### A.1 Rule kinds

Rule kinds that occur in rule files, with the kind numbers of `PCBDOC-FORMAT.md` §6.6.4: 0 `Clearance`, 2 `Width`,
4 `MatchedLengths`, 6 `PlaneConnect`, 7 `RoutingTopology`, 8 `RoutingPriority`, 9 `RoutingLayers`, 10 `RoutingCorners`,
11 `RoutingVias`, 12 `PlaneClearance`, 13 `SolderMaskExpansion`, 14 `PasteMaskExpansion`, 15 `ShortCircuit`,
16 `UnRoutedNet`, 19 `MinimumAnnularRing`, 20 `PolygonConnect`, 22 `RoomDefinition`, 24 `ComponentClearance`,
41 `SupplyNets`, 42 `HoleSize`, 43 `FabricationTestpoint`, 44 `FabricationTestPointUsage`, 48 `LayerPairs`,
49 `FanoutControl`, 50 `Height`, 51 `DiffPairsRouting`, 52 `HoleToHoleClearance`, 53 `MinimumSolderMaskSliver`,
54 `SilkToSolderMaskClearance`, 55 `SilkToSilkClearance`, 56 `NetAntennae`, 57 `AssemblyTestpoint`,
58 `AssemblyTestPointUsage`, 60 `SMDEntry`, 62 `UnpouredPolygon`, 63 `BoardOutlineClearance`, 64 `BackDrilling`,
65 `Creepage`, 66 `ReturnPath`, 67 `RoutingNeckDown`, 68 `WireBonding`. The renamed kinds of `PCBDOC-FORMAT.md` §6.6.2 appear
under their current names (`FabricationTestpoint`, `SilkToSolderMaskClearance`).

Kind order written by Altium Designer 26 (rule-tree order; kinds absent from the document are skipped): `Clearance`,
`ShortCircuit`, `UnRoutedNet`, `UnpouredPolygon`, `Creepage`, `Width`, `RoutingNeckDown`, `RoutingTopology`,
`RoutingPriority`, `RoutingLayers`, `RoutingCorners`, `RoutingVias`, `FanoutControl`, `WireBonding`,
`DiffPairsRouting`, `SMDEntry`, `SolderMaskExpansion`, `PasteMaskExpansion`,
`PlaneConnect`, `PlaneClearance`, `PolygonConnect`, `FabricationTestpoint`, `FabricationTestPointUsage`,
`AssemblyTestpoint`, `AssemblyTestPointUsage`, `MinimumAnnularRing`, `HoleSize`, `LayerPairs`, `HoleToHoleClearance`,
`MinimumSolderMaskSliver`, `SilkToSolderMaskClearance`, `SilkToSilkClearance`, `NetAntennae`,
`BoardOutlineClearance`, `BackDrilling`, `ReturnPath`, `ComponentClearance`, `Height`. The position of other kinds (e.g. `RoomDefinition`,
`SupplyNets`, `MatchedLengths`) is not specified.

### A.2 Byte layout of the line end

| Bytes | Meaning |
|---|---|
| last value bytes | e.g. `33 2E 35 6D 69 6C` (`3.5mil`) |
| `B6` | pilcrow (Windows-1252 ¶), line terminator of the field list |
| `0D 0A` | CRLF (LF is accepted on import) |

## Appendix B. Glossary

* **Rule set**: a named group of rules (Altium Designer 26, open beta); the *Default Rule Set* holds the rules of a
  document without sets.
* **Rule kind**: the type of a rule (`TRuleKind`, `PCBDOC-FORMAT.md` Appendix A.10), named by `RULEKIND`.
* **Pilcrow**: the character ¶, byte 0xB6 in Windows-1252.
* **Rules6**: the rule storage of a `.PcbDoc` (`PCBDOC-FORMAT.md` §6.6).

## Licence

MIT License

Copyright (c) 2026 the RUL-FORMAT contributors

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
