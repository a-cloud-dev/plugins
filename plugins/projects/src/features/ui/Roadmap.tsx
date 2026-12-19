import { useState, type PointerEvent } from 'react'
import type { EpicProgress, IssueRowView } from '@/types/api'
import { Frame } from '@/ui/Box'
import { Button } from '@/ui/Button'
import { Empty } from '@/ui/Empty'
import { RowButton, ToggleChip } from '@/ui/kit'
import { useMediaQuery } from '@/ui/hooks/useMediaQuery'
import { useNowSeconds } from '@/ui/hooks/useNowSeconds'
import { cn } from '@/ui/cn'
import { SIGNAL_BG } from '@/ui/theme/signal'
import { projectsApi } from '../data/projectsApi'
import { act } from '../model/act'
import { typeSignal } from '../model/meta'
import { useScope } from '../state/context'
import { openCreate } from '../state/create'
import { IssueKey } from './Glyphs'
import { ClockIcon, PlusIcon } from 'lucide-react'

const DAY_MS = 86_400_000
const ZOOMS = { week: 14, month: 6, quarter: 2.5 } as const
type Zoom = keyof typeof ZOOMS
const ZOOM_IDS = ['week', 'month', 'quarter'] as const

const day = (iso: string) => Math.floor(new Date(`${iso}T00:00:00Z`).getTime() / DAY_MS)
const iso = (days: number) => new Date(days * DAY_MS).toISOString().slice(0, 10)

type Drag = { id: number; mode: 'move' | 'start' | 'end'; from: number; shift: number }

function Bar({ epic, origin, px, done, drag, onDown, onMove, onUp }: { epic: IssueRowView; origin: number; px: number; done: number; drag: Drag | null; onDown: (mode: Drag['mode'], event: PointerEvent) => void; onMove: (event: PointerEvent) => void; onUp: () => void }) {
  const { open, lookup, canEdit } = useScope()
  const shift = drag?.id === epic.id ? drag.shift : 0
  const mode = drag?.id === epic.id ? drag.mode : 'move'
  const start = day(epic.startDate ?? epic.dueDate ?? '1970-01-01') + (mode !== 'end' ? shift : 0)
  const end = day(epic.dueDate ?? epic.startDate ?? '1970-01-01') + (mode !== 'start' ? shift : 0)
  return (
    <div
      onPointerMove={onMove}
      onPointerUp={onUp}
      style={{ left: (start - origin) * px, width: Math.max(1, end - start + 1) * px }}
      className={cn('absolute top-2 flex h-6 touch-none items-center overflow-hidden rounded-sm px-2 text-xs text-white', SIGNAL_BG[typeSignal(lookup.type(epic.typeId))], epic.resolved && 'opacity-50', canEdit ? 'cursor-grab' : 'cursor-pointer')}
      onPointerDown={(event) => { if (canEdit) onDown('move', event) }}
      onDoubleClick={() => open(epic.key)}
    >
      {canEdit ? <span className="absolute inset-y-0 left-0 w-2 cursor-ew-resize" onPointerDown={(event) => { event.stopPropagation(); onDown('start', event) }} /> : null}
      <span className="pointer-events-none absolute inset-y-0 left-0 bg-white/25" style={{ width: `${done * 100}%` }} />
      <span className="pointer-events-none relative truncate">{epic.summary}</span>
      {canEdit ? <span className="absolute inset-y-0 right-0 w-2 cursor-ew-resize" onPointerDown={(event) => { event.stopPropagation(); onDown('end', event) }} /> : null}
    </div>
  )
}

export function Roadmap({ epics, progress }: { epics: IssueRowView[]; progress: EpicProgress[] }) {
  const { t, canEdit, project, open } = useScope()
  const [drag, setDrag] = useState<Drag | null>(null)
  const [zoom, setZoom] = useState<Zoom>('month')
  const px = ZOOMS[zoom]
  const label = useMediaQuery('(min-width: 640px)') ? 260 : 132
  const share = (epic: IssueRowView) => {
    const found = progress.find((entry) => entry.epicId === epic.id)
    return { total: found?.total ?? 0, done: found && found.total > 0 ? found.done / found.total : 0 }
  }
  const today = Math.floor(useNowSeconds() / 86_400)
  const dated = epics.filter((epic) => epic.startDate || epic.dueDate)
  const first = Math.min(today - 14, ...dated.map((epic) => day(epic.startDate ?? epic.dueDate ?? iso(today))))
  const last = Math.max(today + 90, ...dated.map((epic) => day(epic.dueDate ?? epic.startDate ?? iso(today))))
  const origin = first - 7
  const span = last - origin + 14
  const firstOfMonth = new Date((origin + 31) * DAY_MS)
  const months = Array.from({ length: Math.ceil(span / 28) + 1 }, (_unused, index) => {
    const date = new Date(Date.UTC(firstOfMonth.getUTCFullYear(), firstOfMonth.getUTCMonth() + index - 1, 1))
    return { date, left: (Math.floor(date.getTime() / DAY_MS) - origin) * px }
  })
    .filter((month) => month.left >= 0 && month.left <= span * px)
    .map((month) => ({ left: month.left, text: new Intl.DateTimeFormat(t.locale, { month: 'short', year: 'numeric', timeZone: 'UTC' }).format(month.date) }))
  const onDown = (epic: IssueRowView) => (mode: Drag['mode'], event: PointerEvent) => {
    event.currentTarget.setPointerCapture(event.pointerId)
    setDrag({ id: epic.id, mode, from: event.clientX, shift: 0 })
  }
  const onMove = (event: PointerEvent) => {
    if (drag) setDrag({ ...drag, shift: Math.round((event.clientX - drag.from) / px) })
  }
  const onUp = () => {
    const current = drag
    setDrag(null)
    const epic = epics.find((entry) => entry.id === current?.id)
    if (!current || !epic || current.shift === 0) return
    const start = day(epic.startDate ?? epic.dueDate ?? iso(today))
    const end = day(epic.dueDate ?? epic.startDate ?? iso(today))
    const next = { start: current.mode === 'end' ? start : start + current.shift, end: current.mode === 'start' ? end : end + current.shift }
    if (next.end < next.start) return
    void act(() => projectsApi.patch(epic.id, { startDate: iso(next.start), dueDate: iso(next.end) }), 'epics')
  }
  if (epics.length === 0) return <div className="px-4 py-4 md:px-6"><Empty icon={ClockIcon} title={t('prj.roadmap.empty')} body={t('prj.roadmap.emptyBody')} action={canEdit ? <Button variant="filled" icon={PlusIcon} onClick={() => openCreate({ project: project.id })}>{t('prj.issue.create')}</Button> : undefined} /></div>
  return (
    <div className="px-4 py-4 md:px-6">
      <div className="mb-3 flex items-center gap-2">
        {ZOOM_IDS.map((id) => <ToggleChip key={id} label={t.by(`prj.roadmap.zoom.${id}`)} pressed={zoom === id} onChange={() => setZoom(id)} />)}
      </div>
      <Frame tone="card" className="overflow-x-auto">
        <div className="relative" style={{ minWidth: label + span * px }}>
          <div className="flex h-row border-b border-border">
            <div className="shrink-0" style={{ width: label }} />
            <div className="relative flex-1">
              {months.map((month) => <span key={month.left} style={{ left: month.left }} className="absolute top-2 border-l border-border pl-1 text-xs text-muted-foreground">{month.text}</span>)}
            </div>
          </div>
          {epics.map((epic) => (
            <div key={epic.id} className="flex h-10 border-b border-border last:border-b-0">
              <RowButton onClick={() => open(epic.key)} style={{ width: label }} className="sticky left-0 z-1 h-full w-auto shrink-0 rounded-none bg-card px-3 hover:bg-sidebar">
                <IssueKey value={epic.key} resolved={epic.resolved} />
                <span className="truncate">{epic.summary}</span>
                {share(epic).total > 0 ? <span className="ml-auto shrink-0 text-xs text-muted-foreground tabular-nums">{Math.round(share(epic).done * share(epic).total)}/{share(epic).total}</span> : null}
              </RowButton>
              <div className="relative flex-1">
                {epic.startDate || epic.dueDate ? (
                  <Bar epic={epic} origin={origin} px={px} done={share(epic).done} drag={drag} onDown={onDown(epic)} onMove={onMove} onUp={onUp} />
                ) : canEdit ? (
                  <Button variant="quiet" compact onClick={() => void act(() => projectsApi.patch(epic.id, { startDate: iso(today), dueDate: iso(today + 14) }), 'epics')}>{t('prj.roadmap.schedule')}</Button>
                ) : null}
              </div>
            </div>
          ))}
          <div style={{ left: label + (today - origin) * px }} className="pointer-events-none absolute inset-y-0 w-0.5 bg-signal-red opacity-60" />
        </div>
      </Frame>
    </div>
  )
}
