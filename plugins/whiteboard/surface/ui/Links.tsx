import { useLayoutEffect, useRef } from 'react'
import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'
import { toScreen } from '../draw/view.ts'
import { opensOf } from '../model/check.ts'
import type { Session } from '../tools/session.ts'
import { nameOf } from './Outline.tsx'
import { Sign } from './Sign.tsx'

const HIDDEN = 40
const MOST = 400

export function Links({ session }: { session: Session }) {
  const say = useWords()
  const { area, board, stage, drawn } = session
  useStore(session.editor.store, (state) => state.turn)
  const list = useRef<HTMLUListElement>(null)
  const linked = board
    .all()
    .flatMap((thing) => (opensOf(thing.link) ? [{ thing, address: opensOf(thing.link) ?? '' }] : []))
    .slice(0, MOST)
  useLayoutEffect(() => {
    const place = (): void => {
      linked.forEach(({ thing: { id } }, at) => {
        const [element, thing] = [list.current?.children[at], stage.find(id)]
        if (!(element instanceof HTMLElement) || !thing) return
        const rect = stage.bounds(thing)
        const { x, y } = toScreen({ x: rect.x, y: rect.y + rect.h }, stage.view)
        element.hidden = x < -HIDDEN || y < -HIDDEN || x > stage.w + HIDDEN || y > stage.h + HIDDEN
        element.style.transform = `translate(${Math.round(x)}px, ${Math.round(y)}px)`
      })
    }
    place()
    drawn.add(place)
    return () => void drawn.delete(place)
  })
  if (linked.length === 0) return null
  return (
    <ul ref={list} className="pins" aria-label={say(['Links', 'Links'])}>
      {linked.map(({ thing, address }) => {
        const name = nameOf(thing, say)
        return (
          <li key={thing.id}>
            <button type="button" className="linked" title={address} aria-label={say([`Open the link of ${name}: ${address}`, `Link von ${name} öffnen: ${address}`])} onClick={() => void area.open(address).catch(() => session.tell('unopened'))}>
              <Sign name="link" size={14} />
            </button>
          </li>
        )
      })}
    </ul>
  )
}
