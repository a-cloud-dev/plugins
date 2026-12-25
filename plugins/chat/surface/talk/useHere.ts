import { useEffect, useRef } from 'react'
import type { Rail } from '../../page/shared/rail.ts'
import type { Link } from './link.ts'

export const BEAT_MS = 60_000
export const MOST_SHOWN = 200
const SIGNS = ['pointerdown', 'pointermove', 'keydown', 'wheel'] as const

export const shownOf = (rail: Rail): { room: string; presence: string }[] =>
  rail.groups.flatMap((group) => group.rows).flatMap(({ id, presence }) => (presence === undefined ? [] : [{ room: id, presence }])).slice(0, MOST_SHOWN)

export function useHere(rail: Rail, call: Link['call']) {
  const latest = useRef(rail)
  latest.current = rail
  useEffect(() => {
    let isActive = true
    let last = 0
    const beat = () => {
      last = Date.now()
      void call('/here', { active: isActive, shown: shownOf(latest.current) })
      isActive = false
    }
    const moved = () => {
      isActive = true
      if (Date.now() - last > BEAT_MS * 2) beat()
    }
    const seen = () => {
      if (document.visibilityState === 'visible' && Date.now() - last > BEAT_MS / 2) beat()
    }
    beat()
    const timer = setInterval(beat, BEAT_MS)
    for (const sign of SIGNS) addEventListener(sign, moved, { passive: true })
    document.addEventListener('visibilitychange', seen)
    return () => {
      clearInterval(timer)
      for (const sign of SIGNS) removeEventListener(sign, moved)
      document.removeEventListener('visibilitychange', seen)
    }
  }, [])
}
