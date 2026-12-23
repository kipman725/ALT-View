# Contributing

Thank you for helping. Anyone may open issues and pull requests; the maintainer reviews every pull
request and is the only person who merges.

## Origin of information (required)

This is a clean-room project. The viewer is built only from [SCHDOC-FORMAT.md](SCHDOC-FORMAT.md),
and the specification is based on publicly available information and on analysis of schematic
files saved by Altium Designer.

* **Not accepted:** information obtained through decompilation, disassembly, debugging or any other
  analysis of Altium's program code, **even indirectly** (for example from another project,
  document, forum post or person that relied on such analysis). Do not contribute code or text
  that you have derived from such sources, and do not contribute if you have studied them for
  this file format.
* **Accepted:** publicly available documentation, and observations of files that Altium Designer
  writes, reads or displays (for example saving a sheet and comparing the bytes, or comparing the
  viewer's drawing with Altium Designer's on-screen or PDF output).
* Do not commit Altium's program files, libraries or third-party schematic files you have no right
  to share. Test files you contribute must be your own work.

By opening a pull request you confirm that your contribution follows these rules and that you may
license it under the MIT licence of this project.

## Changes to the viewer

* Behaviour of the reader must follow SCHDOC-FORMAT.md. If the specification is wrong or
  incomplete, change the specification in the same pull request and describe the evidence (which
  files, what was observed).
* Cite specification sections (`§8.3`) in code comments, not test files or other sources.
* Build with `cargo build --release` and check that it builds without warnings.
