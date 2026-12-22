import { useRef, type Dispatch } from 'react'
import { router } from '@inertiajs/react'
import { useLoadOnChange } from '@/ui/hooks/useLoadOnChange'
import { dayOfYmd } from '../engine/time'
import type { Occurrence } from '../engine/occurrence'
import type { ViewAction } from '../state/viewState'

type Params = {
  url: string
  occurrences: readonly Occurrence[]
  rangeKey: string
  dispatch: Dispatch<ViewAction>
  centre: () => { x: number; y: number }
}

const ISO_DAY = /^(\d{4})-(\d{2})-(\d{2})$/

export function useDeepLink({ url, occurrences, rangeKey, dispatch, centre }: Params): void {
  const params = new URL(url, 'http://local').searchParams
  const uid = params.get('event')
  const day = params.get('day')
  const waiting = useRef<{ uid: string; day: number | null } | null>(null)
  useLoadOnChange(`${uid ?? ''}|${day ?? ''}`, () => {
    if (!uid && !day) return
    const match = ISO_DAY.exec(day ?? '')
    const target = match ? dayOfYmd(Number(match[1]), Number(match[2]), Number(match[3])) : null
    if (target !== null) dispatch({ type: 'goto', day: target })
    if (uid) waiting.current = { uid, day: target }
    else router.replace({ url: '/calendar', preserveState: true })
  })
  useLoadOnChange(`${occurrences.length}:${rangeKey}:${uid ?? ''}`, () => {
    const wanted = waiting.current
    if (!wanted) return
    const found = occurrences.find((o) => o.source.uid === wanted.uid && (wanted.day === null || (o.startDay <= wanted.day && o.endDay > wanted.day))) ?? occurrences.find((o) => o.source.uid === wanted.uid)
    if (!found) return
    waiting.current = null
    dispatch({ type: 'select', id: found.id })
    dispatch({ type: 'popover', value: { occurrenceId: found.id, ...centre() } })
    router.replace({ url: '/calendar', preserveState: true })
  })
}
