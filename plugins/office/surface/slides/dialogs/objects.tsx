import type { Words } from '../../core/words.ts'
import { DataGrid, dataOf, rowsOf } from '../../ui/DataGrid.tsx'
import { amount, check, choice, only, send, sendAll, text, type Make } from './send.ts'

const POSITION: Words = ['Position', 'Position']

const sizePosition: Make = (model, held) => {
  const place = model.state.status.shape?.place
  if (!place) return null
  const start = { w: place.w, h: place.h, rot: place.rot, lockAspect: held.lockAspect === true, x: place.x, y: place.y }
  return {
    words: ['Size and position', 'Größe und Position'],
    start,
    fields: [
      amount('h', ['Height', 'Höhe'], { unit: 'length', least: 0, most: 10000, step: 0.25, section: ['Size', 'Größe'] }),
      amount('w', ['Width', 'Breite'], { unit: 'length', least: 0, most: 10000, step: 0.25 }),
      amount('rot', ['Rotation in degrees', 'Drehung in Grad'], { least: -3600, most: 3600, step: 15 }),
      check('lockAspect', ['Lock aspect ratio', 'Seitenverhältnis sperren']),
      amount('x', ['Horizontal', 'Horizontal'], { unit: 'length', least: -10000, most: 10000, step: 0.25, section: POSITION }),
      amount('y', ['Vertical', 'Vertikal'], { unit: 'length', least: -10000, most: 10000, step: 0.25 }),
    ],
    done: (values, changed) => (changed.size ? send(model, 'shape.sizePosition', only(values, changed)) : undefined),
  }
}

const altText: Make = (model) => {
  const data = model.state.status.shape?.data
  if (!data) return null
  return {
    words: ['Alt text', 'Alternativtext'],
    note: ['One or two sentences for people who cannot see the object.', 'Ein bis zwei Sätze für Menschen, die das Objekt nicht sehen.'],
    start: { text: data.descr, decorative: data.decorative },
    fields: [text('text', ['Description', 'Beschreibung'], { long: true }), check('decorative', ['Only decoration', 'Nur Dekoration'])],
    done: ({ text: written, decorative }) => send(model, 'shape.altText', { text: decorative ? '' : written, decorative }),
  }
}

const compress: Make = (model) => ({
  words: ['Compress pictures', 'Bilder komprimieren'],
  start: { selected: true, deleteCropped: true, ppi: '220' },
  fields: [
    check('selected', ['Only this picture', 'Nur für dieses Bild übernehmen']),
    check('deleteCropped', ['Delete cropped areas', 'Zugeschnittene Bildbereiche löschen']),
    choice('ppi', ['Resolution', 'Auflösung'], [['330', ['High (330 ppi)', 'Hoch (330 ppi)']], ['220', ['Print (220 ppi)', 'Druck (220 ppi)']], ['150', ['Web (150 ppi)', 'Web (150 ppi)']], ['96', ['E-mail (96 ppi)', 'E-Mail (96 ppi)']]]),
  ],
  done: async ({ selected, deleteCropped, ppi }) => {
    const { value, refused } = await model.session.attempt<{ pictures: number; before: number; after: number }>('picture.compress', { all: !selected, deleteCropped, ppi: Number(ppi) })
    const saved = value ? Math.max(0, Math.round((value.before - value.after) / 1024)) : 0
    if (value) model.tell([`${saved} KB saved.`, `${saved} KB gespart.`])
    return refused
  },
})

const chartTitle: Make = (model) => {
  const kind = model.state.status.shape?.data.kind
  if (kind?.type !== 'chart') return null
  return { words: ['Chart title', 'Diagrammtitel'], start: { title: kind.title ?? '' }, fields: [text('title', ['Title', 'Titel'])], done: ({ title }) => send(model, 'chart.options', { title: title || null }) }
}

const chartData: Make = (model) => {
  const kind = model.state.status.shape?.data.kind
  if (kind?.type !== 'chart') return null
  const start = JSON.stringify(rowsOf({ categories: kind.categories ?? [], series: kind.series ?? [] }))
  return {
    words: ['Chart data', 'Diagrammdaten'],
    note: ['Cells copied from a spreadsheet can be pasted here.', 'Aus einer Tabelle kopierte Zellen lassen sich hier einfügen.'],
    start: { data: start },
    fields: [{ key: 'data', words: ['Data', 'Daten'], type: 'own', draw: (value, onChange) => <DataGrid rows={JSON.parse(String(value))} onChange={(rows) => onChange(JSON.stringify(rows))} /> }],
    done: ({ data }) => (data === start ? undefined : send(model, 'chart.data', dataOf(JSON.parse(String(data))))),
  }
}

const trim: Make = (model) => {
  const clip = (model.state.status.shape?.data.kind ?? {}) as { durationMs?: number; trimStartMs?: number; trimEndMs?: number; fadeInMs?: number; fadeOutMs?: number }
  const most = clip.durationMs ? clip.durationMs / 1000 : 36000
  const field = (key: string, words: Words) => amount(key, words, { unit: 'seconds', least: 0, most, step: 0.5 })
  return {
    words: ['Trim and fade', 'Kürzen und Blenden'],
    start: { trimStart: (clip.trimStartMs ?? 0) / 1000, trimEnd: (clip.trimEndMs ?? 0) / 1000, fadeIn: (clip.fadeInMs ?? 0) / 1000, fadeOut: (clip.fadeOutMs ?? 0) / 1000 },
    fields: [field('trimStart', ['Cut off at the start', 'Am Anfang kürzen']), field('trimEnd', ['Cut off at the end', 'Am Ende kürzen']), field('fadeIn', ['Fade in', 'Einblenden']), field('fadeOut', ['Fade out', 'Ausblenden'])],
    done: (values, changed) => send(model, 'media.options', Object.fromEntries(Object.entries(only(values, changed)).map(([key, value]) => [key, Number(value) * 1000]))),
  }
}

const newComment: Make = (model) => {
  const at = model.state.view.shapes[0]
  return {
    words: ['New comment', 'Neuer Kommentar'],
    submit: ['Comment', 'Kommentieren'],
    start: { text: '' },
    fields: [text('text', ['Comment', 'Kommentar'], { long: true })],
    done: async ({ text: written }) => {
      if (!String(written).trim()) return ''
      const refused = await sendAll(model, [['comment.add', { text: written, ...(at ? { x: at.place.x + at.place.w, y: at.place.y } : {}) }]])
      if (!refused) model.change({ pane: 'comments' })
      return refused
    },
  }
}

export const OBJECTS: Readonly<Record<string, Make>> = { sizePosition, 'dialog:sizePosition': sizePosition, altText, compress, chartTitle, chartData, trim, newComment }
