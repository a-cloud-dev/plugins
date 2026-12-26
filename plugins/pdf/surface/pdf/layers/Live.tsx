import { useFrame } from '../host.ts'
import { lookOf } from '../LookPicker.tsx'
import type { Box, Point, Tool } from '../model.ts'
import { pathOf, placedStyle } from '../Sheet.tsx'

export type LiveShape = { page: number; tool: Tool; strokes: readonly (readonly Point[])[]; box: Box | null }

export function Live({ live, scale }: { live: LiveShape; scale: number }) {
  const looks = useFrame((frame) => frame.looks)
  const look = lookOf(live.tool, looks)
  if (live.tool === 'line' || live.tool === 'arrow' || live.strokes.length > 0) {
    const drawn = live.strokes.map((stroke) => pathOf(stroke.map(([x, y]) => [x * scale, y * scale] as const))).join('')
    return (
      <svg className="live" aria-hidden>
        <path d={drawn} stroke={live.tool === 'erase' ? 'var(--muted-foreground)' : look.color} strokeWidth={(live.tool === 'erase' ? 8 : (look.width ?? 2)) * scale} opacity={live.tool === 'erase' ? 0.3 : (look.opacity ?? 1)} fill="none" strokeLinecap="round" strokeLinejoin="round" />
      </svg>
    )
  }
  return live.box ? <div className={`live-box ${live.tool}`} style={{ ...placedStyle(live.box, scale), borderColor: look.color }} /> : null
}
