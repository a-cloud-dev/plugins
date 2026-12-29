import { useEffect, useRef, useState, useVisit } from '@a-cloud/ui'

const PAUSE = 200

export function addressOf(base: string, filter: Record<string, string>): string {
  const set = Object.entries(filter).filter(([, value]) => value !== '')
  return set.length === 0 ? base : `${base}?${set.map(([key, value]) => `${key}=${encodeURIComponent(value)}`).join('&')}`
}

export function useFilter<F extends Record<string, string>>(base: string, filter: F, only: string[]) {
  const visit = useVisit()
  const [asked, setAsked] = useState(filter)
  const shown = useRef(filter)
  const path = addressOf(base, asked)
  useEffect(() => {
    if (asked === shown.current) return undefined
    const timer = setTimeout(() => {
      shown.current = asked
      void visit('get', path, undefined, { only, background: true })
    }, PAUSE)
    return () => clearTimeout(timer)
  }, [asked])
  return { asked, path, change: (changes: Partial<F>) => setAsked({ ...asked, page: '', ...changes }) }
}
