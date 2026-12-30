import { avatarLook } from '@a-cloud/ui/surface'
import { useLayoutEffect, useRef } from 'react'
import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'
import { toScreen } from '../draw/view.ts'
import type { Session } from '../tools/session.ts'
import type { Spot } from '../tools/talk.ts'
import { Sign } from './Sign.tsx'

const HIDDEN = 40

export function Pins({ session }: { session: Session }) {
  const say = useWords()
  const { talk, stage, drawn } = session
  const { pins, thread, spot } = useStore(talk.store, (state) => state)
  const list = useRef<HTMLUListElement>(null)
  const spots: readonly Spot[] = spot ? [...pins, spot] : pins
  useLayoutEffect(() => {
    const place = (): void => {
      spots.forEach((one, at) => {
        const element = list.current?.children[at]
        if (!(element instanceof HTMLElement)) return
        const { x, y } = toScreen(talk.at(one), stage.view)
        const isSeen = x > -HIDDEN && y > -HIDDEN && x < stage.w + HIDDEN && y < stage.h + HIDDEN
        element.hidden = !isSeen
        if (isSeen) element.style.transform = `translate(${Math.round(x)}px, ${Math.round(y)}px)`
      })
    }
    place()
    drawn.add(place)
    return () => void drawn.delete(place)
  }, [spots, session])
  if (spots.length === 0) return null
  return (
    <ul ref={list} className="pins" aria-label={say(['Comments', 'Kommentare'])}>
      {pins.map(({ id, author, count }) => {
        const look = avatarLook(author ?? '?')
        const name = author ?? say(['somebody who left', 'jemandem, der nicht mehr da ist'])
        const label = say([`Comment by ${name}, ${count} ${count === 1 ? 'answer' : 'answers'}`, `Kommentar von ${name}, ${count} ${count === 1 ? 'Antwort' : 'Antworten'}`])
        return (
          <li key={id}>
            <button type="button" className="pin" aria-label={label} title={label} aria-pressed={id === thread} style={{ background: look.background, color: look.color }} onClick={() => talk.open(id)}>
              {look.initials}
              {count > 0 ? <i>{count}</i> : null}
            </button>
          </li>
        )
      })}
      {spot ? (
        <li key="new" aria-hidden>
          <span className="pin new">
            <Sign name="comment" size={16} />
          </span>
        </li>
      ) : null}
    </ul>
  )
}
