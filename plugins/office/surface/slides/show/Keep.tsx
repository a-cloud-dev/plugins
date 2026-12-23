import { useWords } from '../../core/words.ts'
import type { Params } from '../../core/session.ts'
import type { Mods, SlidesSession } from '../session.ts'
import type { Stroke, Strokes } from './ink.tsx'

type Step = readonly [string, Params]

const PLAIN: Mods = { shift: false, alt: false, cmd: false }

function stepsOf({ colour, width, faint, points }: Stroke, [wide, high]: readonly [number, number]): readonly Step[] {
  const [r, g, b] = [1, 3, 5].map((at) => Number.parseInt(colour.slice(at, at + 2), 16))
  const color = { r, g, b, a: faint ? 110 : 255 }
  const at = points.map(([x, y]) => ({ x: x * wide, y: y * high, mods: PLAIN, tol: 1 }))
  const events = [{ ...at[0], kind: 'down' }, ...at.slice(1).map((point) => ({ ...point, kind: 'drag' })), { ...at.at(-1), kind: 'up' }]
  return [
    ['office.tool', { tool: { kind: 'ink', mode: faint ? 'highlighter' : 'pen', width: width * wide, color } }],
    ['office.point', { events }],
  ]
}

export function inkSteps(strokes: Strokes, size: readonly [number, number]): readonly Step[] {
  const drawn = [...strokes].filter(([, list]) => list.length)
  const steps = drawn.flatMap(([index, list]): readonly Step[] => [['slide.go', { index }], ...list.flatMap((stroke) => stepsOf(stroke, size))])
  return [...steps, ['office.tool', { tool: { kind: 'select' } }]]
}

export const keepInk = (session: SlidesSession, strokes: Strokes, size: readonly [number, number]): Promise<unknown> => session.together(inkSteps(strokes, size))

export function KeepInk({ onKeep, onDrop }: { onKeep: () => void; onDrop: () => void }) {
  const say = useWords()
  return (
    <div className="keep" role="alertdialog" aria-labelledby="keep-ink">
      <p id="keep-ink">{say(['Keep what you drew on the slides?', 'Deine Zeichnungen auf den Folien behalten?'])}</p>
      <button type="button" autoFocus onClick={onKeep}>
        {say(['Keep', 'Behalten'])}
      </button>
      <button type="button" onClick={onDrop}>
        {say(['Discard', 'Verwerfen'])}
      </button>
    </div>
  )
}
