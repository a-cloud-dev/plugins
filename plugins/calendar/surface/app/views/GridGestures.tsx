import { useEffect, useEffectEvent, useRef, useState, type Dispatch, type MouseEvent, type ReactNode } from 'react'
import { PencilIcon, Trash2Icon } from 'lucide-react'
import { Menu, type MenuEntry } from '@/ui/Menu'
import { useIsPhone } from '@/ui/hooks/useMediaQuery'
import { RESTING, turned } from '@/ui/schedule/wheel'
import type { Occurrence } from '../engine/occurrence'
import { mayChange } from '../state/forward'
import { draftFromOccurrence } from '../state/editorDraft'
import { useEnv } from '../state/env'
import { stepAnchor } from '../state/range'
import type { ViewAction, ViewState } from '../state/viewState'
import { eventEntries } from '../ui/eventEntries'
import type { createActions } from './pageActions'
import type { CalendarModel } from './useCalendarModel'

type Props = { view: ViewState; dispatch: Dispatch<ViewAction>; model: CalendarModel; actions: ReturnType<typeof createActions>; onCheck: (key: string) => void; children: ReactNode }

type Asked = { id: string; x: number; y: number }

const ENTRY = '[data-occ], [data-listed]'

function entryAt(event: MouseEvent<HTMLElement>): string | null {
  const under = [event.target, ...document.elementsFromPoint(event.clientX, event.clientY)]
  for (const element of under) {
    const entry = element instanceof Element && event.currentTarget.contains(element) ? element.closest(ENTRY) : null
    if (entry) return entry.getAttribute('data-occ') ?? entry.getAttribute('data-listed')
  }
  return null
}

function isHeldByFinger({ nativeEvent, target }: MouseEvent<HTMLElement>): boolean {
  return nativeEvent instanceof PointerEvent && nativeEvent.pointerType === 'touch' && target instanceof Element && target.closest('[data-occ]') !== null
}

function focusEntry(id: string): void {
  const name = CSS.escape(id)
  document.querySelector<HTMLElement>(`[data-occ="${name}"], [data-listed="${name}"]`)?.focus({ preventScroll: true })
}

export function GridGestures({ view, dispatch, model, actions, onCheck, children }: Props) {
  const env = useEnv()
  const { t } = env
  const phone = useIsPhone()
  const areaRef = useRef<HTMLDivElement>(null)
  const memory = useRef(RESTING)
  const [asked, setAsked] = useState<Asked | null>(null)
  const isMonth = view.view === 'month' && !phone
  const turn = useEffectEvent((event: WheelEvent) => {
    const next = turned(memory.current, { deltaX: event.deltaX, deltaY: event.deltaMode === 0 ? event.deltaY : event.deltaY * 40, at: event.timeStamp, ctrlKey: event.ctrlKey })
    memory.current = next.memory
    if (next.step !== 0) dispatch({ type: 'goto', day: stepAnchor('month', view.anchorDay, next.step) })
  })
  useEffect(() => {
    const area = areaRef.current
    if (!area || !isMonth) return
    const listen = (event: WheelEvent) => turn(event)
    area.addEventListener('wheel', listen, { passive: true })
    return () => area.removeEventListener('wheel', listen)
  }, [isMonth])
  const canEdit = (occurrence: Occurrence) => model.editableCalendars.has(occurrence.calendarId)
  const edit = (occurrence: Occurrence) => dispatch({ type: 'editor', value: draftFromOccurrence(occurrence, env.displayZone) })
  const entriesFor = (occurrence: Occurrence): MenuEntry[] => {
    const mayEdit = canEdit(occurrence)
    const more = eventEntries(env, { occurrence, calendars: model.state.calendars, canEdit: mayEdit, onCopy: (calendarId) => actions.duplicate(occurrence, calendarId), onColor: (color) => actions.requestEdit('edited', occurrence, { color }), onForward: () => dispatch({ type: 'forwarding', value: occurrence.id }), onWrite: () => dispatch({ type: 'writing', value: occurrence.id }) })
    return [
      ...(mayEdit && mayChange(occurrence) ? [{ id: 'edit', label: t('cal.edit'), icon: PencilIcon, onSelect: () => edit(occurrence) }] : []),
      ...more,
      ...(mayEdit ? [{ id: 'delete', label: t('cal.delete'), icon: Trash2Icon, danger: true, onSelect: () => actions.requestDelete(occurrence) }] : []),
    ]
  }
  const occurrence = asked ? model.occurrenceMap.get(asked.id) : undefined
  return (
    <div
      ref={areaRef}
      className="h-full"
      onClick={(event) => {
        const key = event.target instanceof Element ? event.target.closest('[data-check]')?.closest('[data-occ]')?.getAttribute('data-occ') : null
        if (key) onCheck(key)
      }}
      onContextMenu={(event) => {
        if (isHeldByFinger(event)) {
          event.preventDefault()
          return
        }
        const id = entryAt(event)
        const found = id === null ? undefined : model.occurrenceMap.get(id)
        if (id === null || !found || entriesFor(found).length === 0) return
        event.preventDefault()
        if (view.popover) dispatch({ type: 'popover', value: null })
        dispatch({ type: 'select', id })
        setAsked({ id, x: event.clientX, y: event.clientY })
      }}
      onDoubleClick={(event) => {
        const found = model.occurrenceMap.get(entryAt(event) ?? '')
        if (found && canEdit(found) && mayChange(found)) edit(found)
      }}
    >
      {children}
      {asked && occurrence ? (
        <Menu
          key={`${asked.id}:${asked.x}:${asked.y}`}
          open
          restoreFocus={false}
          onOpenChange={(open) => {
            if (open) return
            setAsked(null)
            focusEntry(asked.id)
          }}
          trigger={<button type="button" tabIndex={-1} aria-label={t('cal.more')} className="pointer-events-none fixed size-0" style={{ left: asked.x, top: asked.y }} />}
          entries={entriesFor(occurrence)}
        />
      ) : null}
    </div>
  )
}
