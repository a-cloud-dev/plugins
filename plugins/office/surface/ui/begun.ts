import { useEffect, useRef, useState } from 'react'
import type { Session } from '../core/session.ts'

export type Begun = { text: string; round: number }

type Place = { gone: boolean }

const CALM_MS = 400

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
  const last = useRef({ round, at: 0 })
  useEffect(() => {
    const before = last.current
    last.current = { round, at: Date.now() }
    if (round === null) return setHeld(null)
    let isLeft = false
    const ask = () => void session.ask<Held>('surface.held').then((found) => isLeft || setHeld(found))
    const isWriting = before.round === round && last.current.at - before.at < CALM_MS
    const waiting = setTimeout(ask, isWriting ? CALM_MS : 0)
    return () => {
      isLeft = true
      clearTimeout(waiting)
    }
  }, [session, round, drawn])
  return held
}
