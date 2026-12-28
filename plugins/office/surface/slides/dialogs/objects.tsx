import type { Words } from '../../core/words.ts'
import { DataGrid, dataOf, rowsOf } from '../../ui/DataGrid.tsx'
import { amount, check, choice, only, send, type Make } from './send.ts'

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

export const OBJECTS: Readonly<Record<string, Make>> = { compress, chartData, trim }
