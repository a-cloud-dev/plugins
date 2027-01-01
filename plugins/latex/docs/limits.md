# Known limits

## Typesetting

- pdfLaTeX, XeLaTeX and LaTeX with DVI run on the device of the reader. LuaLaTeX, Chinese, Japanese and Korean and older years of TeX Live are not included.
- Some font families such as EB Garamond, Lato and Roboto are missing. XeLaTeX uses a font whose file lies in the project.
- Commands of the system (`\write18`, `minted` with Pygments) do not run. Files outside the project cannot be read.
- A run that somebody starts ends after 15 minutes, one that starts by itself while writing after 2.

## A project

| What | At most |
| --- | --- |
| files and folders | 2,000 |
| texts | 800, one up to 2 MB, all together 6 MB |
| any other file | 64 MB |
| unpacked zip file | 512 MB; a large one is unpacked in the browser, and until then it lies in the project as a file. That starts by itself in the first ten minutes, later with "Unpack here" |

## Word and Markdown

- Pictures in the formats EMF and WMF are left out and named.
- Numbers typed by hand before a heading stay as words.
- Tracked changes of Word are taken as accepted, comments are left out.

## Repositories

- One branch for each project. No submodules, no symbolic links, no hidden folders such as `.github`; files of Git LFS stay there and are named. Only the `.gitattributes` at the top of the repository is read for that; below it, a file already kept in LFS is still known by its content.
- GitLab: up to 2,000 files and folders. GitHub: as long as GitHub hands out the whole list at once. More is refused when connecting.
- What does not fit into one step comes in several. A file above 64 MB is left out and named, the rest comes.
- Sending: 20 files or 5 MB in one commit, then the next. One file up to 10 MB on GitHub and 6 MB on GitLab, Gitea and Forgejo; a larger one is named and the rest goes out.
- A comparison shows the first 9,000 characters around a change. In a long line it begins shortly before the change.

## Zotero

- Up to 1,500 sources for each list. A longer library is fetched as one of its collections.
- What Zotero does not give out as a source, such as a loose note or a file without details, is missing in `zotero.bib`. How many they are is said, with the names of the first five.
- A group that the key may not read is not in the list.
- Changes in `zotero.bib` are not sent back.

## What leaves the cloud

Only what an administrator switches on: a DOI to doi.org and its registers, files to the repositories that somebody connects, a key and the name of a list to api.zotero.org.
