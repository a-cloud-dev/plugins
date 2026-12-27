import { useEffect, useState } from 'react'
import { call } from '@/host/link'
import { having, listOf } from '@/host/shape'
import { isAbout, termsOf } from '../engine/matching'
import type { CalendarEvent } from '../engine/model'
import { byNearness } from '../engine/nearest'
import type { Occurrence } from '../engine/occurrence'
import type { CalendarEnv } from './env'

const SHORTEST = 2
const MOST_HITS = 50

export type Found = { text: string; hits: Occurrence[] }

export const isSearched = (text: string): boolean => text.trim().length >= SHORTEST

export function useFound(text: string, { now, displayZone, myAddresses }: Pick<CalendarEnv, 'now' | 'displayZone' | 'myAddresses'>): Found | null {
  const [found, setFound] = useState<Found | null>(null)
  useEffect(() => {
    if (!isSearched(text)) return setFound(null)
    let isLatest = true
    const terms = termsOf(text)
    const show = (events: CalendarEvent[]) => isLatest && setFound({ text, hits: byNearness(events, now, { displayZone, myAddresses }, (one) => isAbout(one.fields, terms)).slice(0, MOST_HITS) })
    call('get', `/search?${new URLSearchParams({ q: text }).toString()}`, listOf(having<CalendarEvent>('id', 'uid'))).then(show, () => show([]))
    return () => {
      isLatest = false
    }
  }, [text])
  return found
}
