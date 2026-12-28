import type { Words } from '../../core/words.ts'
import { DataGrid, dataOf, rowsOf } from '../../ui/DataGrid.tsx'
import type { Clip } from '../show/Clips.tsx'
import { Trimmer, type Cut } from '../Trimmer.tsx'
import { check, choice, send, type Make } from './send.ts'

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

const trim: Make = async (model) => {
  const { state, session } = model
  const id = state.status.shape?.data.id
  const item = (await session.engine.call<readonly Clip[] | null>('clips', state.view.slide))?.find((one) => one.id === id)
  if (!item) return null
  const { video, trimStartMs, trimEndMs, durationMs } = item.clip
  const start = JSON.stringify({ start: trimStartMs / 1000, end: trimEndMs / 1000 })
  const clip = { id: item.id, type: item.type, video, length: (durationMs ?? 0) / 1000 }
  const words: Words = video ? ['Trim video', 'Video kürzen'] : ['Trim audio', 'Audio kürzen']
  return {
    words,
    start: { cut: start },
    fields: [{ key: 'cut', words, type: 'own', draw: (value, onChange) => <Trimmer session={session} clip={clip} cut={JSON.parse(String(value)) as Cut} onChange={(cut) => onChange(JSON.stringify(cut))} /> }],
    done: ({ cut }) => {
      if (cut === start) return
      const { start: from, end } = JSON.parse(String(cut)) as Cut
      return send(model, 'media.options', { id, trimStart: Math.round(from * 1000), trimEnd: Math.round(end * 1000) })
    },
  }
}

export const OBJECTS: Readonly<Record<string, Make>> = { compress, chartData, trim }
