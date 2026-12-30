import { Icon, type IconName } from '@a-cloud/ui/surface-react'
import { ArrowUpRight, Circle, CornerDownRight, Diamond, Eraser, Frame, Hand, Hexagon, LayoutGrid, Maximize, Minus, MousePointer2, MoveRight, Pause, PenLine, Spline, Square, SquareRoundCorner, Star, Triangle, type LucideIcon } from 'lucide-react'
import type { ReactElement } from 'react'

function Slant(): ReactElement {
  return <path d="M7 5h14l-4 14H3z" />
}

const DRAWN = { pointer: MousePointer2, hand: Hand, pen: PenLine, eraser: Eraser, frame: Frame, arrow: ArrowUpRight, line: Minus, rect: Square, round: SquareRoundCorner, oval: Circle, diamond: Diamond, triangle: Triangle, hexagon: Hexagon, star: Star, curved: Spline, elbow: CornerDownRight, straight: MoveRight, whole: Maximize, pause: Pause, tiles: LayoutGrid } satisfies Record<string, LucideIcon>
export type Mark = keyof typeof DRAWN | 'slant' | IconName

const isDrawn = (name: Mark): name is keyof typeof DRAWN => name in DRAWN

export function Sign({ name, size = 18 }: { name: Mark; size?: number }) {
  if (name === 'slant')
    return (
      <svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth={1.75} strokeLinejoin="round" aria-hidden>
        <Slant />
      </svg>
    )
  if (!isDrawn(name)) return <Icon name={name} size={size} />
  const Drawn = DRAWN[name]
  return <Drawn size={size} strokeWidth={1.75} aria-hidden />
}
