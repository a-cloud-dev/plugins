import { useRef, useRemember, type Doc } from '@a-cloud/ui'

const EVERY = 1000

export type Kept = { page: number; me: string; since: string | null; title: string; doc: Doc | null; files: string[] }
export type Place = Pick<Kept, 'page' | 'me' | 'since'>

export const fits = (kept: Kept | null, place: Place): boolean => kept !== null && kept.page === place.page && kept.me === place.me && kept.since === place.since

export function useUnsent(place: Place) {
  const [kept, remember] = useRemember<Kept | null>(null, 'unsent')
  const found = useRef(fits(kept, place) ? kept : null)
  const since = useRef(place.since)
  const last = useRef(0)
  const holds = useRef(kept !== null)
  const closed = useRef(false)
  const keep = (text: Pick<Kept, 'title' | 'doc' | 'files'>, now = false) => {
    if (closed.current) return
    if (!now && Date.now() - last.current < EVERY) return
    last.current = Date.now()
    holds.current = true
    remember({ ...text, page: place.page, me: place.me, since: since.current })
  }
  const drop = () => {
    if (holds.current && !closed.current) remember(null)
    holds.current = false
  }
  const close = () => {
    closed.current = true
  }
  const saved = (at: string) => {
    since.current = at
  }
  return { found: found.current, keep, drop, close, saved }
}
