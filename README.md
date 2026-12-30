# ALT-View

ALT-View is a stand-alone, read-only viewer for Altium Designer schematic documents (`.SchDoc`) and schematic
libraries (`.SchLib`), written in Rust. It is for inspection only: it opens, draws, searches, exports
and prints sheets and symbols, but it cannot edit them.

This project is unofficial. It is not produced, endorsed or reviewed by Altium. Altium, Altium
Designer and Protel are trademarks of Altium LLC and its affiliates, used here only to identify the
file format.

## Clean-room reverse engineering

This project is based on **clean-room reverse engineering**. The schematic file format is documented in
[SCHDOC-FORMAT.md](SCHDOC-FORMAT.md), and the viewer is built from that specification alone
(Version 2.6).

**Origin of the information.** The specifications are based on publicly available information and on
analysis of files saved by Altium Designer. No Altium program code was decompiled or examined.

**Information obtained through decompilation, disassembly or any other analysis of Altium's
program code is not accepted in this project, even indirectly** (for example knowledge taken from
another project, document or person that relied on it). Contributions that use such information
will be rejected. See [CONTRIBUTING.md](CONTRIBUTING.md).

## File format specifications

The project also publishes unofficial specifications of the other Altium Designer file types. The viewer
uses only SCHDOC-FORMAT.md; the others are reference documents for those file types.

| Specification | File type | Version |
|---|---|---|
| [SCHDOC-FORMAT.md](SCHDOC-FORMAT.md) | `.SchDoc` schematic sheet | 2.6 |
| [SCHLIB-FORMAT.md](SCHLIB-FORMAT.md) | `.SchLib` schematic library | 0.7 |
| [HARNESS-FORMAT.md](HARNESS-FORMAT.md) | `.Harness` signal harness definitions | 0.6 |
| [PCBDOC-FORMAT.md](PCBDOC-FORMAT.md) | `.PcbDoc` PCB document | 0.15 |
| [PCBLIB-FORMAT.md](PCBLIB-FORMAT.md) | `.PcbLib` PCB footprint library | 0.8 |
| [PCBDWF-FORMAT.md](PCBDWF-FORMAT.md) | `.PCBDwf` PCB drawing | 0.6 |
| [STACKUP-FORMAT.md](STACKUP-FORMAT.md) | `.Stackup` layer stack | 0.8 |
| [RUL-FORMAT.md](RUL-FORMAT.md) | `.RUL` design rules | 0.7 |
| [CAM-FORMAT.md](CAM-FORMAT.md) | `.Cam` CAMtastic document | 0.7 |
| [PRJPCB-FORMAT.md](PRJPCB-FORMAT.md) | `.PrjPcb` PCB project | 0.10 |
| [PRJGRP-FORMAT.md](PRJGRP-FORMAT.md) | `.PrjGrp` / `.DsnWrk` project group | 0.5 |
| [OUTJOB-FORMAT.md](OUTJOB-FORMAT.md) | `.OutJob` output job | 0.7 |
| [BOMDOC-FORMAT.md](BOMDOC-FORMAT.md) | `.BomDoc` ActiveBOM document | 0.8 |
| [INTLIB-FORMAT.md](INTLIB-FORMAT.md) | `.IntLib` integrated library | 0.8 |
| [LIBPKG-FORMAT.md](LIBPKG-FORMAT.md) | `.LibPkg` integrated library package | 0.7 |

## Screenshots

![A whole power-supply sheet fitted to the window, with a charger IC selected and its parameters shown in the Properties panel](docs/images/overview.png)

*A whole sheet fitted to the window: frame, reference zones, title block, logo image, notes and
directives. The selected charger IC shows its library data and all its parameters.*

![The BB_SYS net highlighted across boost and buck regulators; everything else is dimmed](docs/images/net-highlight.png)

*Net highlighting: the `BB_SYS` net, picked in the Navigator, stays bright while the rest of the
sheet is dimmed. The net is built from wires, labels, power ports and pins, with junctions placed
where Altium places them.*

![A 68-pin USB 3.0 host controller with differential-pair parameter sets on its wires](docs/images/component.png)

*A 68-pin USB host controller with overbarred pin names, pin electrical-type marks,
differential-pair directives and no-ERC markers. The Navigator lists the sheet's components and
nets with their pin counts.*

![A wiring-harness sheet with sheet symbols, sheet entries, ports, notes and a signal harness](docs/images/harness.png)

*A vehicle wiring sheet built from sheet symbols, sheet entries, ports, power ports, notes and a
signal harness. With nothing selected, the Properties panel shows the document options: format
era, sheet size, units, grids, template and junction statistics.*

The sheets shown are from open-source hardware projects, used under their licences (see
[Screenshot credits](#screenshot-credits)).

## Features

**Files**

* Binary and ASCII `.SchDoc` sheets and `.SchLib` libraries, from every file-format era the
  specification covers, opened side by side in tabs (drop them on the window or use `Ctrl+O`).
* Anything the reader cannot interpret is listed as a warning in the Properties panel instead of
  stopping the file from opening.

**Drawing**

* Sheet frame, reference zones and the Standard and ANSI title blocks, in every standard and
  custom sheet size and orientation; sheet templates stored in the file.
* Components with multi-part units, alternate display modes, mirrored and rotated placement,
  pin names with overbars, pin numbers, electrical-type and IEEE symbols, hidden pins and
  designator, comment and parameter text.
* Wires, buses, bus entries, net labels, power ports (all styles), ports, off-sheet connectors,
  sheet symbols with sheet entries, harness connectors and signal harnesses.
* Directives: parameter sets (drawn and inspected as in Altium), no-ERC markers, differential
  pairs, compile masks and blankets.
* Graphics: lines, polylines, polygons, arcs, ellipses, rectangles, rounded rectangles, Béziers,
  text frames, notes (collapsed or open), embedded images and hyperlinks.
* Special strings such as `=Title` and `=CurrentDate`, resolved from the sheet's parameters.
* The fonts, colours, line widths and fill settings stored in the file.

**Inspection**

* Navigation like Altium's: wheel scroll, `Ctrl` + wheel zoom, right-drag pan, `V,F` /
  `Ctrl+PgDn` fit all, `PgUp` / `PgDn` zoom, `Ctrl+Shift+G` grid.
* Navigator: the sheet's components, nets (with pin counts) and ports, with a filter. Click one to
  jump to it.
* Properties: the document options, or the selected object's properties, its parameters and its
  raw record fields.
* Find (`Ctrl+F`, `Enter` for the next hit) by the text of designators, net labels, ports, pins
  and text objects; each hit is selected and zoomed to.
* SCH Library panel: browse a library's components, their parts and display modes.

**Connectivity** (single sheet)

* Nets built from wires, buses, labels, power ports, ports, sheet entries and pins within the
  connection tolerance, and named by the specification's net-naming rules.
* Net highlighting from the Navigator or a parameter set.
* Automatic junctions regenerated by the specification's junction rule. On a test set of more
  than 700 real-world sheets they match the junctions Altium stored, all 8,298 of them.

**Output**

* Export to PDF: vector graphics with searchable text, one page per open sheet (or the chosen
  library component).
* Printing (Windows), of one document or all open documents.
* Headless use: PDF export and PNG screenshots from the command line, without opening a window.

## Download

A Windows x64 build is attached to each [release](https://github.com/kipman725/ALT-View/releases).
It is a single executable with no installer.

## Building

Requires a Rust toolchain with edition 2024 support (Rust 1.85 or later).

```
cargo build --release
```

The executable is `target/release/ALT-View` (`ALT-View.exe` on Windows). Printing uses the Windows
printing API; the other features are platform independent.

## Usage

```
ALT-View [FILE ...]
ALT-View --pdf OUT.pdf FILE ... [--comp N] [--part N]
ALT-View FILE --screenshot OUT.png [--size WxH] [--view X,Y,ZOOM] [--select TEXT] [--highlight NET]
```

With no arguments it opens an empty window; drop files on it or use `Ctrl+O`. `--pdf` exports the
given files to one PDF without opening a window (`--comp` / `--part` select a library component).
`--screenshot` renders the window at the given size to a PNG and exits: `--view` centres the
view on a sheet point (in sheet units) at a zoom, `--select` selects the first object whose text
starts with TEXT, and `--highlight` highlights a net by name. The screenshots above were made this
way.

## Contributing

Issues and pull requests are welcome. Every change is reviewed and merged by the maintainer. Read
[CONTRIBUTING.md](CONTRIBUTING.md) first, in particular the rules on the origin of information.

## Screenshot credits

The schematics in the screenshots are taken from these open-source hardware repositories, unchanged
and only displayed by ALT-View. They remain under their own licences and are not covered by this
project's licence.

* `overview.png`, `net-highlight.png` and `component.png`: sheets from
  [luxonis/oak-hardware](https://github.com/luxonis/oak-hardware) (DM3370 RAE power sheet,
  DM2097 OAK-D-CM4-POE USB hub sheet). MIT licence, Copyright (c) 2020 luxonis.
* `harness.png`: the ECU sheet of the Q23 wiring harness from
  [qfsae/pcb](https://github.com/qfsae/pcb). MIT licence, Copyright (c) 2020 Queen's Formula.

## Licence

MIT, see [LICENSE](LICENSE). Each specification (`*-FORMAT.md`) carries its own MIT licence text.
