import { useEffect, useState } from 'react'
import { useWords } from '../core/words.ts'
import { Card } from './Card.tsx'
import type { Model } from './model.ts'
import { because, culprit, type Reason } from './reasons.ts'
import type { Stage } from './stage.ts'

const REST_MS = 350

export function ErrorCard({ model, stage, onLeave }: { model: Model; stage: Stage; onLeave: () => void }) {
  const say = useWords()
  const [reason, setReason] = useState<Reason | null>(null)
  const { session, state } = model
  const { cell, revision } = state.view
  useEffect(() => {
    let here = true
    const timer = setTimeout(() => void session.ask<Reason>('surface.why').then((found) => here && setReason(found)), REST_MS)
    return () => {
      here = false
      clearTimeout(timer)
    }
  }, [session, revision])
  if (!reason) return null
  const words = because(reason)
  const place = culprit(reason)
  const go = (reference: string) => {
    void session.run('edit.goTo', { reference })
    onLeave()
  }
  return (
    <Card stage={stage} frame={cell.frame} under={cell.comment !== null} name="cell-card error-card" told>
      {reason.at ? <b>{say([`The error begins in ${reason.at}.`, `Der Fehler beginnt in ${reason.at}.`])}</b> : null}
      <p>{say(words)}</p>
      {place ? (
        <button type="button" className="link" onClick={() => go(place)}>
          {say([`Go to ${place}`, `Zu ${place} gehen`])}
        </button>
      ) : null}
    </Card>
  )
}
