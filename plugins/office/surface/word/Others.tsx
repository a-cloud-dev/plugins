import { useEffect, type RefObject } from 'react'
import { useStore } from '../core/store.ts'
import { toned } from '../ui/tones.ts'
import type { Placed } from './places.ts'
import type { Box, View, WordSession } from './session.ts'

type Place = { caret: View['caret']; marked: readonly Box[] }
type Props = { session: WordSession; area: RefObject<HTMLDivElement | null>; styled: (box: Box) => { left: number; top: number; width: number; height: number } | null; placed: readonly Placed[]; isSeen: (box: Box) => boolean }

const caretBox = ([page, x, top, height]: NonNullable<View['caret']>): Box => [page, x, top, 0, height]

export function Others({ session, area, styled, placed, isSeen }: Props) {
  const { others, toward } = useStore(session.near, (near) => near)
  const places = others.flatMap(({ id, name, tone, place }) => (place ? [{ id, name, tone, place: place as Place }] : []))
  useEffect(() => {
    if (!toward) return
    const caret = places.find(({ id }) => id === toward)?.place.caret
    const at = caret && styled(caretBox(caret))
    if (at && area.current) area.current.scrollTop = at.top - area.current.clientHeight / 3
    session.near.set({ toward: null })
  }, [toward, placed])
  return places.map(({ id, name, tone, place }) => {
    const caret = place.caret && styled(caretBox(place.caret))
    return (
      <div key={id} className="other" style={toned(tone)}>
        {place.marked.map((box, index) => {
          const style = isSeen(box) && styled(box)
          return style ? <i key={index} className="held" style={style} /> : null
        })}
        {caret ? (
          <i className="stands" style={{ left: caret.left, top: caret.top, height: caret.height }}>
            <span key={`${caret.left}:${caret.top}`}>{name}</span>
          </i>
        ) : null}
      </div>
    )
  })
}
