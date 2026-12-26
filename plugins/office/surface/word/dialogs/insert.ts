import { said } from '../../ui/fields.ts'
import type { Words } from '../../core/words.ts'
import type { Values } from '../../ui/FormDialog.tsx'
import { send, type Make } from './send.ts'

type Targets = { bookmarks: (string | { name: string })[]; headings: { block: number; level: number; text: string }[] }

const link: Make = async (model) => {
  const targets = await model.session.ask<Targets>('link.targets')
  const headings = (targets?.headings ?? []).map(({ block, text }) => [`heading:${block}`, [text, text]] as const)
  const marks = (targets?.bookmarks ?? []).map((mark) => (typeof mark === 'string' ? mark : mark.name)).map((name) => [`bookmark:${name}`, [`Bookmark ${name}`, `Textmarke ${name}`]] as const)
  const selected = model.state.view.empty ? '' : ((await model.session.engine.call<{ text: string }>('copied')).text ?? '')
  const goal = ({ url, place }: Values) => {
    const [kind, ...rest] = String(place).split(':')
    if (kind === 'heading') return { heading: Number(rest[0]) }
    if (kind === 'bookmark') return { bookmark: rest.join(':') }
    if (kind === 'top') return { top: true }
    const address = String(url).trim()
    return { url: /^[a-z][a-z0-9+.-]*:/i.test(address) ? address : address.includes('@') && !address.includes('/') ? `mailto:${address}` : `https://${address}` }
  }
  return {
    words: ['Insert link', 'Link einfügen'],
    submit: ['Insert', 'Einfügen'],
    start: { text: selected, url: '', place: '' },
    fields: [
      { key: 'url', words: ['Address or email', 'Adresse oder E-Mail'], type: 'text', hint: ['example.org', 'beispiel.de'] },
      { key: 'place', words: ['or a place in this document', 'oder eine Stelle in diesem Dokument'], type: 'choice', options: [['', ['–', '–']], ['top', ['Top of the document', 'Anfang des Dokuments']], ...headings, ...marks] },
      { key: 'text', words: ['Text to show', 'Anzuzeigender Text'], type: 'text' },
    ],
    done: (values, changed) => {
      if (!values.place && !String(values.url).trim()) return Promise.resolve('')
      const text = String(values.text)
      return send(model, 'insert.link', { ...goal(values), ...(text && (changed.has('text') || model.state.view.empty) ? { text } : {}) })
    },
  }
}

const bookmark: Make = (model) => ({
  words: ['Insert bookmark', 'Textmarke einfügen'],
  submit: ['Insert', 'Einfügen'],
  start: { name: '' },
  fields: [{ key: 'name', words: ['Name, without spaces', 'Name, ohne Leerzeichen'], type: 'text' }],
  done: async ({ name }) => (String(name).trim() ? send(model, 'insert.bookmark', { name: String(name).trim().replace(/\s+/g, '_') }) : ''),
})

const table: Make = (model) => ({
  words: ['Insert table', 'Tabelle einfügen'],
  submit: ['Insert', 'Einfügen'],
  start: { cols: 5, rows: 2 },
  fields: [
    { key: 'cols', words: ['Columns', 'Spalten'], type: 'number', unit: 'plain', least: 1, most: 63 },
    { key: 'rows', words: ['Rows', 'Zeilen'], type: 'number', unit: 'plain', least: 1, most: 1000 },
  ],
  done: ({ cols, rows }) => send(model, 'insert.table', { rows: Math.round(Number(rows)), cols: Math.round(Number(cols)) }),
})

const cover: Make = (model) => ({
  words: ['Cover page', 'Deckblatt'],
  submit: ['Insert', 'Einfügen'],
  start: { title: '', subtitle: '', author: '' },
  fields: [
    { key: 'title', words: ['Title', 'Titel'], type: 'text' },
    { key: 'subtitle', words: ['Subtitle', 'Untertitel'], type: 'text' },
    { key: 'author', words: ['Author', 'Autor'], type: 'text' },
  ],
  done: (values) => send(model, 'insert.coverPage', values),
})

const newComment: Make = (model) => ({
  words: ['New comment', 'Neuer Kommentar'],
  submit: ['Comment', 'Kommentieren'],
  start: { text: '' },
  fields: [{ key: 'text', words: ['Comment', 'Kommentar'], type: 'text', long: true }],
  done: async ({ text }) => {
    if (!String(text).trim()) return ''
    const refused = await send(model, 'review.newComment', { text })
    if (!refused) await model.session.run('caret.left')
    if (!refused) model.run({ id: 'ui.comments', params: { open: true }, words: ['Comments', 'Kommentare'] })
    return refused
  },
})

const equation: Make = (model) => ({
  words: ['Equation', 'Formel'],
  submit: ['Insert', 'Einfügen'],
  start: { builtin: '', latex: '' },
  fields: [
    {
      key: 'builtin',
      words: ['Ready made', 'Vorgefertigt'],
      type: 'choice',
      options: [
        ['', ['Own formula', 'Eigene Formel']],
        ['quadratic', ['Quadratic formula', 'Quadratische Gleichung']],
        ['pythagoras', ['Pythagoras', 'Satz des Pythagoras']],
        ['area', ['Area of a circle', 'Kreisfläche']],
        ['binomial', ['Binomial theorem', 'Binomischer Lehrsatz']],
        ['taylor', ['Taylor series', 'Taylorreihe']],
        ['fourier', ['Fourier series', 'Fourierreihe']],
        ['normal', ['Normal distribution', 'Normalverteilung']],
      ],
    },
    { key: 'latex', words: ['LaTeX, for example \\frac{a}{b}', 'LaTeX, zum Beispiel \\frac{a}{b}'], type: 'text' },
  ],
  done: ({ builtin, latex }) => send(model, 'insert.equation', { ...(builtin ? { builtin } : { latex }), display: true, edit: false }),
})

const SOURCES: readonly (readonly [string, Words])[] = [
  ['heading', ['Heading', 'Überschrift']],
  ['bookmark', ['Bookmark', 'Textmarke']],
  ...['Figure', 'Abbildung', 'Table', 'Tabelle', 'Equation', 'Formel'].map((label) => [`label:${label}`, ['', '']] as const),
]

const crossReference: Make = async (model) => {
  const lists = await Promise.all(SOURCES.map(async ([to, [en, de]]) => ((await model.session.ask<string[]>('insert.crossReference', { to })) ?? []).map((target) => [JSON.stringify([to, target]), [en ? `${en}: ${target}` : target, de ? `${de}: ${target}` : target]] as const)))
  const targets = lists.flat()
  if (targets.length === 0) return said(['Nothing to refer to yet', 'Noch nichts zum Verweisen'], ['Put in a heading, a caption or a bookmark first.', 'Füge zuerst eine Überschrift, eine Beschriftung oder eine Textmarke ein.'])
  return {
    words: ['Cross-reference', 'Querverweis'],
    submit: ['Insert', 'Einfügen'],
    start: { target: targets[0]?.[0] ?? '', show: 'text' },
    fields: [
      { key: 'target', words: ['Refer to', 'Verweisen auf'], type: 'choice', options: targets },
      { key: 'show', words: ['Show', 'Anzeigen'], type: 'choice', options: [['text', ['Whole text', 'Ganzer Text']], ['number', ['Label and number only', 'Nur Bezeichnung und Nummer']], ['page', ['Page number', 'Seitenzahl']], ['aboveBelow', ['Above or below', 'Oben oder unten']]] },
    ],
    done: ({ target, show }) => {
      const [to, name] = JSON.parse(String(target)) as [string, string]
      return send(model, 'insert.crossReference', { to, target: name, show })
    },
  }
}

export const insertDialogs: Readonly<Record<string, Make>> = { link, bookmark, table, cover, newComment, equation, crossReference }
