import type { Words } from '../../core/words.ts'
import { compressing } from '../../ui/compress.ts'
import { chartForm } from '../../ui/chartData.tsx'
import type { Clip } from '../show/Clips.tsx'
import { Trimmer, type Cut } from '../Trimmer.tsx'
import { send, type Make } from './send.ts'

const compress: Make = ({ session }) => compressing(session)

const chartData: Make = (model) => {
  const kind = model.state.status.shape?.data.kind
  if (kind?.type !== 'chart') return null
  return chartForm({ categories: kind.categories ?? [], series: kind.series ?? [] }, (data) => send(model, 'chart.data', data))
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
