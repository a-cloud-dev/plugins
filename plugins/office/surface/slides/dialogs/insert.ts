import type { Words } from '../../core/words.ts'
import { base64, choosePictures } from '../../ui/files.ts'
import type { FormSpec, Values } from '../../ui/FormDialog.tsx'
import type { Model } from '../model.ts'
import { amount, check, choice, said, same, send, slideWords, text, type Choices, type Make } from './send.ts'

const tableSize: Make = (model) => ({
  words: ['Insert table', 'Tabelle einfügen'],
  start: { cols: 5, rows: 2 },
  fields: [amount('cols', ['Columns', 'Spaltenanzahl'], { least: 1, most: 75 }), amount('rows', ['Rows', 'Zeilenanzahl'], { least: 1, most: 75 })],
  done: ({ rows, cols }) => send(model, 'insert.table', { rows, cols }),
})

const slideChoices = (model: Model): Choices => model.state.view.slides.map((_, index) => [String(index), [slideWords(model, index), slideWords(model, index)]])

type Linked = { event: string; type?: string; owner?: { shape?: number } | number; target?: { url?: string; slide?: number } | string | number | null; hyperlink?: unknown }

async function linked(model: Model): Promise<string> {
  const id = model.state.status.shape?.data.id
  const held = await model.session.ask<{ actions: readonly Linked[] }>('slide.actions')
  const found = held?.actions.find(({ owner }) => JSON.stringify(owner ?? '').includes(String(id)))
  const target = found?.target
  return typeof target === 'string' && /:/.test(target) ? target : typeof target === 'object' && target?.url ? target.url : ''
}

const addressed = (address: string): string => (/^[a-z][a-z0-9+.-]*:/i.test(address) ? address : address.includes('@') ? `mailto:${address}` : `https://${address}`)

const link: Make = async (model) => {
  const { text: typing, shapes } = model.state.view
  const bare = !shapes.length || (typing !== null && typing.empty)
  return {
    words: ['Link', 'Link'],
    start: { url: await linked(model), slide: '', text: '', tooltip: '' },
    fields: [
      ...(bare ? [text('text', ['Text to show', 'Anzuzeigender Text'])] : []),
      text('url', ['Address', 'Adresse'], { hint: ['example.com or name@example.com', 'beispiel.de oder name@beispiel.de'] }),
      choice('slide', ['Or a slide of this presentation', 'Oder eine Folie dieser Präsentation'], [['', ['None', 'Keine']], ...slideChoices(model)]),
      text('tooltip', ['Screen tip', 'QuickInfo']),
    ],
    done: ({ url, slide, text: shown, tooltip }) => {
      const target = slide === '' ? { url: addressed(String(url).trim()) } : { slide: Number(slide) }
      if (slide === '' && !String(url).trim()) return
      return send(model, 'insert.hyperlink', { ...target, ...(shown ? { text: shown } : {}), ...(tooltip ? { tooltip } : {}) })
    },
  }
}

const MOVES: Choices = [
  ['none', ['None', 'Keine']],
  ['next', ['Next slide', 'Nächste Folie']],
  ['previous', ['Previous slide', 'Vorherige Folie']],
  ['first', ['First slide', 'Erste Folie']],
  ['last', ['Last slide', 'Letzte Folie']],
  ['lastViewed', ['Last slide viewed', 'Zuletzt angezeigte Folie']],
  ['endShow', ['End the show', 'Präsentation beenden']],
]

const action: Make = (model) => {
  const kinds: Choices = [...MOVES, ['url', ['Open an address', 'Adresse öffnen']], ['slide', ['Go to a slide', 'Zu einer Folie']]]
  return {
    words: ['Action settings', 'Aktionseinstellungen'],
    start: { on: 'click', action: 'next', url: '', slide: String(model.state.view.slide), highlight: false },
    fields: [
      choice('on', ['When', 'Wann'], [['click', ['On mouse click', 'Bei Mausklick']], ['hover', ['On mouse over', 'Bei Mauszeigerkontakt']]]),
      choice('action', ['Do this', 'Aktion'], kinds),
      text('url', ['Address', 'Adresse']),
      choice('slide', ['Slide', 'Folie'], slideChoices(model)),
      check('highlight', ['Highlight', 'Hervorheben']),
    ],
    done: ({ on, action: kind, url, slide, highlight }) => send(model, 'shape.action', { on, action: kind, highlight, ...(kind === 'url' ? { url: addressed(String(url).trim()) } : {}), ...(kind === 'slide' ? { slide: Number(slide) } : {}) }),
  }
}

const NUMBERS: Intl.DateTimeFormatOptions = { day: '2-digit', month: '2-digit', year: 'numeric' }

const spoken = (): { spoken: string } => {
  const { language, region } = new Intl.Locale(document.documentElement.lang).maximize()
  return { spoken: `${language}-${region}` }
}

const headerFooter: Make = (model) => {
  const { footer } = model.state.status
  return {
    words: ['Header and footer', 'Kopf- und Fußzeile'],
    start: { date: footer.date, dateText: footer.dateText, slideNumber: footer.slideNumber, footer: footer.footer, footerText: footer.footerText, hideOnTitle: footer.hideOnTitle, all: true },
    fields: [
      check('date', ['Date and time', 'Datum und Uhrzeit'], { section: ['On the slide', 'Auf der Folie'] }),
      text('dateText', ['Fixed date (empty: today)', 'Festes Datum (leer: heute)']),
      check('slideNumber', ['Slide number', 'Foliennummer']),
      check('footer', ['Footer', 'Fußzeile']),
      text('footerText', ['Footer text', 'Text der Fußzeile']),
      check('hideOnTitle', ['Not on the title slide', 'Auf Titelfolie nicht anzeigen']),
      check('all', ['Apply to all slides', 'Für alle Folien übernehmen']),
    ],
    submit: ['Apply', 'Übernehmen'],
    done: (values) => send(model, 'design.headerFooter', { ...values, shown: new Date().toLocaleDateString(document.documentElement.lang, NUMBERS), ...spoken() }),
  }
}

const dateTime: Make = (model) => {
  const locale = document.documentElement.lang
  const now = new Date()
  const forms: Intl.DateTimeFormatOptions[] = [NUMBERS, { dateStyle: 'full' }, { dateStyle: 'long' }, { dateStyle: 'medium' }, { month: 'long', year: 'numeric' }, { dateStyle: 'short', timeStyle: 'short' }, { timeStyle: 'short' }]
  return {
    words: ['Date and time', 'Datum und Uhrzeit'],
    start: { shown: now.toLocaleString(locale, forms[0]), update: false },
    fields: [choice('shown', ['Format', 'Format'], same(forms.map((form) => now.toLocaleString(locale, form)))), check('update', ['Update automatically', 'Automatisch aktualisieren'])],
    done: ({ shown, update }) => (update ? send(model, 'insert.dateTime', { format: `datetime${[1, 2, 3, 4, 6, 8, 10][Math.max(0, forms.findIndex((form) => now.toLocaleString(locale, form) === shown))]}`, update: true, shown, ...spoken() }) : send(model, 'insert.symbol', { text: shown })),
  }
}

const ticked = (values: Values): number[] => Object.keys(values).flatMap((key) => (key.startsWith('at') && values[key] === true ? [Number(key.slice(2))] : []))

function zoom(kind: 'slide' | 'section' | 'summary', words: Words): Make {
  return (model) => {
    const { sections } = model.outline
    if (kind === 'section' && !sections.length) return said(words, ['Add sections to the slides first.', 'Lege zuerst Abschnitte für die Folien an.'])
    const names = kind === 'section' ? sections.map(({ name }) => name) : model.state.view.slides.map((_, index) => slideWords(model, index))
    return {
      words,
      note: kind === 'section' ? ['Which sections should be linked?', 'Welche Abschnitte sollen verknüpft werden?'] : ['Which slides should be linked?', 'Welche Folien sollen verknüpft werden?'],
      start: {},
      fields: names.map((name, index) => check(`at${index}`, [name, name])),
      submit: ['Insert', 'Einfügen'],
      done: (values) => (ticked(values).length ? send(model, 'insert.zoom', { kind, [kind === 'section' ? 'sections' : 'slides']: ticked(values) }) : undefined),
    }
  }
}

const LAYOUTS: Choices = [
  ['fit', ['One picture, whole slide', 'Ein Bild, ganze Folie']],
  ['1', ['1 picture', '1 Bild']],
  ['2', ['2 pictures', '2 Bilder']],
  ['4', ['4 pictures', '4 Bilder']],
  ['1title', ['1 picture with title', '1 Bild mit Titel']],
  ['2title', ['2 pictures with title', '2 Bilder mit Titel']],
  ['4title', ['4 pictures with title', '4 Bilder mit Titel']],
]
const FRAMES: Choices = [
  ['none', ['No frame', 'Kein Rahmen']],
  ['simple', ['Simple frame', 'Einfacher Rahmen']],
  ['rounded', ['Rounded', 'Abgerundet']],
]

async function album(model: Model, files: readonly File[]): Promise<FormSpec> {
  const pictures = await Promise.all(files.map(async (file) => ({ data: await base64(file), name: file.name.replace(/\.[^.]+$/, '') })))
  return {
    words: ['Photo album', 'Fotoalbum'],
    note: [`${files.length} pictures`, `${files.length} Bilder`],
    start: { layout: 'fit', frame: 'none', captions: false, grayscale: false },
    fields: [choice('layout', ['Picture layout', 'Bildlayout'], LAYOUTS), choice('frame', ['Frame shape', 'Rahmenform'], FRAMES), check('captions', ['Captions below all pictures', 'Beschriftungen unter allen Bildern']), check('grayscale', ['All pictures in greyscale', 'Alle Bilder in Graustufen'])],
    submit: ['Create', 'Erstellen'],
    done: (values) => send(model, 'insert.photoAlbum', { pictures, ...values }),
  }
}

const photoAlbum: Make = (model) => new Promise((done) => choosePictures((files) => done(files.length ? album(model, files) : null)))

export const INSERT: Readonly<Record<string, Make>> = {
  photoAlbum,
  tableSize,
  link,
  action,
  headerFooter,
  dateTime,
  'dialog:dateTime': dateTime,
  zoomSummary: zoom('summary', ['Summary zoom', 'Zusammenfassungszoom']),
  zoomSection: zoom('section', ['Section zoom', 'Abschnittszoom']),
  zoomSlide: zoom('slide', ['Slide zoom', 'Folienzoom']),
}
