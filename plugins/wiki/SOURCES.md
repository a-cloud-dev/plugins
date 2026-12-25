# Where the data comes from that the wiki ships

The licence texts of the crates and npm packages are collected when the app is packed. This page names what is data.

## Made for the wiki, under the licence of this repository

| What | Where |
| --- | --- |
| 24 templates, each in English and German | `src/templates/` |
| Logo | `assets/icon.svg` |
| Pictures for the store, taken of the wiki with invented people and pages | `assets/*.webp` |
| Covers of pages, drawn by code | `src/covers.rs` |
| Six reactions, characters without a picture | `src/social.rs` |

There are no word lists, fonts, sounds, holidays or foreign icons. The icons in the page are those of `@a-cloud/ui`.

## Foreign data inside a crate

`pdf-extract` 0.8.2 (MIT) reads the words of PDF files for the search. It carries tables that others made, and names no licence for them. They are compiled into the module of the wiki.

| Table | Made from, as the crate says | Licence |
| --- | --- | --- |
| `core_fonts.rs`, widths of the letters of 14 fonts | the AFM files of the Adobe core fonts | not named in the crate; [APAFML](https://spdx.org/licenses/APAFML.html), free to use and change if its notice comes along |
| `glyphnames.rs`, names of characters | Adobe Glyph List 2.0 | not named in the crate; the old list had [Adobe-Glyph](https://spdx.org/licenses/Adobe-Glyph), which forbids changes, today's is Apache-2.0 or BSD-3-Clause as [Debian](https://metadata.ftp-master.debian.org/changelogs/main/l/lcdf-typetools/stable_changelog) and [Qt](https://doc.qt.io/qt-6/qtgui-attribution-aglfn.html) say; **open** |
| the same | `texglyphlist.txt` of lcdf-typetools | not named in the crate; the tools are [GPL-2 or later](https://metadata.ftp-master.debian.org/changelogs/main/l/lcdf-typetools/stable_copyright), for this file Debian's hints say [unknown](https://sources.debian.org/src/lcdf-typetools/2.110-1/debian/copyright_hints); **open** |
| the same | `glyphlist-extended.txt` of htfgen, which starts from the list of lcdf-typetools 2.33 | not named in the crate; **open** |
| the same | `additional.txt` of Apache PDFBox | not named in the crate |

## Crates without a licence text in their package

`pdf-extract` 0.8.2, `adobe-cmap-parser` 0.4.1 and `type1-encoding-parser` 0.1.1, all three by Jeff Muizelaar. Their `Cargo.toml` says MIT, a text is not with them.
