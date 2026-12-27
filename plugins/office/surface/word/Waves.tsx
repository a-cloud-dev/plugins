import { useEffect, useState } from 'react'
import { useStore } from '../core/store.ts'
import { wave } from '../ui/wave.ts'
import type { Box, WordSession } from './session.ts'

type Style = { left: number; top: number; width: number; height: number }

export function Waves({ session, first, last, styled }: { session: WordSession; first: number; last: number; styled: (box: Box) => Style | null }) {
  const view = useStore(session.store, (state) => state.view)
  const [boxes, setBoxes] = useState<readonly Box[]>([])
  useEffect(() => {
    let here = true
    void session.ask<Box[]>('spell.waves', { first, last }).then((list) => here && setBoxes(list ?? []))
    return () => {
      here = false
    }
  }, [session, view, first, last])
  return boxes.map((box, index) => {
    const style = styled(box)
    return style ? (
      <svg key={index} className="wave" style={style} aria-hidden>
        <path d={wave([0, style.height], [style.width, style.height])} />
      </svg>
    ) : null
  })
}
