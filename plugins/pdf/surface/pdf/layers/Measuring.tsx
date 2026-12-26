import { Check, Undo2 } from 'lucide-react'
import { useWords } from '../../core/words.ts'
import { IconButton } from '../../ui/Button.tsx'
import { useFrame, useHost, useSession } from '../host.ts'
import { backOne, endPath, LEAST_POINTS, MEASURES, planOf, readingOf } from '../measuring.ts'
import { pathOf } from '../Sheet.tsx'

export function Measuring({ page, scale }: { page: number; scale: number }) {
  const host = useHost()
  const say = useWords()
  const path = useFrame((frame) => (frame.path?.page === page ? frame.path : null))
  const tool = useFrame((frame) => frame.tool)
  const color = useFrame((frame) => frame.looks.measure.color)
  const habits = useFrame((frame) => frame.habits)
  const wide = useSession(({ view }) => view.pages[page]?.width ?? 0) * scale
  if (!path || !MEASURES.has(tool)) return null
  const { points, at, jumped } = path
  const all = at ? [...points, at] : points
  const drawn = all.map(([x, y]) => [x * scale, y * scale] as const)
  const end = drawn.at(-1)
  const several = tool === 'perimeter' || tool === 'area'
  return (
    <>
      <svg className="live measuring" aria-hidden>
        <path d={`${pathOf(drawn)}${tool === 'area' && all.length > 2 ? 'Z' : ''}`} stroke={color} strokeWidth={2} fill={tool === 'area' && all.length > 2 ? color : 'none'} fillOpacity={0.12} strokeLinejoin="round" />
        {drawn.map(([x, y], index) => (
          <circle key={index} cx={x} cy={y} r={index === points.length ? (jumped ? 6 : 3) : 4} fill={index === points.length && jumped ? 'none' : color} stroke={color} strokeWidth={2} />
        ))}
      </svg>
      {end && points.length > 0 ? (
        <div className={`mini reading-of ${end[0] > wide / 2 ? 'before' : ''}`} style={{ left: end[0], top: end[1] + 14 }}>
          <output>{tool === 'gauge' ? say(['Known distance', 'Bekannte Strecke']) : readingOf(tool, all, planOf({ habits }), say)}</output>
          {several && points.length >= (LEAST_POINTS[tool] ?? 2) ? <IconButton icon={Check} words={['Finish', 'Fertig']} keys="Enter" onPress={() => void endPath(host, say)} /> : null}
          {several ? <IconButton icon={Undo2} words={['Take back the last point', 'Letzten Punkt zurücknehmen']} keys="Backspace" onPress={() => backOne(host)} /> : null}
        </div>
      ) : null}
    </>
  )
}
