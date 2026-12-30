import { useLayoutEffect, useRef, useState } from 'react'
import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'
import { toScreen } from '../draw/view.ts'
import { spent } from '../tools/meeting.ts'
import type { Session } from '../tools/session.ts'
import { nameOf } from './Outline.tsx'

const HIDDEN = 60
const MOST = 400
const ROOMY = { touch: 130, mouse: 90 }

export function Votes({ session }: { session: Session }) {
  const say = useWords()
  const { meeting, stage, board, drawn } = session
  const voting = useStore(meeting.store, (state) => state.voting)
  useStore(session.editor.store, (state) => state.turn)
  const [isSmall, setSmall] = useState(false)
  const list = useRef<HTMLDivElement>(null)
  const ids = (voting?.isOpen ? voting.things : [...(voting?.results.keys() ?? [])]).filter((id) => board.get(id)).slice(0, MOST)
  useLayoutEffect(() => {
    const least = ids.reduce((small, id) => Math.min(small, stage.find(id)?.w ?? small), Infinity)
    const place = (): void => {
      meeting.isSmall = least * stage.view.zoom < (session.pointer.isTouch ? ROOMY.touch : ROOMY.mouse)
      setSmall(meeting.isSmall)
      ids.forEach((id, at) => {
        const [element, thing] = [list.current?.children[at], stage.find(id)]
        if (!(element instanceof HTMLElement) || !thing) return
        const rect = stage.bounds(thing)
        const { x, y } = toScreen({ x: rect.x + rect.w, y: rect.y }, stage.view)
        element.hidden = x < -HIDDEN || y < -HIDDEN || x > stage.w + HIDDEN || y > stage.h + HIDDEN
        element.style.transform = `translate(${Math.round(x)}px, ${Math.round(y)}px)`
      })
    }
    place()
    drawn.add(place)
    return () => void drawn.delete(place)
  })
  if (!voting) return null
  const left = voting.each - spent(voting)
  return (
    <div ref={list} className={isSmall ? 'votes small' : 'votes'} role="group" aria-label={say(['Votes', 'Stimmen'])}>
      {ids.map((id) => {
        const thing = board.get(id)
        const name = thing ? nameOf(thing, say) : ''
        const count = (voting.isOpen ? voting.mine : voting.results).get(id) ?? 0
        if (!voting.isOpen)
          return (
            <div key={id}>
              <span className="vote result" role="img" aria-label={say([`${name}: ${count} votes`, `${name}: ${count} Stimmen`])}>
                {count}
              </span>
            </div>
          )
        if (isSmall)
          return (
            <div key={id}>
              {count > 0 || left > 0 ? (
                <button type="button" className={count > 0 ? 'vote mine' : 'vote'} aria-pressed={count > 0} aria-label={say([`Vote for ${name}`, `Stimme für ${name}`])} onClick={() => meeting.turn(id)}>
                  {count > 0 ? count : '+'}
                </button>
              ) : null}
            </div>
          )
        return (
          <div key={id}>
            <span className="vote">
              {count > 0 ? (
                <button type="button" aria-label={say([`Take one vote back from ${name}`, `Eine Stimme zurücknehmen von ${name}`])} onClick={() => meeting.give(id, -1)}>
                  −
                </button>
              ) : null}
              {count > 0 ? <b>{count}</b> : null}
              {left > 0 ? (
                <button type="button" aria-label={say([`Give a vote to ${name}`, `Eine Stimme geben für ${name}`])} onClick={() => meeting.give(id, 1)}>
                  +
                </button>
              ) : null}
            </span>
          </div>
        )
      })}
    </div>
  )
}
