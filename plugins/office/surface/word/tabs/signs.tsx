import { createLucideIcon, type LucideIcon } from 'lucide-react'

const DOWN = { top: 7, center: 10.25, bottom: 13.5 } as const
const ACROSS = { Left: [6, 6], Center: [6.5, 8.5], Right: [7, 11] } as const

export type Down = keyof typeof DOWN
export type Across = keyof typeof ACROSS

const line = (key: string, x1: number, x2: number, y: number) => ['line', { x1, x2, y1: y, y2: y, key }] as const

export function cellSign(down: Down, across: Across): LucideIcon {
  const top = DOWN[down]
  const [long, short] = ACROSS[across]
  return createLucideIcon(`cell-${down}-${across}`, [
    ['rect', { x: 2.5, y: 2.5, width: 19, height: 19, rx: 1.5, key: 'cell' }],
    [...line('first', long, long + 11, top)],
    [...line('second', short, short + 7, top + 3.5)],
  ])
}
