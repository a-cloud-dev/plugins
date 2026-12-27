import { useLayoutEffect, useRef, useState, type ReactNode } from 'react'
import { beside } from './beside.ts'
import type { Stage } from './stage.ts'
import { useStageMoves } from './ThingFrame.tsx'
import type { Frame } from './types.ts'

type Props = { stage: Stage; frame: Frame; under: boolean; name: string; told?: boolean; children: ReactNode }

export function Card({ stage, frame, under, name, told, children }: Props) {
  const card = useRef<HTMLDivElement>(null)
  const [[width, height], setSize] = useState<readonly [number, number]>([0, 0])
  useStageMoves(stage)
  useLayoutEffect(() => {
    const { offsetWidth = 0, offsetHeight = 0 } = card.current ?? {}
    if (offsetWidth !== width || offsetHeight !== height) setSize([offsetWidth, offsetHeight])
  })
  const at = stage.framed(frame)
  const room = stage.lens()?.size
  if (!at || !room) return null
  return (
    <div ref={card} className={name} role={told ? 'status' : undefined} style={beside(at, room, [width, height], under)}>
      {children}
    </div>
  )
}
