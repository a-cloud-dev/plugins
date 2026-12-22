import { useState, type PointerEvent } from 'react'
import { useT } from '@/i18n'
import { runCommand } from '@/ui/editor/model/run'
import type { AdapterContext } from '@/ui/editor/adapter'
import { marginsOf } from './state'

const POINTS_PER_CM = 28.3465
const GUTTER = 16

type Drag = { side: 'left' | 'right'; points: number } | null

export function Ruler({ session, readOnly, format, viewport }: AdapterContext) {
  const t = useT()
  const [drag, setDrag] = useState<Drag>(null)
  const view = session.view()
  const page = view.pages[Math.max(0, viewport.page - 1)]
  const margins = marginsOf(format)
  if (!page || !margins) return null
  const { css, box } = viewport
  const width = page.w * css
  const content = Math.max(box.width, view.pages.reduce((most, candidate) => Math.max(most, candidate.w * css), 0) + GUTTER * 2)
  const origin = Math.max(GUTTER, (content - width) / 2) - box.left
  const left = drag?.side === 'left' ? drag.points : margins.left
  const right = drag?.side === 'right' ? drag.points : margins.right
  const cms = Array.from({ length: Math.floor(page.w / POINTS_PER_CM) + 1 }, (_, index) => index)
  const grab = (side: 'left' | 'right') => (event: PointerEvent<HTMLElement>) => {
    if (readOnly) return
    event.currentTarget.setPointerCapture(event.pointerId)
    setDrag({ side, points: side === 'left' ? margins.left : margins.right })
  }
  const move = (event: PointerEvent<HTMLElement>) => {
    if (!drag) return
    const rect = event.currentTarget.getBoundingClientRect()
    const points = (event.clientX - rect.left) / css
    const next = drag.side === 'left' ? points : page.w - points
    setDrag({ side: drag.side, points: Math.min(page.w / 2 - 36, Math.max(0, next)) })
  }
  const release = () => {
    if (drag) runCommand(session, 'layout.margins', { [drag.side]: Math.round(drag.points * 10) / 10 })
    setDrag(null)
  }
  const handle = 'absolute inset-y-0.5 w-1.5 -translate-x-0.5 cursor-col-resize touch-none rounded-sm bg-primary/70 transition-colors hover:bg-primary'
  return (
    <div data-testid="engine-ruler" aria-label={t('editor.ruler')} className="relative h-6 shrink-0 overflow-hidden border-b border-border bg-sidebar text-xs text-subtle select-none">
      <div className="absolute inset-y-0 bg-background" style={{ left: origin, width }} onPointerMove={move} onPointerUp={release}>
        <div className="absolute inset-y-0 left-0 bg-muted" style={{ width: left * css }} />
        <div className="absolute inset-y-0 right-0 bg-muted" style={{ width: right * css }} />
        {cms.map((cm) => (
          <span key={cm} className="absolute top-1 border-l border-border pl-0.5 leading-4 tabular-nums" style={{ left: cm * POINTS_PER_CM * css }}>
            {cm}
          </span>
        ))}
        <div role="slider" aria-label={t('editor.ruler.left')} aria-valuenow={Math.round(left)} className={handle} style={{ left: left * css }} onPointerDown={grab('left')} />
        <div role="slider" aria-label={t('editor.ruler.right')} aria-valuenow={Math.round(right)} className={handle} style={{ left: (page.w - right) * css }} onPointerDown={grab('right')} />
      </div>
    </div>
  )
}
