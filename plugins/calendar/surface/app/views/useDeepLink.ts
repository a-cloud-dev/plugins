import { useEffect, useState, type Dispatch } from 'react'
import type { Task } from '@/host/api'
import { follow as tellFrame, hear } from '@/host/link'
import { besideEntry } from '@/ui/schedule/beside'
import type { Occurrence } from '../engine/occurrence'
import { dayNumberOf, zoneTable } from '../engine/time'
import { draftFromOccurrence } from '../state/editorDraft'
import type { ViewAction } from '../state/viewState'
import { viewNamed } from './useCommands'

type Wanted = { uid: string; day: number | null; isEdited: boolean }
type Params = {
  path: string
  zone: string
  occurrences: readonly Occurrence[]
  tasks: ReadonlyMap<string, Task>
  dispatch: Dispatch<ViewAction>
  centre: () => { x: number; y: number }
  create: (title: string) => void
  findTime: () => void
  side: () => void
  settings: () => void
  reveal: (uid: string) => void
}

function dayOf(seconds: string | null, zone: string): number | null {
  const instant = Number(seconds)
  return seconds === null || !Number.isFinite(instant) ? null : dayNumberOf(zoneTable(zone).instantToLocal(instant * 1000))
}

export function useDeepLink({ path, zone, occurrences, tasks, dispatch, centre, create, findTime, side, settings, reveal }: Params): (uid: string, day: number | null) => void {
  const [wanted, setWanted] = useState<Wanted | null>(null)
  const open = (uid: string, day: number | null, isEdited = false) => {
    if (day !== null) dispatch({ type: 'goto', day })
    setWanted({ uid, day, isEdited })
  }
  const follow = (address: string) => {
    const params = new URL(address, 'http://local').searchParams
    const uid = params.get('event')
    const day = dayOf(params.get('at'), zone)
    if (params.get('new') === '1') create(params.get('title') ?? '')
    if (params.has('find')) findTime()
    if (params.has('side')) side()
    if (params.has('settings')) settings()
    const view = viewNamed(params.get('view'))
    if (view) dispatch({ type: 'view', view })
    const wish = params.get('do')
    const words = params.get('q')
    if (words) tellFrame('search', { text: words, isEntered: true })
    const managed = params.get('manage')
    if (managed) requestAnimationFrame(() => tellFrame('manage', { what: managed, calendar: params.get('calendar') }))
    if (wish) tellFrame('command', { id: wish })
    if (uid) open(uid, day, params.has('edit'))
    else if (day !== null) dispatch({ type: 'goto', day })
  }
  useEffect(() => follow(path), [])
  useEffect(() => hear<{ path: string }>('open', (link) => follow(link.path)))
  useEffect(() => {
    if (!wanted) return
    const task = [...tasks].find(([, { uid }]) => uid === wanted.uid)
    if (task) {
      setWanted(null)
      dispatch({ type: 'tasks', value: { open: true, chosen: task[0] } })
      return
    }
    const same = occurrences.filter((occurrence) => occurrence.source.uid === wanted.uid)
    const found = same.find((occurrence) => wanted.day === null || (occurrence.startDay <= wanted.day && occurrence.endDay >= wanted.day)) ?? (wanted.day === null ? same[0] : undefined)
    if (!found) return reveal(wanted.uid)
    setWanted(null)
    dispatch({ type: 'select', id: found.id })
    if (wanted.isEdited) {
      dispatch({ type: 'editor', value: draftFromOccurrence(found, zone) })
      return
    }
    requestAnimationFrame(() => {
      const block = document.querySelector(`[data-occ="${CSS.escape(found.id)}"]`)
      block?.scrollIntoView({ block: 'center' })
      dispatch({ type: 'popover', value: { occurrenceId: found.id, ...besideEntry(block, centre(), window.innerWidth) } })
    })
  }, [wanted, occurrences, tasks.size])
  return open
}
