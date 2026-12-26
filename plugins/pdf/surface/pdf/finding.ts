import { useEffect, useRef } from 'react'
import { useSession, type Host, type Resume, type Searching } from './host.ts'
import type { Hit } from './model.ts'

const REST_MS = 50

export function nextAfter(hits: readonly Hit[], { page, nth }: NonNullable<Resume>): number {
  let on = 0
  return hits.findIndex((hit) => hit.page > page || (hit.page === page && on++ >= nth))
}

const later = (a: Hit, b: Hit): number => a.page - b.page

export function showHit({ frame, go }: Host, at: number): void {
  const { search } = frame.get()
  const hit = search.hits[at]
  if (!hit) return
  frame.set({ search: { ...search, at } })
  go(hit.boxes[0] ? { page: hit.page, box: hit.boxes[0] } : { page: hit.page })
}

export function step(host: Host, way: 1 | -1): void {
  const { hits, at } = host.frame.get().search
  if (hits.length > 0) showHit(host, (at + way + hits.length) % hits.length)
}

const nthOf = (hits: readonly Hit[], at: number): Resume => {
  const hit = hits[at]
  return hit ? { page: hit.page, nth: hits.slice(0, at).filter(({ page }) => page === hit.page).length, quiet: true } : null
}

export function useFinding(host: Host, search: Searching): void {
  const { words, exact, whole, open } = search
  const changes = useSession((state) => state.every)
  const stamps = useSession((state) => state.stamps)
  const asked = useRef('')
  useEffect(() => {
    const { frame, session } = host
    const change = (part: Partial<Searching>) => frame.set({ search: { ...frame.get().search, ...part } })
    const query = JSON.stringify([open, words, exact, whole])
    const { hits, at, resume } = frame.get().search
    const goal = asked.current === query ? (resume ?? nthOf(hits, at)) : null
    asked.current = query
    if (!open || words.trim() === '') return change({ hits: [], at: -1, done: 0, running: false, resume: null })
    let gone = false
    const from = goal?.page ?? frame.get().page
    change({ resume: goal })
    const first = (all: Hit[], done: boolean): void => {
      if (frame.get().search.at >= 0 || all.length === 0) return
      const next = goal ? nextAfter(all, goal) : all.findIndex((hit) => hit.page >= from)
      if (next < 0 && goal && !done) return
      if (goal?.quiet) change({ at: Math.max(0, next) })
      else showHit(host, Math.max(0, next))
    }
    const found = (hits: Hit[], done: number) => {
      if (gone) return
      const before = frame.get().search
      const current = before.hits[before.at]
      const all = [...before.hits, ...hits].sort(later)
      change({ hits: all, done, at: current ? all.indexOf(current) : -1 })
      first(all, false)
    }
    const wait = setTimeout(() => {
      change({ hits: [], at: -1, done: 0, running: true })
      void session.find(words, { exact, whole, from }, found).then(() => {
        if (gone) return
        first(frame.get().search.hits, true)
        change({ running: false, resume: null })
      })
    }, REST_MS)
    return () => {
      gone = true
      clearTimeout(wait)
      session.stopFinding()
    }
  }, [host, words, exact, whole, open, changes, stamps])
}
