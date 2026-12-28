# Altium Designer `.BomDoc` (ActiveBOM) File Format Specification (unofficial)

Version 0.8 (draft)

**Origin of the information.** This specification is based on publicly available information and on analysis of
BOM document files saved by Altium Designer. No Altium program code was decompiled or examined.

**Status.** Unofficial draft. Not produced, endorsed or reviewed by Altium. Altium, Altium Designer, CircuitMaker and
Protel are trademarks of Altium LLC and its affiliates, used here only to identify the file format. Provided as is,
without warranty: it may be incomplete or wrong, and later versions of Altium Designer may change the format.

**Licence.** MIT License, Copyright (c) 2026 the BOMDOC-FORMAT contributors; full text in the Licence section at the end.

## Contents

1. Introduction
2. Container and text encoding
3. Record grammar
4. Value encoding
5. Document model
6. Record reference (6.1 … 6.18)
7. Columns, views and grouping
8. Part choices, solutions and supplier data
9. Data sources, variants and the project
10. Writer checklist
11. Reader checklist
12. Unresolved aspects

Appendix A. Enumerations · Appendix B. Glossary · Licence

---

## 1. Introduction

### 1.0 Scope

This document specifies the `.BomDoc` file of Altium Designer, the document of the *ActiveBOM* editor: its text
encoding, its record grammar, every record type and key of files saved by Altium Designer, how column layout,
grouping, part choices (solutions), supplier price data, manual items and variant columns are stored, and how the file
relates to the project that lists it. Its purpose is interoperability: to let independently developed software read the
BOM configuration and the stored supply chain data, and write BomDoc files Altium Designer opens. It describes the data
in the file only, not the Altium Designer program.

§2–§4 apply to every reader and writer; §5–§9 are the reference; §10 and §11 collect the requirements for writers and
readers; §12 lists the aspects not yet determined.

A BomDoc is **not a table of the bill of materials**. It stores the *configuration* of the BOM (visible columns,
widths, aliases, sort, filter, options) and the *user decisions and cached supply chain data* per BOM item (notes, line
numbers, part choices, ranks). The component rows, designators and quantities are computed by Altium Designer from the
project's schematic every time the document is opened (§5.2, §9.2). A BomDoc therefore contains no designator list and
no quantities (§5.2).

The project file that lists a BomDoc is specified in `PRJPCB-FORMAT.md`; the schematic sheets whose components the BOM
lists in `SCHDOC-FORMAT.md`; the BOM outputs of output jobs, which use the BomDoc's settings, in `OUTJOB-FORMAT.md`
§7.3.3.

### 1.1 Overview

A `.BomDoc` file is a text file made of *records*. A record starts with `|RECORD=<Type>` on a new line and consists of
`|`-separated `Key=Value` fields (the same notation as the property records of `.SchDoc` header streams, but written
as plain text lines and not inside a binary container).

```
|RECORD=BOM|VERSION=2|FILENAME=<folder>\<name>.BomDoc|KIND=ALTIUM_DESIGNER_LIVEBOM|DATE=01.02.2024|TIME=12:00:00|CURRENCY=USD|PRODUCTIONQUANTITY=1|PERUNITTARGETPRICE=0|PERUNITACTUALPRICE=0
|RECORD=GeneralOptions|OPENEXPORTED=False|ADDTOPROJECT=False|...|SOLUTIONSPERITEM=1|SUPPLIERSPERSOLUTION=1|...
|RECORD=SortOrderOptions|SORTORDER=
|RECORD=VisibleOrderOptions|VISIBLEORDER=Line #=71!Comment=69!Description=99!Designator=97!Quantity=84
|RECORD=VisibleOrderOptions2|BASEVIEW=...|FLATVIEW=...|CONSOLIDATEDVIEW=...
|RECORD=CatalogItem|ITEMTYPE=Automatic-NonVault|UNIQUEID=<library>.IntLib\Cap|...
|RECORD=PartChoice|PARTCHOICETYPE=AUTO_SCHLINKS|SUPPLIERSOURCE=<supplier>|MANUFACTURER=...|...
|RECORD=PartChoiceGroups|GROUPBYFIELDCOUNT=0
```

Layout of a file (§5.1): one `BOM` header record, the option records, one `Catalog` record, then for every BOM item a
`CatalogItem` record followed by its `PartChoice` and `Solution` records and a closing `PartChoiceGroups` record.

### 1.2 Conventions

**Requirement keywords.** The key words MUST, MUST NOT, REQUIRED, SHALL, SHALL NOT, SHOULD, SHOULD NOT, RECOMMENDED,
MAY and OPTIONAL are to be interpreted as described in RFC 2119.

**Informative notes.** Paragraphs and table cells beginning "NOTE:" are informative, as is any statement qualified
by "probably"; they describe a probable interpretation that is not part of the specification. Descriptions of
user-interface options that correspond to a key are informative.

**Normative references.** RFC 2119; `PRJPCB-FORMAT.md` (the project that lists the document); `SCHDOC-FORMAT.md` (the
components and parameters the BOM is built from).

**Citations.** Other specifications of this set are cited by file name, e.g. `SCHDOC-FORMAT.md` §6.1.

**Notation.** `<n>` in a key name stands for a decimal number (`ITEM<n>`, `P<n>`, `Q<n>`, `L<n>`). A *key family* is a
set of keys that differ only in such a number. Hexadecimal digits are upper case.

### 1.3 Conformance

* A **conforming reader** MUST accept every `VERSION` of §1.4 and MUST follow §11.
* A **conforming writer** MUST produce files that follow §2–§4 and §10. The minimum content is defined in §10.1.

### 1.4 Versions

The `BOM` record carries `VERSION`. Known values:

| `VERSION` | Period (informative) | Characteristics |
|---|---|---|
| `1.00` | 2014 to 2020 | old layout: §6.1 key order differs, no `VisibleOrderOptions2`, `CustomColumns`, `ColumnsAliases`, `ManufacturerLinkOptions`, `FavoriteSuppliers`, `CheckOptions`, `LineNumberingOptions`; ends with `CatalogItemGroups`/`CatalogItemGroup`; `GeneralOptions` has 5 keys |
| `2` | 2018 to 2025 | the layout of §1.1 |
| `3` | 2023 | as `2` |
| `4` | 2025 | as `2` |
| `6` | 2024 onwards | as `2` plus `ExternalCheckOptions` (§6.14) |

`1.00` is a string; the others are integers. Altium Designer 26 writes `VERSION=6`.

NOTE: Releases before Altium Designer 18 used a different implementation of ActiveBOM, whose documents Altium Designer
converts when it opens them. Files with `VERSION=1.00` nevertheless carry dates up to 2020, so the value does not
identify the release that wrote the file.

A reader MUST NOT depend on the presence of any key except `RECORD` (§11).

---

## 2. Container and text encoding

### 2.1 File

A `.BomDoc` file is a plain text file, not an OLE2 compound file and not compressed; it starts with the bytes
`|RECORD=BOM|`. The file name extension is `.BomDoc` (mixed case as written by Altium; readers SHOULD compare
case-insensitively). A project lists the document as described in §9.4.

A file of length 0 listed in a project is accepted: Altium Designer gives it the document kind `BOM`, opens it,
builds the whole document from the compiled project and writes it to that path when the project is closed. A writer
MAY therefore create a BomDoc as an empty file listed in the project.

### 2.2 Character encoding and BOM

* Files are UTF-8 without a byte order mark, or text in the ANSI code page of the machine that saved them. Both forms
  occur in files with `VERSION=2`.
* Most files are pure ASCII. Non-ASCII characters occur in descriptions, aliases and paths: `µ`, `±`, `°`, `¦` (U+00A6,
  the in-value list separator of §4.4) and characters of other scripts, such as Chinese manufacturer aliases or
  Cyrillic folder names in `FILENAME`.
* In ANSI files these are single bytes of the code page: `A6` (`¦`), `B1` (`±`), `B5` (`µ`), `B0` (`°`) in cp1252, or
  bytes of another code page such as cp1251.
* Text that was already mis-decoded before it reached Altium Designer (`Â²` for `²`) is stored unchanged; it is not a
  format feature.
* **Altium Designer 26 writes the ANSI code page of the machine (for example cp1252), not UTF-8, and never writes a
  byte order mark.** Characters outside the code page are lost on writing: `Ω` (U+03A9) is written as `O`, `Ж` and `中`
  as `?`. A re-saved `VERSION=2` file in the ANSI code page keeps its bytes.
* **Altium Designer 26 decides the encoding by the byte order mark alone:**
  * With the UTF-8 BOM `EF BB BF`, the file is read as UTF-8. Saving drops the BOM and writes the ANSI code page again,
    losing what the code page cannot hold (an alias `Näé Ω中` is written as the cp1252 bytes `4E E4 E9 20 4F 3F`).
  * Without a BOM, the file is read in the ANSI code page, one character per byte, even when it is valid UTF-8: the
    alias `Näé Ω中` is shown as `NÃ¤Ã© Î©ä¸`. Saving writes the same characters back in the code page, so the bytes
    of such text come out unchanged.
  * In both cases the item values taken from the sheet (`DESCRIPTION`, `SELECTEDPARAMETERSHASH`,
    `COMPONENTPARAMETERS`) are rewritten from the sheet in the ANSI code page (`€` as `80` in cp1252), whatever the
    file held.
  So Altium Designer 26 shows the non-ASCII text of a UTF-8 file without BOM as mis-decoded characters, although a
  re-save keeps the bytes.

A reader MUST decode a file that starts with `EF BB BF` as UTF-8. A file without BOM SHOULD be decoded as
`PRJPCB-FORMAT.md` §2.2 specifies: as UTF-8 when it is valid UTF-8 and otherwise as the ANSI code page (cp1252 by
default); the byte `A6` alone then means `¦`. This differs from Altium Designer 26, which reads every BOM-less file in
the ANSI code page, but it shows UTF-8 files as their writers meant them.

A writer SHOULD write plain ASCII where it can. Text with other characters MUST be written in one of two forms: the
ANSI code page without BOM (cp1252; what Altium Designer 26 writes, byte for byte, losing characters outside the code
page), or UTF-8 **with** the BOM `EF BB BF`, which Altium Designer 26 reads correctly. A writer MUST NOT write non-ASCII
text as UTF-8 without BOM, which Altium Designer 26 reads as cp1252.

### 2.3 Line ends

Line ends are `CRLF` or `LF`, never mixed in one file (`LF` files result from version-control checkouts or other
tools). Altium Designer writes `CRLF` after every record including the last. Every file ends with a line end after its
last record. A reader MUST accept both; a writer SHOULD write `CRLF`. Altium Designer accepts a file with bare `LF`
and rewrites it with `CRLF`.

### 2.4 Embedded line ends

A value MAY contain line ends (inside `DESCRIPTION`, `SELECTEDPARAMETERSHASH` and `COMPONENTPARAMETERS`, when the part
data contains newlines). The embedded line end is written as is, not escaped. A new record is therefore recognised not
by a line end alone but by a line end that is followed by `|RECORD=` (§3.1).

---

## 3. Record grammar

### 3.1 Records

```
record  = "|" field *( "|" field )
field   = key "=" value
file    = record *( eol record ) eol
```

* The first field of every record is `RECORD=<Type>`.
* A record ends at the first line end that is immediately followed by `|RECORD=`, or at the end of the file. The line
  end may be `CR LF` or `LF`; it is not part of the record.
* A reader splits a record at every `|` and each field at the first `=`. The value is the rest of the field, so it MAY
  contain `=` (it does, in `VISIBLEORDER`, `COMPONENTPARAMETERS`).
* In lists a `|` is replaced by `¦` (§4.4). **Altium Designer does not escape a `|` in free text**: a component
  description `A|B "C" ~D` is written as `DESCRIPTION=A|B "C" ~D` in `CatalogItem` and inside
  `SELECTEDPARAMETERSHASH` / `COMPONENTPARAMETERS`, so the record then holds a field `B "C" ~D` without `=`. (A
  schematic sheet stores the `|` of a description as the byte `0x8E` in the ANSI value and as `¦` only in the value's
  `%UTF8%` twin, `SCHDOC-FORMAT.md` §4.7; the BomDoc gets it back as `|`, and a real `¦` in a description is written
  as `|` too.) A reader SHOULD therefore append a field without `=` to the value of the field
  before it, with a `|` between.
* There is no escaping of `=` or of the `\` character; backslashes are ordinary characters (library paths).

### 3.2 Names and letter case

Record types and keys are written in the case shown in this document (types in `CamelCase`, keys in upper case except
`RECORD`). A reader SHOULD compare them case-insensitively.

### 3.3 White space

There is no white space around `|` or `=`. A leading or trailing space inside a value is data (`PROVIDERNAME= `,
`SUPPLIERSOURCE= `, a single space, are valid values).

### 3.4 Order, duplicates and unknown content

* The records of §5.1 appear in a fixed order.
* The key order within a record type is fixed for a given `VERSION`, with the optional keys of §6 omitted when absent
  (§6 gives the order).
* A record type may repeat (`CatalogItem`, `PartChoice`, `Solution`, `PartChoiceGroups`, `ManufacturerLink`,
  `CatalogItemGroup`, `PartLifecycle`); the others occur exactly once.
* A reader MUST ignore record types and keys it does not know and SHOULD preserve them when re-writing the file.

---

## 4. Value encoding

### 4.1 Booleans

`True`/`False` in `GeneralOptions` for `VERSION` ≥ 2, `TRUE`/`FALSE` for the `VERSION=1.00` layout of the same keys and
for `GROUPEXPANDED`. `PINNED=True`, `NOTUSED=True` occur only with value `True` (the key is absent otherwise). A reader
SHOULD accept any letter case.

### 4.2 Numbers

Integers in decimal without sign or leading zeros. Prices and quantities use `.` as the decimal separator regardless of
the locale (`0.33298801`, `1.04895985996326`). `NaN` is a valid value of `BESTUNITPRICE`. `LASTUPDATEDAT` is a floating
point day count (`45000.5`).

NOTE: `LASTUPDATEDAT` is probably a Delphi `TDateTime` (days since 1899-12-30; 45000 is then 2023-03-15).

### 4.3 Dates and times

`BOM` `DATE` and `TIME` use the **locale of the machine that saved the file**: `01.02.2024`, `2/1/2024`, `1/2/2024`,
`01/02/2024`, `12:00:00`, `1:00:00 PM` (files without either key exist, §6.1). A reader MUST NOT parse them as one fixed
format; treat them as informational. Altium Designer 26 writes the time of the save in **UTC**, not local time (a
save at 00:30 local time on 2 February at UTC+1 is written `DATE=01.02.2024`, `TIME=23:30:00`).

### 4.4 Lists

Three list forms occur:

* **`!`-separated list of `name=value`** pairs: `VISIBLEORDER`, `BASEVIEW`, `FLATVIEW`, `CONSOLIDATEDVIEW`,
  `CUSTOMCOLUMNS`, `COLUMNSALIASES`, `SORTORDER`, `GROUPORDER` (§6.3–§6.6). The list is split at `!`; a pair is split at
  the **last** `=`. A column name may contain `#`, `@`, `.`, `/`, `(`, `)` and spaces; whether it may contain `=` is not
  specified. `!` also separates `SUPPLIERS` in `FavoriteSuppliers` (a list of plain names).
* **`,`-separated list of `name=value` pairs**, items containing `,`, `"` or `=` in double quotes: `CHECKGROUPCOMPPARAMS`
  (§6.9), `COMPONENTPARAMETERS`, `SELECTEDPARAMETERSHASH` (§6.15, §6.16). No escape for a `"` inside a quoted item is
  defined.
* **`¦`-separated list** (U+00A6 BROKEN BAR, standing in for `|`; the bytes `C2 A6` in UTF-8 files and the single byte `A6`
  in ANSI files, §2.2): `MANUFACTURERALIASES`, `DATASHEETS`, `LIFECYCLE<i>` (§8.2).

### 4.5 Strings, paths and identifiers

* `FILENAME` is the absolute path where the document was saved (`<folder>\<name>.BomDoc`), or a temporary name
  ending in `.$$$` (`<folder>\<name>.$$$`). Altium Designer 26 writes the
  temporary name when the document is saved from its editor, and the real path when the
  document is saved through the scripting interface (§6.1). It is not used to locate the file and a reader MUST ignore
  it.
* `UNIQUEID` of a catalog item: `<library file name>\<library reference>` for library components
  (`<library>.IntLib\Cap`), or two lower-case GUIDs separated by `\` for managed (Workspace) components
  (`xxxxxxxx-xxxx-xxxx-xxxx-xxxxxxxxxxxx\yyyyyyyy-yyyy-yyyy-yyyy-yyyyyyyyyyyy`).
* `PROVIDERGUID` is an upper-case GUID without braces (`7A819525-F41E-4ADC-9CD0-9D9FA8B5FCE8`).
* Empty value: `Key=` (the key is present with no characters), never omitted for the mandatory keys of §6.

### 4.6 Binary values

`FilterOptions` `FILTER` holds an upper-case hexadecimal dump of a Delphi binary property stream (`TPF0` signature,
§6.7). Empty means no filter.

---

## 5. Document model

### 5.1 Record order

Written by Altium Designer (`VERSION` ≥ 2, ignoring the repeats):

```
BOM
GeneralOptions
SortOrderOptions
GroupOrderOptions
VisibleOrderOptions
VisibleOrderOptions2
CustomColumns
ColumnsAliases
FilterOptions
CheckGroupCompParamsOptions
ManufacturerLinkOptions
FavoriteSuppliers
CheckOptions
ExternalCheckOptions        (VERSION 6 only)
LineNumberingOptions        (optional; §6.11)
PartLifecycleProvider       (with parts-provider data only; §8.2)
PartLifecycle*              (idem)
Catalog
{ CatalogItem  [ ManufacturerLink ]  { PartChoice | Solution }*  PartChoiceGroups }*
```

`VERSION=1.00` writes: `BOM`, `GeneralOptions`, `SortOrderOptions`, `GroupOrderOptions`, `VisibleOrderOptions`,
`FilterOptions`, `CheckGroupCompParamsOptions` (optional), `Catalog`, then the item group as above, then
`CatalogItemGroups` and `CatalogItemGroup`* (§6.18).

A `ManufacturerLink`, `PartChoice` or `Solution` belongs to the nearest preceding `CatalogItem` (§8.4);
`PartChoiceGroups` closes that item (in `VERSION` 6 files it carries the extra key `GROUPSORTORDER`).

### 5.2 What is stored where

| Information | Stored in the BomDoc? | Where |
|---|---|---|
| Component list, designators, quantities, values | **No** (computed from the compiled project every time the document is opened; no record or key holds a designator) | – |
| Which columns are shown, their order and width | yes | `VisibleOrderOptions`, `VisibleOrderOptions2` (§7.1) |
| Column aliases, custom columns | yes | `ColumnsAliases`, `CustomColumns` (§7.3) |
| Sort order, grouping, filter | yes | `SortOrderOptions`, `GroupOrderOptions`, `FilterOptions` |
| Supply chain options (solutions per item, suppliers per solution, quantity for pricing, currency) | yes | `BOM`, `GeneralOptions` (§6.1, §6.2) |
| Favourite suppliers, BOM check levels, line numbering options | yes | §6.10–§6.12 |
| A snapshot of one BOM item (library, comment, description, parameters) | yes | `CatalogItem` (§6.16) |
| Per-item note, line number, target price | yes | `CatalogItem` |
| Part choices, ranks, supplier data, price breaks | yes (cached) | `PartChoice`, `Solution` (§8) |
| Variant columns | column names only | §9.3 |
| Variants themselves | **No** (stored in the project file, §9.3) | – |

### 5.3 Identity of a BOM item

A BOM item is identified by `UNIQUEID` (library + reference) **plus** the values in `SELECTEDPARAMETERSHASH`
(§6.15). Several `CatalogItem` records may have the same `UNIQUEID` when their grouping parameters differ (one
`<library>.IntLib\Res3` item for each resistor value).

### 5.4 Load and save behaviour

When Altium Designer loads a BomDoc through its project and saves it again:

* every option, the column aliases, custom columns, sort order, item notes, line numbers and custom parameters are kept
  unchanged (`PRODUCTIONQUANTITY`, `SOLUTIONSPERITEM`, `SUPPLIERSPERSOLUTION`, `CUSTOMCOLUMNS`, `COLUMNSALIASES`,
  `SORTORDER`, `NOTE`, `LINENUMBER`, `CUSTOMPARAMETERS`);
* `FILENAME`, `DATE` and `TIME` are updated, and the line ends become `CRLF`;
* a `PartChoice` is kept (`PARTCHOICETYPE`, rank, price breaks) and **rewritten with the full key set**: the optional
  keys `MANUFACTURERALIASES`, `CIIVAID`, `ORIGINALCURRENCY`, `SUPPLIERURL`, `PRODUCTPHOTOURL`, `MANUFACTURERPACKAGING`,
  `SUPPLIERPACKAGING`, `DATASHEETS`, `LASTUPDATED` are added with empty values (`ORIGINALCURRENCY` takes the value of
  `CURRENCY`), and each price break gains `L<i>=` (empty); the order is `PARTCHOICETYPE SUPPLIERSOURCE MANUFACTURER MANUFACTURERALIASES MANUFACTURERPARTNO CIIVAID SUPPLIER SUPPLIERPARTNO PROVIDERNAME PROVIDERGUID DESCRIPTION RANK AVAILABLEQUANTITY BESTUNITPRICE CURRENCY ORIGINALCURRENCY SUPPLIERURL PRODUCTPHOTOURL MANUFACTURERPACKAGING SUPPLIERPACKAGING DATASHEETS LASTUPDATED PRICECOUNT P1 Q1 L1 …`;
* a `Solution` record for a manufacturer part that the item has no `PartChoice` for is removed (§8.3).

A reader may take the order above as the current full layout of `PartChoice`, and a writer may omit optional keys.

---

## 6. Record reference

Key tables give: key, type or values, and meaning. "Presence" states whether a key is always written or optional.

### 6.1 `BOM`

Exactly one, first.

| Key | Type | Meaning |
|---|---|---|
| `RECORD` | `BOM` | |
| `VERSION` | string | `1.00`, `2`, `3`, `4`, `6` (§1.4) |
| `FILENAME` | path | path where saved (§4.5); optional. Altium Designer rewrites it on every save |
| `KIND` | string | always `ALTIUM_DESIGNER_LIVEBOM` |
| `DATE`, `TIME` | string | date and time of the save (§4.3); optional, absent together with `FILENAME`. Altium Designer 26 writes, for example, `DATE=01.02.2024`, `TIME=12:00:00` (locale of the machine; the time in UTC, §4.3) and refreshes both on every save |
| `CURRENCY` | string | ISO 4217 code of the BOM currency (`USD`, `AUD`, `EUR`, `CHF`), or empty; optional. Empty in a document created by Altium Designer from a project without one |
| `PRODUCTIONQUANTITY` | integer | number of boards ("Production Quantity" in the Properties panel); usually `1`; absent in most `1.00` files |
| `PERUNITTARGETPRICE` | number | target price per unit (usually `0`) |
| `PERUNITACTUALPRICE` | number | cached total price of one unit (`0`, or a price such as `12.34`) |

Key order: `RECORD VERSION FILENAME KIND DATE TIME CURRENCY PRODUCTIONQUANTITY PERUNITTARGETPRICE PERUNITACTUALPRICE` for
`VERSION` ≥ 2 and `RECORD FILENAME KIND VERSION DATE TIME CURRENCY PERUNITACTUALPRICE` for `1.00` (note `VERSION` after
`KIND`). Optional keys may be missing; the order of the keys present does not change.

### 6.2 `GeneralOptions`

Exactly one. `VERSION` ≥ 2 (22 keys, in this order):

| Key | Known values | Meaning |
|---|---|---|
| `OPENEXPORTED` | `False` | probably: open the exported file after generating it |
| `ADDTOPROJECT` | `False` | probably: add the exported file to the project |
| `FORCEFIT` | `False` | probably: an export option (force the columns to fit) |
| `NOTFITTED` | `False`, `True` | "Show Not Fitted" (Properties panel, *BOM Items*): show not-fitted components; `True` also adds the column `Fitted` to every view (§7.1) |
| `TEMPLATEFILENAME` | empty | export template |
| `BATCHMODE` | `0` | export file format (see below) |
| `SUPPLIERPRODQTY` | `0` | quantity used for supplier pricing; see `1.00` below |
| `SUPPLIERAUTOQTY` | `False` | probably: derive the pricing quantity from the production quantity |
| `SUPPLIERUSECACHEDPRICING` | `False` | probably: use the stored prices |
| `SUPPLIERCURRENCY` | empty | not specified |
| `SOLUTIONSPERITEM` | `1` | "Solutions per Item" (Properties panel) |
| `SUPPLIERSPERSOLUTION` | `1` | "Suppliers per Solution" |
| `DISPLAYTOTALROW` | `False` | not specified |
| `DISPLAYSUBTOTALSFORGROUPS` | `False` | not specified |
| `INCLUDEPCBPARAMETERS` | `False` | PCB data source enabled ("The PCB") |
| `INCLUDEDBPARAMETERS` | `False` | database data source ("Database") |
| `INCLUDEVAULTPARAMETERS` | `False` | probably: server/Workspace parameters data source |
| `INCLUDECLOUDPARAMETERS` | `False` | Altium Cloud Services parameters ("Altium Cloud Services") |
| `INCLUDEDOCUMENTPARAMETERS` | `False` | document parameters ("Document Parameters") |
| `FILTEROUTRISKYSOLUTIONS` | `True`, `False` | probably: "Exclude Invalid SPNs" (the box is clear for `False`) |
| `DESIGNATORGROUPING` | `No`, `Dash`, `Dots`, `Dash2` | "Designator Grouping" (Properties panel, *BOM Items*): how a run of designators is written; see the table below |

A document that Altium Designer creates from scratch has `SOLUTIONSPERITEM=0`, `SUPPLIERSPERSOLUTION=0` and
`FILTEROUTRISKYSOLUTIONS=False`; files saved after the document was shown in the editor have `1`, `1`, `True`. Other
values (`SOLUTIONSPERITEM=2`, `SUPPLIERSPERSOLUTION=3`, `PRODUCTIONQUANTITY=50`) are read and re-saved unchanged.

The values listed for the rows other than `NOTFITTED`, `FILTEROUTRISKYSOLUTIONS` and `DESIGNATORGROUPING` are the
defaults; other values of these options are not specified.

`DESIGNATORGROUPING` values:

| Value | Entry in the drop-down |
|---|---|
| `No` | `R1, R2, R3` (no grouping; the default) |
| `Dash` | `R1-R3` |
| `Dots` | `R1...R3` |
| `Dash2` | `R1-3` |

`VERSION=1.00`: only `BATCHMODE=5`, `SUPPLIERPRODQTY=10`, `SUPPLIERAUTOQTY=TRUE`, `SUPPLIERUSECACHEDPRICING=TRUE`,
`SUPPLIERCURRENCY=` (empty or `USD`).

`BATCHMODE`, `FORCEFIT`, `SUPPLIERAUTOQTY`: the same option names occur in the `General` item of BOM outputs in output
jobs (`BatchMode`, `ForceFit`, `SupplierAutoQty`, `OUTJOB-FORMAT.md` §7.3.3), where they take other values: `BatchMode`
0, 1, 2, 3, 5 or 6; 5 goes with an Excel template (`.xlsx`, `.xlt`, `.xltx`, `.xls`) or none, 2 and 6 with an `.xlsx`
template. `ForceFit` is `True` or `False`; `SupplierAutoQty=True` goes with a `SupplierProdQty` greater than 1.

NOTE: `BATCHMODE` probably selects the *File Format* of the export options (*CSV*, *Tab Delimited Text*, *MS-Excel*,
*Generic XLS*, *Portable Document Format*, *Web Page*, *XML Spreadsheet*) as 0 = CSV, 1 = text, 2 = MS-Excel,
5 = Generic XLS, 6 = PDF (made from an Excel template), and 3 and 4 = Web Page and XML.

### 6.3 `SortOrderOptions`, `GroupOrderOptions`

One key each: `SORTORDER` and `GROUPORDER`, a `!`-list (§4.4) of `<column>=<Up|Down>` and `<column>=True`, or empty.
Examples: `Designator=Up`, `Description=Up!Designator=Up`, `Line #=Up`, `Footprint=Down`; `GROUPORDER=Comment=True`.
The list order is the sort priority (first entry first). A new document made by Altium Designer 26 has
`SORTORDER=Description=Up!Designator=Up`; an edited value is kept on re-save.

What Altium Designer 26 writes:

* A click on a column header sorts by that column ascending: `SORTORDER=Designator=Up`.
  A second click on the same header gives `Designator=Down`.
  A Shift+click on another header appends it as a secondary key: `Designator=Down!Description=Up`.
* Switching the view mode (Base, Flat, Consolidated) clears the sort: `SORTORDER=`.
* **Group by** (the toolbar drop-down, which groups the grid by one or more columns and shows them as chips above the
  grid) is **not stored**: `GROUPORDER` stays empty. The meaning of a non-empty `GROUPORDER` such as `Comment=True` is
  not specified (§12).

### 6.4 `VisibleOrderOptions`

`VISIBLEORDER` = `!`-list of `<column>=<width>` in display order (§7.1); may be empty.

### 6.5 `VisibleOrderOptions2`

Three keys, `BASEVIEW`, `FLATVIEW`, `CONSOLIDATEDVIEW`, each a column list like §6.4, one per view mode of the editor
(Flat, Base, Consolidated view). `VERSION` ≥ 2 only. See §7.1 for the width `-1`.

### 6.6 `CustomColumns`, `ColumnsAliases`

`CUSTOMCOLUMNS`: `!`-list of `<name>=<width>` of user-added columns, usually empty (example `<column 1>=72!<column 2>=65`).
`COLUMNSALIASES`: `!`-list of `<column>=<alias>`; Altium Designer's default is `Comment=Name` (`Comment` is displayed as
`Name`). `VERSION` ≥ 2 only. See §7.3.

### 6.7 `FilterOptions`

One key `FILTER`: empty, or the hex dump of a 62-byte stream:
`54 50 46 30 0E 'TFilterWrapper' 00 0D 'Filter.Active' 09 0F 'Filter.Criteria' 0A 04 00 00 00 00 00 00 00 00 00`, i.e. a
Delphi binary object stream (`TPF0`) of a `TFilterWrapper` with `Filter.Active=False` and an empty criteria value
(`VERSION=1.00`). The encoding of a non-empty criteria value is not specified (§12).

### 6.8 (reserved)

### 6.9 `CheckGroupCompParamsOptions`

One key `CHECKGROUPCOMPPARAMS`, a `,`-list of `<name>=<0|1>`. The default is
`Comment=0,Description=0,Value=0,Footprint=1`; files also have `Value` and `Description` swapped, `Footprint=0` or
`Description=1`. Optional in `VERSION=1.00`.

The list names the parameters that must be equal for two components to be one BOM item (§5.3): `0` means the parameter
is compared, `1` that it is ignored. With the default, components that differ only in `Value` (330uF, 470uF, 1uF) are
separate items, while components that differ only in `Footprint` are grouped.

The list is edited in the *Component Grouping* dialog (Properties panel, *BOM Items* » *Component Grouping* » Edit), a
grid of *Parameter Name* and a *Check* box:

* `0` is a **checked** box (the parameter differentiates items), `1` an unchecked one. The default
  `Comment=0,Description=0,Value=0,Footprint=1` shows Comment, Description and Value checked and Footprint unchecked.
* The names keep their order in the list whatever is checked (`Comment=0,Description=1,Value=0,Footprint=1`,
  `Comment=0,Description=1,Value=1,Footprint=0`, `Comment=0,Description=0,Value=0,Footprint=0`).
* *Add* appends a row for any parameter name typed or picked: `…,Footprint=0,Part Code=0`.
* On every change the items are rebuilt: clearing Value and Description merges components that differ only in these
  into one item with `STATUS=Ambiguous component` (Appendix A.4); checking them again restores the separate items.

### 6.10 `ManufacturerLinkOptions`, `FavoriteSuppliers`

`MANUFACTURERLINKPARAMETERS`: empty (the "Manufacturer Link Fields").
`FavoriteSuppliers`: `PARTSOURCES` (optional, empty), `SUPPLIERS` (`!`-list of supplier names, usually empty, e.g.
`<supplier 1>!<supplier 2>!<supplier 3>`), `USESUPPLIERORDER` (`False`, `True`; probably: the list order is the preference order).

### 6.11 `CheckOptions`, `LineNumberingOptions`

`CHECKLEVELS`: a list of `<Check_name>=<Level>` (BOM checks, each with a report level), e.g.
`Component_has_been_deleted=Error`, or empty. The separator between several entries is not specified.
`LineNumberingOptions` (optional): `STARTVALUE`, `INCREMENT`, empty or numbers such as `1`, `1` ("Start number" and
"Increment" of the *Line # Options* dialog).

### 6.12 `Catalog`

One key `DBLINKFILEPATH`, empty (probably: the database link file of the *Database* data source).

### 6.13 (reserved)

### 6.14 `ExternalCheckOptions`

`VERSION` 6 only: `CHECKLEVELS`, empty. Probably holds the levels of external (cloud / supply chain) checks.

### 6.15 `SELECTEDPARAMETERSHASH` and `COMPONENTPARAMETERS` strings

Keys of `CatalogItem`, see §6.16. Grammar of both: comma-separated items; an item containing a comma, a space-like
special character or an `=` is wrapped in double quotes.

* `COMPONENTPARAMETERS`: items `Name=Value`: `Comment=Res3,"Component Kind=Standard",Description=Resistor,
  Footprint=...,"Library Name=<library>.IntLib","Library Reference=Res3",Value=1K,...`. The quote wraps the
  **whole** item, including the name, so a value with spaces is written `"Description=Thermal Fuse"`. It lists every
  parameter of the component with its value, including the parameters of the manufacturer link and supplier link
  fields (`"Manufacturer 1=<name>"`, `"Manufacturer Part Number 1=<MPN>"`, `"Supplier 1=<supplier>"`,
  `"Supplier Part Number 1=<SPN>"`) and, for components with several links, the keys `ComponentLink1Description`,
  `ComponentLink1URL`. Names always present: `Comment`, `Component Kind`, `Footprint`, `Ibis Model`, `Library Name`,
  `Library Reference`, `PCB3D`, `Pin Info`, `Signal Integrity`, `Simulation`.
  NOTE: The names are probably written in alphabetical order ignoring letter case; a reader MUST NOT depend on the order.
* `SELECTEDPARAMETERSHASH`: the values of the grouping parameters of §6.9 for the component, comma separated, quoted
  like above, e.g. `"0805 Resistor",1K,"0805 Thick Film Resistor 1%"`, `RES,10k,Resistor`, `100nF,Cap,Capacitor`.
  Rule (`VERSION` ≥ 2): take the value of every parameter checked (`=0`) in `CHECKGROUPCOMPPARAMS`, leave out
  parameters the component does not have, **sort the values in ascending order ignoring letter case** (so `_` sorts
  before letters, as in lower-case comparison: `AB_1,ABC`), and join them with commas, quoting a value that
  contains a space or a comma. Example, with Comment, Description, Value and Footprint checked:
  `330uF,CAP_6032,PN-0001,"Tantalum capacitor"` (Value, Footprint, Comment, Description); with an added parameter
  `Part Code`, its value is included for components that have it and omitted for the others. The hash does not say
  which parameter a value came from. It identifies the BOM item among those with the same `UNIQUEID` (§5.3); it is
  empty for managed components (`Automatic-Vault`).
  In `VERSION=1.00` files the values are either sorted or in the order of `CHECKGROUPCOMPPARAMS`.

In files of `VERSION=1.00` the values in `COMPONENTPARAMETERS` are not text but decimal numbers (`"Library Name=123456789",
Value=987654321`), references to a string table of the old implementation. Their decoding is not specified.

### 6.16 `CatalogItem`

One per BOM item known to the document; a document whose BOM was never populated (e.g. a template) has none. Altium
Designer writes one record per distinct combination of `UNIQUEID` and `SELECTEDPARAMETERSHASH`.

| Key | Type | Meaning | Presence |
|---|---|---|---|
| `ITEMTYPE` | string | `Automatic-NonVault`: library component from a file library; `Automatic-Vault`: component placed from a Workspace (Appendix A.2) | always |
| `UNIQUEID` | string | §4.5 | always |
| `DESIGNITEMID` | string | the component's `Design Item ID` (library reference, or the Workspace item id, `CMP-00000-1`); used to match items when ranks are imported | always (written last in `VERSION=1.00`, §6.16.1) |
| `ITEMSOURCE` | string | library file name, or Workspace name | `VERSION` ≥ 2 |
| `STATUS` | string | `Unknown`, `Ambiguous component`, `Out of Date` (Appendix A.4) | `VERSION` ≥ 2 |
| `DESCRIPTION` | string | component description (may contain line ends, §2.4) | optional |
| `USERCOMMENTS` | string | the Comment parameter | always |
| `NOTE` | string | user note of the item, usually empty | always |
| `LINENUMBER` | string | user line number (`Line #` column), usually empty | `VERSION` ≥ 2 |
| `SELECTEDPARAMETERSHASH` | list | §6.15 | optional |
| `COMPONENTPARAMETERS` | list | §6.15 | optional |
| `CUSTOMPARAMETERS` | list | values the user typed into custom columns and custom parameters of the item (`PCB Footprint=0402`), usually empty | `VERSION` ≥ 2 |
| `TARGETPRICE` | number | user target price of the item (always after `UNIQUEID`) | optional |

#### 6.16.1 Key order

Main key order: `RECORD ITEMTYPE UNIQUEID DESIGNITEMID ITEMSOURCE STATUS DESCRIPTION USERCOMMENTS NOTE LINENUMBER
SELECTEDPARAMETERSHASH COMPONENTPARAMETERS CUSTOMPARAMETERS`. `VERSION=1.00` files have `RECORD ITEMTYPE UNIQUEID
DESCRIPTION USERCOMMENTS NOTE SELECTEDPARAMETERSHASH COMPONENTPARAMETERS DESIGNITEMID`. Other key sets are these two with
optional keys missing or `TARGETPRICE` after `UNIQUEID`. A reader MUST NOT depend on the order.

`STATUS`: see Appendix A.4. Altium Designer 26 writes `STATUS=Unknown` for items with and without supplier data, and
also for an item whose row shows a lifecycle warning: the warning icon of a row is not stored in `STATUS`.

### 6.17 `PartChoiceGroups`

Closes each item. `GROUPBYFIELDCOUNT` is `0`. `GROUPSORTORDER=Ascending` is written by `VERSION` 6. The meaning of
these keys is not specified.

### 6.18 `CatalogItemGroups`, `CatalogItemGroup`, `ManufacturerLink`, `Solution`

**`CatalogItemGroups`** (`VERSION=1.00` only): `GROUPSORTORDER=Ascending`, `GROUPBYFIELDCOUNT=1`,
`GROUPBYFIELD1=Item Type`; **`CatalogItemGroup`** follows once per group: `GROUPNAME` (`Core-UnManaged`,
`Core-Managed`), `ITEMCOUNT`, `ITEM1 … ITEM<ITEMCOUNT>` (each a `UNIQUEID`, repeated for repeated items),
`GROUPEXPANDED=TRUE`. It lists the items by type: items from file libraries are in `Core-UnManaged`, Workspace items in
`Core-Managed`.

**`ManufacturerLink`** (`VERSION=6`): `MANUFACTURER`, `MPN`. A user-defined link for a component without part choices
(§8.4).

**`Solution`** is specified in §8.3.

---

## 7. Columns, views and grouping

### 7.1 Column lists

`VISIBLEORDER`, `BASEVIEW`, `FLATVIEW`, `CONSOLIDATEDVIEW` are `!`-lists of `<column name>=<width>`:

```
Line #=71!Comment=69!Description=99!Designator=97!Quantity=84!Manufacturer 1=119!Manufacturer Part Number 1=186!...
```

* The order is the display order, left to right. Only visible columns are listed; columns not listed are hidden.
* `<width>` is the column width in pixels (typically 45 to 300). A document created by Altium Designer and never
  displayed has all widths `100` in `VISIBLEORDER` and `-1` in every column of all three views of
  `VisibleOrderOptions2`, `BASEVIEW` included; `-1` therefore means *no width stored yet*, not hidden.
* In `FLATVIEW` and `CONSOLIDATEDVIEW` of saved documents the item columns typically have `-1` while the solution
  columns keep their width (`Line #=-1!Comment=-1!...!Manufacturer 1=119`); in other files the item columns of those
  views have real widths. NOTE: `-1` there probably means that the column has not been displayed in this view.
* In `VERSION=1.00` files `VISIBLEORDER` has the widths `100` or `200`…`500` (`ItemType=100!DesignItemId=200!...`).
* `VISIBLEORDER` holds the columns of the view that is shown when the file is saved: it changes from the Consolidated
  to the Base view widths when the view is switched, and gains `Fitted=` when *Show Not Fitted* is set. The first
  display of a view writes its widths into its `VisibleOrderOptions2` list (`BASEVIEW` gets real widths, with `-1` kept
  for columns not shown, e.g. `Manufacturer Lifecycle 1=-1`). The view mode itself is not stored (no key changes when
  only the mode is switched, apart from widths and the cleared sort, §6.3).

### 7.2 Column names

Column names:

| Group | Names |
|---|---|
| Item details | `Designator`, `Quantity`, `Description`, `Comment`, `Line #`, `Footprint`, `Value`, `LibRef`, `ItemType`, `DesignItemId`, `Library Name`, `Datasheet`, `Fitted` |
| Solutions (suffix ` 1`, ` 2`, … = rank of the solution / supplier; §8.1) | `Manufacturer 1`, `Manufacturer Part Number 1`, `Manufacturer Lifecycle 1`, `Supplier 1`, `Supplier Part Number 1`, `Supplier Unit Price 1`, `Supplier Subtotal 1` |
| Workspace | `Revision ID`, `Revision State`, `Revision Status` |
| Variants | `Quantity@<variant>`, `Price@<variant>` (§9.3) |
| Any schematic parameter | e.g. `Part Code`, `Tolerance`, `Mounting Type`, `Dielectric` |

A column is any component parameter name or one of the built-in columns above. The column names are untranslated
English identifiers regardless of the user interface language.

### 7.3 Aliases and custom columns

`COLUMNSALIASES` maps a column name to the header shown: `Comment=Name!Manufacturer Part Number 1=Manufacturer PartNo 1
!Supplier Part Number 1=Supplier PartNo 1!Supplier Unit Price 1=Actual Price 1`. The default alias `Comment=Name` is
written by every `VERSION` ≥ 2 file unless the user changed it.

`CUSTOMCOLUMNS` lists the **user-added** columns with their width (a custom column is an additional BOM column,
managed in ActiveBOM, that can contain any user-defined text). The **values** of a custom column are stored per item in
`CatalogItem.CUSTOMPARAMETERS` (`PCB Footprint=0402`), under a name listed in `CUSTOMCOLUMNS` of the same file.

### 7.4 Grouping

A BOM item is a group of components with equal grouping parameters (§6.9, §5.3). The Base view shows one row per
item; Flat view one row per component; Consolidated view merges variants. The document stores no row membership, only
the grouping rule (`CHECKGROUPCOMPPARAMS`, `DESIGNATORGROUPING`, `GROUPORDER`).

---

## 8. Part choices, solutions and supplier data

### 8.1 Model

Each BOM item has zero or more **solutions** (manufacturer parts), each with zero or more **suppliers**. A *Part
Choice* is a link from a Workspace component to a manufacturer part; for a component that has no part choices, the
**manufacturer link** parameters, a *supplier link* or a *manual solution* provide one. The BomDoc stores the choices
as `PartChoice` records, each of which is **one (manufacturer part, supplier) pair with the supplier's price breaks**;
one solution is therefore several consecutive `PartChoice` records with the same `MANUFACTURERPARTNO` and different
`SUPPLIER`. The count of solutions and suppliers shown is limited by `SOLUTIONSPERITEM` and `SUPPLIERSPERSOLUTION`
(§6.2); the file stores all that were cached.

When Altium Designer builds a BomDoc for components that have `Manufacturer` and `Manufacturer Part Number` parameters
but no manufacturer link configuration and no Workspace part choices, it writes **no** `PartChoice` record. The records
are fetched from the parts provider or created by the user.

### 8.2 `PartChoice`

The mandatory keys, in order:

| Key | Meaning | Values / notes |
|---|---|---|
| `PARTCHOICETYPE` | origin of the choice | `AUTO_PCL`, `AUTO_SCHLINKS`, `MANUAL`, `MANUAL_EXISTING` (Appendix A.3) |
| `SUPPLIERSOURCE` | the parts provider that supplied the data | a provider name (e.g. `Ciiva`) or a supplier name, or empty |
| `MANUFACTURER` | manufacturer name | |
| `MANUFACTURERPARTNO` | MPN; may be empty | |
| `SUPPLIER` | supplier name | |
| `SUPPLIERPARTNO` | supplier part number (SPN) | |
| `PROVIDERNAME`, `PROVIDERGUID` | the parts provider service and its GUID (`Ciiva`, `7A819525-F41E-4ADC-9CD0-9D9FA8B5FCE8`), empty, or a single space | |
| `DESCRIPTION` | the supplier's description of the part | |
| `RANK` | rank, see §8.5 | `0`, `1`, `2`, `3` |
| `AVAILABLEQUANTITY` | stock at the supplier | |
| `BESTUNITPRICE` | best unit price in `CURRENCY` for the pricing quantity; may be `NaN` | |
| `CURRENCY` | price currency (`EUR`, `USD`, `AUD`, or empty) | |
| `PRICECOUNT` | number *k* of price breaks that follow (0 to 15 or more) | |
| `P1`…`P<k>`, `Q1`…`Q<k>` | price `P<i>` valid from order quantity `Q<i>`; `Q` ascending, `Q1` usually `1` | |
| `L1`…`L<k>` | two-letter region code of price break *i* (`US`); written only by newer writers, after `Q<i>` | |

Optional keys, always in this relative order after `DESCRIPTION` … `PRICECOUNT`: `MANUFACTURERALIASES` (`¦`-separated
alternative manufacturer names, may be non-ASCII), `CIIVAID`, `ORIGINALCURRENCY` (`USD`), `SUPPLIERURL` (a product
link), `PRODUCTPHOTOURL`, `MANUFACTURERPACKAGING`, `SUPPLIERPACKAGING` (`Tape & Reel`, `Cut Tape`, `Digi-Reel`,
`Cut Strips`), `DATASHEETS` (`¦`-separated URLs), `LIFECYCLESTATUSID` (`Production`), `LIFECYCLESTATUS`
(`Volume Production`), `PINNED` (`True`), `PRIORITY` (`1`; probably the supplier priority of a pinned SPN),
`LASTUPDATEDAT` (§4.2), `LASTUPDATED` (text such as `Updated yesterday`, `Updated 6 days ago`: a **relative** text
frozen at the time of saving, not to be parsed). Many key sets occur because of these optional keys and the number of
price breaks. A reader reads a record as a map, never by position.

The lifecycle `LIFECYCLESTATUSID` / `LIFECYCLESTATUS` pair feeds the `Manufacturer Lifecycle` column (§7.2).

**Parts-provider keys and records of Altium Designer 26.** When Altium Designer 26 saves a document with the parts
provider on line, it refreshes the part choices and writes, in this order after `LIFECYCLESTATUS`: `LIFECYCLECOUNT`
(`1`), `LIFECYCLE0` (`<provider id>¦<state>`, e.g. `altium¦Volume Production`), `PARTSOURCETYPE` (`Ciiva`), then
`LASTUPDATEDAT`, `LASTUPDATED`, then `OFFERID` (a 24-character base64-like token, distinct in every record), then
`PRICECOUNT` and the price breaks. These four keys are optional. NOTE: `LIFECYCLE<i>` probably exists for each
i < `LIFECYCLECOUNT`. Two record types are added after `LineNumberingOptions` and before `Catalog`:

* `PartLifecycleProvider`: `ID` (`altium`), `NAME`, `VERIFIEDDESCRIPTION` (a free-text credit line).
* `PartLifecycle`, one per lifecycle state used: `PROVIDERID` (= the provider `ID`), `ID` and `DISPLAYNAME` (the state,
  e.g. `Volume Production`, `Not Recommended for New Design`, `Unknown`), `RISKLEVEL` (`NoRisk`, `Medium`, `Unknown`),
  `DESCRIPTION`, `SORTORDER` (`1`, `2`, `5`), `PROVIDERICONURL` (empty).

When Altium Designer 26 saves a `VERSION=2` file, it also adds the `VERSION` 6 records and keys missing from the old
file (`CheckOptions`, `ExternalCheckOptions`, `LineNumberingOptions`, `INCLUDECLOUDPARAMETERS`,
`INCLUDEDOCUMENTPARAMETERS`, `PARTSOURCES`, `CUSTOMPARAMETERS`) and drops `GeneralOptions` `INCLUDEPARTPARAMETERS`.

### 8.3 `Solution`

Written for a manufacturer part chosen by the user in a component for which no part choice record exists:
`MANUFACTURER`, `MANUFACTURERPARTNO`, `RANK`, optional `NOTUSED=True`. `RANK` is `5`, or `0` in a record with
`NOTUSED`. A `Solution` record for a manufacturer part that the item has no `PartChoice` for is **dropped** when Altium
Designer loads and re-saves the file (§5.4).

NOTE: A `Solution` is probably the user's override of a solution (rank, "Not Used"), while `PartChoice` holds the
supplier detail; `5` is probably the highest number of stars a user can give.

### 8.4 Manufacturer links

`ManufacturerLink` (`MANUFACTURER`, `MPN`) is the manufacturer link of a design component that is not a Workspace
component: a solution for a non-Workspace library component, added as a manufacturer name and part number. It has no
key that names its item; it **belongs to the `CatalogItem` directly before it** (of `ITEMTYPE=Automatic-NonVault`) and
comes before that item's `PartChoice` records. The part choices that follow it are of `PARTCHOICETYPE=AUTO_SCHLINKS`
and have `MANUFACTURERPARTNO` equal to the link's `MPN`, i.e. the supplier data found for the link. `ITEMTYPE` does
not mark such an item. Workspace items (`Automatic-Vault`) have `AUTO_PCL` choices and no link.

### 8.5 Ranks

`RANK` in `PartChoice`: `0` automatic / not ranked, `1`, `2`, `3` (default for choices from `AUTO_PCL` and the
automatic ranking); in `Solution` up to `5`.

NOTE: In the old implementation, a user rank of 1, 2 or 3 stars is converted to 3, 4 or 5. The scale is then probably
`0..5`, where `3` to `5` are the user's stars and `0` is unranked.

### 8.6 Manual items and custom rows

ActiveBOM also has custom rows, custom items and managed components added by hand (§9.2). How they are stored
(`ITEMTYPE` values or other records) is not specified (§12).

In Altium Designer 26 the toolbar menu *Add new* offers *Managed component…*, *Custom item*, *Custom row* and *Custom
column*. A *Custom row* appears as `Custom row 1` with quantity 0 and no designator; saving the document then fails with
an Altium Designer exception ("Object reference not set to an instance of an object.") and the file is **not** written.

---

## 9. Data sources, variants and the project

### 9.1 Data source priority

If the same parameter exists in several sources, the highest wins: BOM, PCB, Documents, Server, Database, Cloud,
Schematic, Manual. The file stores the *enabled sources* as `INCLUDE…PARAMETERS` (§6.2) and the parameters it used in
`COMPONENTPARAMETERS` (§6.15).

### 9.2 Item kinds

ActiveBOM distinguishes components of the design, **custom rows** (all fields user-defined, no supply chain),
**custom items** (additional items with supply chain), **managed components** (Workspace components added by hand)
and **alternative items** / groups of alternatives. Only `Automatic-NonVault` and `Automatic-Vault` items are
specified (§6.16, §8.6).

### 9.3 Variants

Variants are defined in the project (`[ProjectVariant<n>]` sections, `PRJPCB-FORMAT.md` §6.12), not in the BomDoc. A
BomDoc reflects them only in column names: for a variant *V* the columns `Quantity@<V>` and `Price@<V>` may be listed,
and then also appear in `COLUMNSALIASES` when the user renamed them (`Quantity@<V>`, `Price@<V>`;
the variant name is written as is, including spaces: `Quantity@Variant A`). The quantity for each variant is computed
at load time.

A project variant (a component not fitted, an alternate part, parameter variations) does not change the BomDoc: a
document saved after opening such a project is identical to the input apart from `FILENAME` and `TIME`. Showing the
Consolidated view and setting *Show Not Fitted* adds no `Quantity@<variant>` or `Price@<variant>` column (the grid
shows one row per component, with `Varied` in the `Fitted` column for the not-fitted one). How the `@<variant>` columns
are added is not specified (§12).

### 9.4 The project

The project lists the document in a `[Document<n>]` section with `DocumentPath=<name>.BomDoc` (`PRJPCB-FORMAT.md`
§6.3). The Projects panel puts it in the *Source Documents* folder; its document kind is `BOM` (§2.1). A project may
also carry a *virtual* ActiveBOM document `ActiveBOM.VirtualBOM` which is not a file (`PRJPCB-FORMAT.md` §1.4; `[Design]
IsVirtualBomDocumentRemoved`). When the project has a BomDoc, the BOM output generators (`BOM_PartType` in an output
job, `OUTJOB-FORMAT.md` §7.3.3; `BOM_PartType`, `BOM_ReportManufacturing`, … in the project's `[OutputGroup<n>]`,
`PRJPCB-FORMAT.md` §6.9) apply the layout settings defined in it. An output job names this document with the token
`[ActiveBOM Document]` (`OUTJOB-FORMAT.md` §8.2).

NOTE: A project lists at most one BomDoc.

---

## 10. Writer checklist

### 10.1 Minimum file

The following file (`VERSION=2`, no items) is the form to write for a project with an empty BOM configuration; Altium
Designer 26 writes the same set of records plus `ExternalCheckOptions` (and `VERSION=6`) and, for a project with
components, the items:

```
|RECORD=BOM|VERSION=2|FILENAME=<path>|KIND=ALTIUM_DESIGNER_LIVEBOM|DATE=<d>|TIME=<t>|CURRENCY=USD|PRODUCTIONQUANTITY=1|PERUNITTARGETPRICE=0|PERUNITACTUALPRICE=0
|RECORD=GeneralOptions|OPENEXPORTED=False|ADDTOPROJECT=False|FORCEFIT=False|NOTFITTED=False|TEMPLATEFILENAME=|BATCHMODE=0|SUPPLIERPRODQTY=0|SUPPLIERAUTOQTY=False|SUPPLIERUSECACHEDPRICING=False|SUPPLIERCURRENCY=|SOLUTIONSPERITEM=1|SUPPLIERSPERSOLUTION=1|DISPLAYTOTALROW=False|DISPLAYSUBTOTALSFORGROUPS=False|INCLUDEPCBPARAMETERS=False|INCLUDEDBPARAMETERS=False|INCLUDEVAULTPARAMETERS=False|INCLUDECLOUDPARAMETERS=False|INCLUDEDOCUMENTPARAMETERS=False|FILTEROUTRISKYSOLUTIONS=True|DESIGNATORGROUPING=No
|RECORD=SortOrderOptions|SORTORDER=
|RECORD=GroupOrderOptions|GROUPORDER=
|RECORD=VisibleOrderOptions|VISIBLEORDER=Line #=71!Comment=69!Description=99!Designator=97!Quantity=84
|RECORD=VisibleOrderOptions2|BASEVIEW=<as above>|FLATVIEW=<...>|CONSOLIDATEDVIEW=<...>
|RECORD=CustomColumns|CUSTOMCOLUMNS=
|RECORD=ColumnsAliases|COLUMNSALIASES=Comment=Name
|RECORD=FilterOptions|FILTER=
|RECORD=CheckGroupCompParamsOptions|CHECKGROUPCOMPPARAMS=Comment=0,Description=0,Value=0,Footprint=1
|RECORD=ManufacturerLinkOptions|MANUFACTURERLINKPARAMETERS=
|RECORD=FavoriteSuppliers|PARTSOURCES=|SUPPLIERS=|USESUPPLIERORDER=False
|RECORD=CheckOptions|CHECKLEVELS=
|RECORD=LineNumberingOptions|STARTVALUE=|INCREMENT=
|RECORD=Catalog|DBLINKFILEPATH=
```

Whether Altium Designer accepts exactly this file is not specified (§12). It accepts an empty file listed in the
project (§2.1) and a file it wrote itself, edited as in §5.4.

### 10.2 Rules

1. A writer MUST write the records in the order of §5.1 and the keys in the order of §6.
2. A writer SHOULD write ASCII where possible; other text MUST be in the ANSI code page without BOM or in UTF-8 with
   the BOM, never UTF-8 without BOM (§2.2). It MUST write one line end (`CRLF` recommended) after every record,
   including the last.
3. A writer MUST NOT put `|` in a value (Altium Designer does in free text, §3.1; replace it with `¦`), and SHOULD
   replace line ends in values only if the consumer needs it (§2.4).
4. A writer MUST write the `CatalogItem` of a component with the `UNIQUEID` and `SELECTEDPARAMETERSHASH` that Altium
   Designer would compute (§5.3), otherwise the stored part choices will not be matched; the rule is in §6.15.
5. A writer SHOULD NOT invent supplier data: `PartChoice` is a cache that Altium Designer refreshes from its parts
   provider.
6. A writer that edits an existing file MUST preserve unknown records and keys.

## 11. Reader checklist

1. With a BOM (`EF BB BF`) read UTF-8 and strip the BOM; without one, read UTF-8 when valid, otherwise the ANSI code page
   (cp1252) (§2.2, `PRJPCB-FORMAT.md` §2.2); accept `LF` and `CRLF`.
2. Split records at a line end followed by `|RECORD=` (§3.1); never at every line end (§2.4).
3. Split fields at `|`; each field at the first `=`; join a field without `=` to the value before it (§3.1).
4. Treat the record sequence as a list: attach `ManufacturerLink`, `PartChoice` and `Solution` to the preceding
   `CatalogItem`.
5. Do not expect designators, quantities or component counts; they are not stored (§5.2).
6. Ignore unknown record types and keys; accept missing optional keys; do not depend on key order.
7. Accept `VERSION` values other than those of §1.4.
8. Treat `DATE`, `TIME` and `LASTUPDATED` as text; `FILENAME` as informational.
9. Treat `NaN` and empty strings as valid numbers/values for prices.

---

## 12. Unresolved aspects

The following aspects are not determined by this specification.

| Topic | What is undetermined | Section |
|---|---|---|
| Variant columns | How the `Quantity@<variant>` and `Price@<variant>` columns are added to a document. | §9.3 |
| Minimum file | Whether Altium Designer accepts the minimal file of §10.1 as it is. | §10.1 |
| Item kinds | How custom rows, custom items, managed components added by hand, and alternative items / alternative groups are stored (`ITEMTYPE` values, extra records). | §8.6, §9.2 |
| BOM Sets | How a BOM Set (a named column configuration of the *Properties* panel) is stored; no known record type holds a list of names. | – |
| `GROUPORDER` | The meaning of a non-empty value such as `Comment=True`. | §6.3 |
| Export options | The values and meaning of `BATCHMODE`, `FORCEFIT`, `SUPPLIERAUTOQTY` and the other export options in a BomDoc. | §6.2 |
| `FILTER` | The encoding of a non-empty filter (`TFilterWrapper` stream with criteria). | §6.7 |
| Item hash | Whether Altium Designer requires a stored `SELECTEDPARAMETERSHASH` to match (it re-derives the items on every change). | §6.15 |
| `STATUS`, `CheckOptions` | `STATUS` values other than those of Appendix A.4, and `CHECKLEVELS` entries other than `Component_has_been_deleted`. | §6.11, §6.16 |
| Reconciliation | How a BomDoc that does not match the compiled project (components added or removed since) is reconciled on opening. | §5.2 |
| `PERUNITACTUALPRICE` | How the value is computed. | §6.1 |
| Old-format values | The decoding of the numeric values of `COMPONENTPARAMETERS` in `VERSION=1.00` files. | §6.15 |
| `PartChoiceGroups` | The meaning of `GROUPBYFIELDCOUNT` and `GROUPSORTORDER`. | §6.17 |

---

## Appendix A. Enumerations

### A.1 `KIND`

`ALTIUM_DESIGNER_LIVEBOM`.

### A.2 `ITEMTYPE`

`Automatic-NonVault`, `Automatic-Vault`. Other values may exist for the item kinds of §9.2.

### A.3 `PARTCHOICETYPE`

| Value | Meaning |
|---|---|
| `AUTO_PCL` | probably: from the component's part choice list in the Workspace |
| `AUTO_SCHLINKS` | derived from the schematic parameters (manufacturer / supplier link fields, §8.4) |
| `MANUAL` | probably: added by the user |
| `MANUAL_EXISTING` | probably: added by the user for a part found by search |

### A.4 `STATUS`

`Unknown`, `Ambiguous component`, `Out of Date`. `Ambiguous component` is written for an item whose components differ
in parameters that are not used for grouping (for example components with different `Value` merged into one item after
`Value` and `Description` were removed from the grouping, §6.9); the value returns to `Unknown` when they are split
again. NOTE: `Out of Date` probably marks an item whose Workspace component has a newer revision.

### A.5 Lifecycle (`LIFECYCLESTATUSID` / `LIFECYCLESTATUS`)

`Production` / `Volume Production`. Other lifecycle states exist; the states of the parts provider are listed in the
`PartLifecycle` records (§8.2).

### A.6 Sort direction

`Up` (ascending, first header click), `Down` (descending, second click) (§6.3).

### A.7 `DESIGNATORGROUPING`

`No`, `Dash`, `Dots`, `Dash2` (§6.2).

## Appendix B. Glossary

* **ActiveBOM**: Altium's BOM management editor; its document is the BomDoc.
* **BOM item**: a row of the Base view: all components with the same grouping parameters (§5.3).
* **Solution**: a manufacturer part for a BOM item, with its suppliers; stored as `PartChoice` records (§8).
* **SPN / MPN**: supplier part number / manufacturer part number.
* **Part choice**: a link from a design component to a manufacturer part, stored in a Workspace component.
* **Catalog item**: the record of one BOM item (`CatalogItem`).
* **Workspace / Vault / Server**: Altium's managed component store (`Automatic-Vault`).

## Licence

MIT License

Copyright (c) 2026 the BOMDOC-FORMAT contributors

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
