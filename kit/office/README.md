# Engines of the office suite

Thin wrappers that make the engines of `github.com/storytold` run in a worker of the browser. The commits are fixed in `Cargo.toml`.

| Folder | What |
| --- | --- |
| `word/`, `grid/`, `deck/` | one WebAssembly module each |
| `bridge/` | what they share: parameters and answers, commands that need a computer are refused, limits for files and pictures |
| `german/` | makes the German word list from sources with a free licence: `python3 build.py <folder with the packages> <target>`; the check itself is `bridge/src/spell`, for all three engines |
| `lists/` | packs the lists of the other languages: `node pack.mjs <node_modules with the packages dictionary-*> <target>`; which language takes which list stands in `bridge/src/spell/foreign.rs` |
| `worker/` | the worker that loads a module and takes orders; `rest.ts` brings the second part of the module |
| `split/` | which part of a module is needed at the start: `profile.mjs` opens every template and sample, writes, undoes, saves and shares, and what runs meanwhile goes into the first part |
| `build.sh` | builds modules into `plugins/office/surface/assets`; `QUICK=1` leaves out the last optimising |
| `licences.py` | collects the licence texts of everything linked; `licences/` holds those that are missing in their packages and those of the fonts |

## Safety and licences

`cargo deny check` on 2026-12-23: advisories, bans, licences and sources ok, nothing ignored. 279 packages in the module for documents, all under permissive licences or MPL-2.0; the texts lie in `plugins/office/surface/assets/licences.txt`.
