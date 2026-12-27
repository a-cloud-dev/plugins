import { useBegun } from '../ui/begun.ts'
import { onScreen, type Lens } from './lens.ts'
import type { Model } from './model.ts'
import type { Quad } from './types.ts'

export type Kept = { gone: boolean; slide: number | null; frames: readonly Quad[] }

export function Commented({ model, lens }: { model: Model; lens: Lens }) {
  const { revision, slide } = model.state.view
  const held = useBegun<Kept>(model.session, model.frame.remark, `${revision}:${slide}`)
  if (!held?.frames.length || held.slide !== slide) return null
  return (
    <svg className="overlay commented" width={lens.width} height={lens.height} aria-hidden>
      {held.frames.map((quad, index) => (
        <polygon key={index} points={quad.map((point) => onScreen(lens, point).join()).join(' ')} />
      ))}
    </svg>
  )
}
