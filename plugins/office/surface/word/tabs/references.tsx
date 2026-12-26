import { AlignLeft, ArrowDownToLine, BookMarked, BookOpen, Captions, FileText, Hash, Library, ListTree, Quote, RefreshCw, SquareAsterisk, Tags } from 'lucide-react'
import type { Words } from '../../core/words.ts'
import { button, menu, type Tab } from '../../ui/ribbon.ts'

const STYLES = ['APA', 'Chicago', 'Harvard (Anglia)', 'IEEE', 'ISO 690 (author-date)', 'ISO 690 (numerical)', 'MLA', 'Turabian']
const LEVELS: readonly (readonly [number, Words])[] = [
  [0, ['Not in the contents', 'Nicht im Inhaltsverzeichnis']],
  [1, ['Level 1', 'Ebene 1']],
  [2, ['Level 2', 'Ebene 2']],
  [3, ['Level 3', 'Ebene 3']],
]
const LISTS: readonly (readonly [string, Words])[] = [
  ['Figure', ['List of figures', 'Abbildungsverzeichnis']],
  ['Table', ['List of tables', 'Tabellenverzeichnis']],
  ['Equation', ['List of equations', 'Formelverzeichnis']],
]

export const references = (): Tab => ({
  key: 'references',
  words: ['References', 'Referenzen'],
  groups: [
    {
      key: 'toc',
      words: ['Table of contents', 'Inhaltsverzeichnis'],
      icon: ListTree,
      blocks: [
        {
          big: menu('', ['Contents', 'Inhaltsverzeichnis'], ListTree, [
            { id: 'references.toc', params: { levels: 3, title: 'Inhalt' }, words: ['With title “Inhalt”', 'Mit Titel „Inhalt“'] },
            { id: 'references.toc', params: { levels: 3, title: 'Contents' }, words: ['With title “Contents”', 'Mit Titel „Contents“'] },
            { id: 'references.toc', params: { levels: 3, title: '' }, words: ['Without a title', 'Ohne Titel'] },
            { line: true },
            { id: 'ui.toc', words: ['Own contents…', 'Eigenes Inhaltsverzeichnis …'] },
            { id: 'references.removeToc', words: ['Remove contents', 'Inhaltsverzeichnis entfernen'] },
          ]),
        },
        {
          stack: [
            menu('', ['Add text', 'Text hinzufügen'], AlignLeft, LEVELS.map(([level, words]) => ({ id: 'references.addText', params: { level }, words }))),
            button('references.updateToc', ['Update contents', 'Verzeichnis aktualisieren'], RefreshCw),
          ],
        },
      ],
    },
    {
      key: 'notes',
      words: ['Footnotes', 'Fußnoten'],
      icon: SquareAsterisk,
      dialog: { id: 'ui.notes', words: ['More footnote settings', 'Weitere Einstellungen zu Fußnoten'] },
      blocks: [
        { big: button('references.footnote', ['Footnote', 'Fußnote einfügen'], SquareAsterisk) },
        { stack: [button('references.endnote', ['Endnote', 'Endnote einfügen'], ArrowDownToLine), button('references.nextFootnote', ['Next footnote', 'Nächste Fußnote'], Hash)] },
      ],
    },
    {
      key: 'citations',
      words: ['Citations & bibliography', 'Zitate und Literaturverzeichnis'],
      icon: Quote,
      blocks: [
        { big: button('ui.citation', ['Citation', 'Zitat einfügen'], Quote) },
        {
          stack: [
            menu('', ['Style', 'Formatvorlage'], BookOpen, STYLES.map((style) => ({ id: 'references.citationStyle', params: { style }, words: [style, style] as const }))),
            menu('', ['Bibliography', 'Literaturverzeichnis'], Library, [
              { id: 'references.bibliography', params: { title: 'Literaturverzeichnis' }, words: ['With title “Literaturverzeichnis”', 'Mit Titel „Literaturverzeichnis“'] },
              { id: 'references.bibliography', params: { title: 'Bibliography' }, words: ['With title “Bibliography”', 'Mit Titel „Bibliography“'] },
            ]),
          ],
        },
      ],
    },
    {
      key: 'captions',
      words: ['Captions', 'Beschriftungen'],
      icon: Captions,
      blocks: [
        { big: button('ui.caption', ['Caption', 'Beschriftung einfügen'], Captions) },
        {
          stack: [
            menu('', ['List of figures', 'Abbildungsverzeichnis'], FileText, LISTS.map(([label, words]) => ({ id: 'references.tableOfFigures', params: { label }, words }))),
            button('references.updateFigures', ['Update list', 'Verzeichnis aktualisieren'], RefreshCw),
            button('ui.crossReference', ['Cross-reference', 'Querverweis'], BookMarked),
          ],
        },
      ],
    },
    {
      key: 'index',
      words: ['Index', 'Index'],
      icon: Tags,
      blocks: [{ stack: [button('ui.indexEntry', ['Mark entry', 'Eintrag festlegen'], Tags), button('references.index', ['Insert index', 'Index einfügen'], Library), button('references.updateIndex', ['Update index', 'Index aktualisieren'], RefreshCw)] }],
    },
  ],
})
