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

## Made by others

| What | Where | Source | Licence |
| --- | --- | --- | --- |
| Adobe Glyph List 2.0, names of characters, for the words in PDF files | `src/portable/glyphlist.txt`, unchanged, compiled in with its head | [adobe-type-tools/agl-aglfn](https://github.com/adobe-type-tools/agl-aglfn), `glyphlist.txt`, fetched on 2026-12-25 | BSD-3-Clause, Copyright 2002-2019 Adobe; the whole text is the head of the file |

The tables in `src/portable/encodings.rs` (standard encoding, Greek letters of the symbol font) are written by hand after the PDF standard. Windows and Macintosh characters come from the crate `encoding_rs`. `pdf-extract` and its tables of unclear licence are gone since 0.3.2.
