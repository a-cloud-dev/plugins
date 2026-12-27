import type { Words } from '../../core/words.ts'
import type { FormSpec, Value } from '../../ui/FormDialog.tsx'
import { SIZES } from '../tabs/design.tsx'
import { amount, check, choice, said, send, sendAll, slideWords, text, type Choices, type Make } from './send.ts'

const NAME: Words = ['Name', 'Name']

export function sectionNow({ state }: Parameters<Make>[0]): number | null {
  const { slides, slide } = state.view
  return slides.slice(0, slide + 1).findLast(({ section }) => section !== null)?.section ?? null
}

const addSection: Make = (model) => ({
  words: ['Add section', 'Abschnitt hinzufügen'],
  note: ['The section starts at the chosen slide.', 'Der Abschnitt beginnt bei der gewählten Folie.'],
  start: { name: '' },
  fields: [text('name', NAME)],
  done: ({ name }) => send(model, 'section.add', { name: name || (document.documentElement.lang.startsWith('de') ? 'Neuer Abschnitt' : 'New section'), at: model.state.view.slide }),
})

const renameSection: Make = (model, { section }) => {
  const index = typeof section === 'number' ? section : sectionNow(model)
  if (index === null) return said(['Rename section', 'Abschnitt umbenennen'], ['This slide is in no section yet.', 'Diese Folie gehört noch zu keinem Abschnitt.'])
  return { words: ['Rename section', 'Abschnitt umbenennen'], start: { name: model.outline.sections[index]?.name ?? '' }, fields: [text('name', NAME)], done: ({ name }) => (name ? send(model, 'section.rename', { index, name }) : undefined) }
}

const outlineText: Make = (model) => ({
  words: ['Slides from an outline', 'Folien aus Gliederung'],
  note: ['One line per slide. Lines that start with a tab or a dash become its points.', 'Eine Zeile je Folie. Zeilen mit Tabulator oder Strich am Anfang werden zu ihren Punkten.'],
  start: { text: '' },
  fields: [text('text', ['Outline', 'Gliederung'], { long: true, endless: true })],
  submit: ['Create slides', 'Folien erstellen'],
  done: ({ text: written }) => (String(written).trim() ? send(model, 'slide.fromOutline', { text: String(written).replace(/^( {2,}|[-•*] +)/gm, '\t') }) : undefined),
})

const renameLayout: Make = (model) => {
  const { target } = model.state.view
  if (target.kind !== 'layout') return said(['Rename layout', 'Layout umbenennen'], ['Choose a layout first.', 'Wähle zuerst ein Layout.'])
  return { words: ['Rename layout', 'Layout umbenennen'], start: { name: model.outline.masters[target.master]?.layouts[target.layout] ?? '' }, fields: [text('name', NAME)], done: ({ name }) => (name ? send(model, 'master.renameLayout', { name }) : undefined) }
}

const setup: Make = (model) => {
  const { show } = model.state.status
  const last = model.state.view.slides.length
  const shows: Choices = [['', ['All slides', 'Alle Folien']], ...model.outline.shows.map((name) => [name, [name, name]] as const)]
  return {
    words: ['Set up slide show', 'Präsentation einrichten'],
    start: { type: show.showType, loop: show.loopUntilEsc, noAnimation: show.withoutAnimation, useTimings: show.useTimings, custom: show.customShow ?? '', from: show.range?.[0] ?? 1, to: show.range?.[1] ?? last },
    fields: [
      choice('type', ['Show type', 'Art der Präsentation'], [['speaker', ['Presented by a speaker', 'Präsentation durch einen Redner']], ['browsed', ['Browsed by an individual', 'Ansicht durch eine Einzelperson']], ['kiosk', ['Browsed at a kiosk', 'Ansicht an einem Kiosk']]]),
      check('loop', ['Loop until Esc', 'Wiederholen, bis Esc gedrückt wird']),
      check('noAnimation', ['Without animations', 'Ohne Animationen']),
      check('useTimings', ['Use timings', 'Anzeigedauern verwenden']),
      choice('custom', ['Slides', 'Folien'], shows, { section: ['Which slides', 'Welche Folien'] }),
      amount('from', ['From slide', 'Von Folie'], { least: 1, most: last }),
      amount('to', ['To slide', 'Bis Folie'], { least: 1, most: last }),
    ],
    done: ({ from, to, custom, ...values }, changed) => send(model, 'show.setup', { ...values, ...(custom ? { custom } : {}), ...(changed.has('from') || changed.has('to') ? { from, to } : {}) }),
  }
}

const customShows: Make = (model) => {
  const { shows } = model.outline
  return {
    words: ['Custom shows', 'Zielgruppenorientierte Präsentationen'],
    start: { name: '', gone: '' },
    fields: [
      text('name', ['New show', 'Neue Präsentation'], { hint: ['Name', 'Name'] }),
      ...model.state.view.slides.map((_, index) => check(`at${index}`, [slideWords(model, index), slideWords(model, index)])),
      ...(shows.length ? [choice('gone', ['Delete a show', 'Präsentation löschen'], [['', ['None', 'Keine']], ...shows.map((name) => [name, [name, name]] as const)])] : []),
    ],
    done: ({ name, gone, ...values }) => {
      const slides = Object.keys(values).flatMap((key) => (values[key] === true ? [Number(key.slice(2))] : []))
      return sendAll(model, [...(gone ? [['show.customShow', { name: gone, delete: true }] as const] : []), ...(name && slides.length ? [['show.customShow', { name, slides }] as const] : [])])
    },
  }
}

const SCALES: Choices = [
  ['ensureFit', ['Fit the content', 'Inhalt passend verkleinern']],
  ['maximize', ['Keep the content large', 'Inhalt maximieren']],
  ['none', ['Do not scale', 'Nicht skalieren']],
]

const PAPERS: Readonly<Record<string, readonly [number, number]>> = { a4: [780, 540], letter: [720, 540], square: [540, 540] }

const slideSize: Make = (model) => {
  const [width, height] = model.state.view.size
  return {
    words: ['Slide size', 'Foliengröße'],
    start: { preset: '', w: width, h: height, turned: false, scale: 'ensureFit' },
    fields: [
      choice('preset', ['Slides sized for', 'Papierformat'], [['', ['Custom', 'Benutzerdefiniert']], ...SIZES, ['a4', ['A4 paper', 'A4-Papier']], ['letter', ['Letter paper', 'US-Letter-Papier']], ['square', ['Square', 'Quadrat']]]),
      amount('w', ['Width', 'Breite'], { unit: 'length', least: 72, most: 4032, step: 0.5 }),
      amount('h', ['Height', 'Höhe'], { unit: 'length', least: 72, most: 4032, step: 0.5 }),
      check('turned', ['Portrait', 'Hochformat']),
      choice('scale', ['Existing content', 'Vorhandener Inhalt'], SCALES),
    ],
    done: ({ preset, w, h, turned, scale }) => {
      const paper = PAPERS[String(preset)]
      const size = paper ? { w: paper[0], h: paper[1] } : preset ? { preset } : { w, h }
      return send(model, 'design.slideSize', { ...size, ...(turned ? { orientation: 'portrait' } : {}), scale })
    },
  }
}

const COLOURS: Choices = [
  ['dk1', ['Text, dark 1', 'Text, dunkel 1']],
  ['lt1', ['Background, light 1', 'Hintergrund, hell 1']],
  ['dk2', ['Text, dark 2', 'Text, dunkel 2']],
  ['lt2', ['Background, light 2', 'Hintergrund, hell 2']],
  ...[1, 2, 3, 4, 5, 6].map((at) => [`accent${at}`, [`Accent ${at}`, `Akzent ${at}`]] as const),
  ['hlink', ['Link', 'Link']],
  ['folHlink', ['Visited link', 'Besuchter Link']],
]

const themeColors: Make = (model, held): FormSpec => {
  const now = (held.colors ?? {}) as Record<string, string>
  const start: Record<string, Value> = Object.fromEntries(COLOURS.map(([key]) => [key, now[key]?.slice(1) ?? null]))
  return {
    words: ['Customise colours', 'Farben anpassen'],
    start,
    fields: COLOURS.map(([key, words]) => ({ key, words, type: 'colour' })),
    done: (values, changed) => (changed.size ? send(model, 'design.colors', { colors: Object.fromEntries([...changed].flatMap((key) => (values[key] ? [[key, `#${values[key]}`]] : []))) }) : undefined),
  }
}

const themeFonts: Make = (model, held) => ({
  words: ['Customise fonts', 'Schriftarten anpassen'],
  start: { major: String(held.major ?? ''), minor: String(held.minor ?? '') },
  fields: [text('major', ['Headings', 'Überschriften'], { suggestions: model.fonts }), text('minor', ['Body text', 'Textkörper'], { suggestions: model.fonts })],
  done: ({ major, minor }) => (major && minor ? send(model, 'design.fonts', { major, minor }) : undefined),
})

export const SLIDES: Readonly<Record<string, Make>> = { addSection, renameSection, outlineText, renameLayout, setup, customShows, slideSize, 'dialog:slideSize': slideSize, 'dialog:themeColors': themeColors, 'dialog:themeFonts': themeFonts }
