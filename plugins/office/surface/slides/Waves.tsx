import { useEffect, useState } from 'react'
import { wave } from '../ui/wave.ts'
import { onScreen, type Lens } from './lens.ts'
import type { Model } from './model.ts'
import type { Quad } from './types.ts'

export function Waves({ model, lens }: { model: Model; lens: Lens }) {
  const { session, state } = model
  const [quads, setQuads] = useState<readonly Quad[]>([])
  useEffect(() => {
    let here = true
    void session.ask<Quad[]>('spell.waves').then((list) => here && setQuads(list ?? []))
    return () => {
      here = false
    }
  }, [session, state.view])
  return (
    <svg className="overlay waves" width={lens.width} height={lens.height} aria-hidden>
      {quads.map((quad, index) => {
        const [, , right, left] = quad
        return left && right ? <path key={index} className="wave" d={wave(onScreen(lens, left), onScreen(lens, right))} /> : null
      })}
    </svg>
  )
}
