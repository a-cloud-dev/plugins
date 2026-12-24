import type { Words } from '../../core/words.ts'
import { send, type Make } from './send.ts'

const toc: Make = (model) => ({
  words: ['Table of contents', 'Inhaltsverzeichnis'],
  start: { title: '', levels: 3, pageNumbers: true, rightAlign: true, hyperlinks: true, tabLeader: 'dot' },
  fields: [
    { key: 'title', words: ['Title', 'Titel'], type: 'text' },
    { key: 'levels', words: ['Levels', 'Ebenen'], type: 'number', unit: 'plain', least: 1, most: 9 },
    { key: 'tabLeader', words: ['Leader', 'Füllzeichen'], type: 'choice', options: [['dot', ['Dots', 'Punkte']], ['hyphen', ['Hyphens', 'Striche']], ['underscore', ['Line', 'Linie']], ['none', ['None', 'Ohne']]] },
    { key: 'pageNumbers', words: ['Show page numbers', 'Seitenzahlen anzeigen'], type: 'check' },
    { key: 'rightAlign', words: ['Align page numbers right', 'Seitenzahlen rechtsbündig'], type: 'check' },
    { key: 'hyperlinks', words: ['Entries are links', 'Einträge sind Links'], type: 'check' },
  ],
  done: (values) => send(model, 'references.toc', { ...values, levels: Math.round(Number(values.levels)) }),
})

const LABELS: readonly (readonly [string, Words])[] = [
  ['Abbildung', ['Abbildung', 'Abbildung']],
  ['Tabelle', ['Tabelle', 'Tabelle']],
  ['Formel', ['Formel', 'Formel']],
  ['Figure', ['Figure', 'Figure']],
  ['Table', ['Table', 'Table']],
  ['Equation', ['Equation', 'Equation']],
]

const caption: Make = (model) => ({
  words: ['Caption', 'Beschriftung'],
  submit: ['Insert', 'Einfügen'],
  start: { label: document.documentElement.lang.startsWith('de') ? 'Abbildung' : 'Figure', text: '', position: 'below' },
  fields: [
    { key: 'label', words: ['Label', 'Bezeichnung'], type: 'choice', options: LABELS },
    { key: 'position', words: ['Position', 'Position'], type: 'choice', options: [['below', ['Below', 'Darunter']], ['above', ['Above', 'Darüber']]] },
    { key: 'text', words: ['Text', 'Text'], type: 'text' },
  ],
  done: (values) => send(model, 'references.caption', values),
})

const FORMATS: readonly (readonly [string, Words])[] = [
  ['decimal', ['1, 2, 3', '1, 2, 3']],
  ['lowerLetter', ['a, b, c', 'a, b, c']],
  ['lowerRoman', ['i, ii, iii', 'i, ii, iii']],
  ['upperRoman', ['I, II, III', 'I, II, III']],
]

const notes: Make = (model) => ({
  words: ['Footnotes and endnotes', 'Fuß- und Endnoten'],
  start: { kind: 'footnote', numFmt: 'decimal', numStart: 1, numRestart: 'continuous' },
  fields: [
    { key: 'kind', words: ['For', 'Für'], type: 'choice', options: [['footnote', ['Footnotes', 'Fußnoten']], ['endnote', ['Endnotes', 'Endnoten']]] },
    { key: 'numFmt', words: ['Number format', 'Zahlenformat'], type: 'choice', options: FORMATS },
    { key: 'numStart', words: ['Start at', 'Beginnen bei'], type: 'number', unit: 'plain', least: 1, most: 32767 },
    { key: 'numRestart', words: ['Numbering', 'Nummerierung'], type: 'choice', options: [['continuous', ['Continuous', 'Fortlaufend']], ['eachSect', ['Each section', 'Jeder Abschnitt']], ['eachPage', ['Each page', 'Jede Seite']]] },
  ],
  done: (values) => send(model, 'references.noteOptions', values),
})

type Source = { tag: string; title?: string }

const SOURCE_KINDS: readonly (readonly [string, Words])[] = [
  ['book', ['Book', 'Buch']],
  ['article', ['Journal article', 'Zeitschriftenartikel']],
  ['website', ['Website', 'Website']],
  ['report', ['Report', 'Bericht']],
]

const citation: Make = async (model) => {
  const sources = (await model.session.ask<Source[]>('references.sources')) ?? []
  return {
    words: ['Insert citation', 'Zitat einfügen'],
    submit: ['Insert', 'Einfügen'],
    start: { tag: '', kind: 'book', author: '', title: '', year: '', publisher: '', url: '', pages: '' },
    fields: [
      { key: 'tag', words: ['Source', 'Quelle'], type: 'choice', options: [['', ['New source', 'Neue Quelle']], ...sources.map(({ tag, title }) => [tag, [title ?? tag, title ?? tag]] as const)] },
      { key: 'pages', words: ['Pages', 'Seiten'], type: 'text' },
      { key: 'kind', section: ['New source', 'Neue Quelle'], words: ['Kind', 'Art'], type: 'choice', options: SOURCE_KINDS },
      { key: 'author', words: ['Author', 'Autor'], type: 'text' },
      { key: 'title', words: ['Title', 'Titel'], type: 'text' },
      { key: 'year', words: ['Year', 'Jahr'], type: 'text' },
      { key: 'publisher', words: ['Publisher', 'Verlag'], type: 'text' },
      { key: 'url', words: ['Address', 'Adresse'], type: 'text' },
    ],
    done: ({ tag, pages, kind, author, title, year, publisher, url }) => {
      const cited = pages ? { pages } : {}
      if (tag) return send(model, 'references.citation', { tag, ...cited })
      const made = `${String(author).split(/[\s,]/)[0] || 'Quelle'}${year || sources.length + 1}`
      return send(model, 'references.citation', { source: { tag: made, kind, author, title, year, publisher, url }, ...cited })
    },
  }
}

const indexEntry: Make = (model) => ({
  words: ['Mark index entry', 'Indexeintrag festlegen'],
  start: { entry: '', subentry: '', all: false },
  fields: [
    { key: 'entry', words: ['Entry (empty: the selection)', 'Haupteintrag (leer: die Auswahl)'], type: 'text' },
    { key: 'subentry', words: ['Subentry', 'Untereintrag'], type: 'text' },
    { key: 'all', words: ['Mark everywhere', 'Überall festlegen'], type: 'check' },
  ],
  done: async ({ entry, subentry, all }) => !entry && model.state.view.empty ? '' : send(model, 'references.markEntry', { ...(entry ? { entry } : {}), ...(subentry ? { subentry } : {}), all }),
})

type Counted = { pages: number; words: number; characters: number; charactersWithSpaces: number; paragraphs: number; lines: number }

const wordCount: Make = async (model) => {
  const count = await model.session.ask<Counted>('review.wordCount')
  const row = (key: keyof Counted, words: Words) => ({ key, words, type: 'fact' as const })
  return {
    words: ['Word count', 'Wörter zählen'],
    submit: ['Close', 'Schließen'],
    start: { ...count },
    fields: [row('pages', ['Pages', 'Seiten']), row('words', ['Words', 'Wörter']), row('characters', ['Characters without spaces', 'Zeichen ohne Leerzeichen']), row('charactersWithSpaces', ['Characters with spaces', 'Zeichen mit Leerzeichen']), row('paragraphs', ['Paragraphs', 'Absätze']), row('lines', ['Lines', 'Zeilen'])],
    done: () => undefined,
  }
}

export const referenceDialogs: Readonly<Record<string, Make>> = { toc, caption, notes, citation, indexEntry, wordCount }
