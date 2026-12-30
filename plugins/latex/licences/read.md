# Packages whose licence was read by hand

The catalogue of CTAN says "other free", "collection" or "stated in its files" for
147 packages. Their files were read one by one. In addition, the whole text of every
package in the app was searched for words that forbid selling or changing.

## Left out: no licence is stated

| Package or file | What was found |
|---|---|
| annotate, cv4tw, kixfont | nothing |
| ltxmisc: abstbook, concrete, flashcard, mitpress | nothing |
| ltxmisc: linsys | only the word "Copyleft" |
| fragments: removefr | nothing |
| psfrag, and psfragx, which needs it | "All rights reserved" and a rule for changes, but no word that it may be passed on |
| hyphenation for Romanian | "None" |
| hyphenation for Mongolian in the LMC encoding | "NONE" |
| pb-diagram: lamsarrow | "ALL RIGHTS RESERVED"; pb-lams needs it and is out too |

Some packages for chemistry load `psfrag`. The app answers with a file of its own,
`engine/shelves/own/psfrag.sty`, that accepts the commands. PSfrag works only in
PostScript, which this app does not make.

## Left out: the files forbid what the catalogue allows

| Package or file | Catalogue | What the files say |
|---|---|---|
| begingreek | LPPL 1.3c | not for money |
| imac | GPL | not for money |
| nonfloat | public domain | not for money |
| permute | LPPL | not for money |
| trfsigns | GPL | not for money |
| ltxmisc: vrbexin | other free | not for money |
| struktex | LPPL | "NO PERMISSION to modify" |

## Kept: terms of their own

| Terms | Packages |
|---|---|
| Copy unchanged, or rename when changed | dotseqn, sphack, zed-csp, wsuipa, doublestroke (only the names of Knuth are reserved), localloc, and the BibTeX styles aaai-named, chicago, chicagoa, dk-bib, finbib, germbib, jbact, jmb, mslapa, nar, plainyr, pnas2009 |
| Free to use, change and pass on, in words of the author; most ask to keep the notice | bbm, bbold-type1, breakcites, calligra, calligra-type1, cherokee, dancers, eqname, figflow, ocr-b, courseoutline, coursepaper, texlive.infra, abstyles, rsfs, eurosym, ecv, swrule, docbytex, cases, cite, framed, fwlw, magaz, oubraces, shapepar, tabls, threeparttable, ulem, version |
| Pass on only with all files and the documentation | ec, elvish, midnight, multibib |
| Terms of the maker of the font | charter (Bitstream), utopia (Adobe), bera (Bitstream Vera) |

`ec`, `elvish`, `midnight` and `multibib` lie whole in the archive of the sources
beside the release. The app itself holds only the files typesetting needs.

## Kept: a known licence, stated in the files

| Licence | Packages |
|---|---|
| LPPL | bera (macros), blacklettert1, circularglyphs, colorprofiles, fancynum, fbithesis, fundus-calligra, ifsym, makegobbler, menu, mkgrkindex, mpfonts, preprint, achemso, fltpoint, kastrup, plweb, productbox |
| GPL 2 or later | clock (2 only), pb-diagram without the files named above |
| AGPL 3 | autotype, diabetes-logbook |
| MIT, BSD | bxeepic, mdputu, nestquot, epstopdf, pythonhighlight |
| Apache 2 | glyphlist |
| MPL 2 | extractbb |
| CeCILL-B | getoptk |
| CC BY 3, CC BY-SA 3, CC BY-SA 4 | harvmac; tucv; font-change-xetex and beamertheme-metropolis |
| WTFPL | awesomebox |
| LPPL or WTFPL | tikz-dimline |
| Terms of Lua (MIT) | luaxml |
| Unicode | unicode-data |
| Public domain | dvips, cyrillic-bin, latexconfig, xetexconfig |
| One for each language: MIT, LPPL, GPL, LGPL, MPL, BSD, Unlicense, public domain, or free copying in words of the author | hyphenation patterns |

`preprint` states LPPL in its header and in its README. Its file `authblk.sty` also
repeats an older note, "non-profit purposes". It stays: the README, written by the holder of the
copyright, puts "these packages" under LPPL as a whole, the header of the file itself does the same, and
Debian carries it in `texlive-latex-extra` of its free section.

`tikz-kalender` says CC BY-SA without a version; the catalogue of CTAN names 1.0, so that text is here.
`facture` names CC BY-SA 2.0 in its French form.

## Words that are not the licence

amnestyreport, beautynote, emisa, ekaia, philosophersimprint, suftesi, acmart,
retosmatematicos and computational-complexity hold sentences about non-commercial
use. These are texts the package prints into the document of its user.
