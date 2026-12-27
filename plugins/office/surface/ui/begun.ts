import { useEffect, useState } from 'react'
import type { Session } from '../core/session.ts'

export type Begun = { text: string; round: number }

type Place = { gone: boolean }

export function begin(session: Session, before: Begun | null): Begun {
  if (before?.text.trim()) return before
  return moveHere(session, before ?? { text: '', round: 0 })
}

export function moveHere(session: Session, { text, round }: Begun): Begun {
  void session.run('surface.hold')
  return { text, round: round + 1 }
}

export function useBegun<Held extends Place>(session: Session, begun: Begun | null, drawn: unknown): Held | null {
  const [held, setHeld] = useState<Held | null>(null)
  const round = begun?.round ?? null
  useEffect(() => {
    if (round === null) return setHeld(null)
    let isLeft = false
    void session.ask<Held>('surface.held').then((found) => isLeft || setHeld(found))
    return () => void (isLeft = true)
  }, [session, round, drawn])
  return held
}
