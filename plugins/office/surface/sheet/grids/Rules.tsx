import { useWords, type Words } from '../../core/words.ts'
import { drawIcon } from '../draw/marks.ts'

type Choose = (rule: Record<string, unknown>) => void

const BARS: readonly (readonly [string, Words])[] = [
  ['#638EC6', ['Blue', 'Blau']],
  ['#63C384', ['Green', 'Grün']],
  ['#FF555A', ['Red', 'Rot']],
  ['#FFB628', ['Orange', 'Orange']],
  ['#008AEF', ['Light blue', 'Hellblau']],
  ['#D6007B', ['Purple', 'Violett']],
]

const SCALES: readonly (readonly string[])[] = [
  ['#F8696B', '#FFEB84', '#63BE7B'],
  ['#63BE7B', '#FFEB84', '#F8696B'],
  ['#F8696B', '#FFFFFF', '#63BE7B'],
  ['#5A8AC6', '#FFFFFF', '#F8696B'],
  ['#FFFFFF', '#F8696B'],
  ['#FFFFFF', '#63BE7B'],
]

const ICONS: readonly (readonly [set: string, count: number, words: Words])[] = [
  ['3Arrows', 3, ['Three arrows', 'Drei Pfeile']],
  ['4Arrows', 4, ['Four arrows', 'Vier Pfeile']],
  ['5Arrows', 5, ['Five arrows', 'Fünf Pfeile']],
  ['3TrafficLights1', 3, ['Traffic lights', 'Ampeln']],
  ['3Symbols', 3, ['Symbols', 'Symbole']],
  ['3Flags', 3, ['Flags', 'Flaggen']],
  ['5Rating', 5, ['Ratings', 'Bewertungen']],
  ['5Quarters', 5, ['Quarters', 'Viertel']],
]

export const BarGrid = ({ onChoose }: { onChoose: Choose }) => {
  const say = useWords()
  return (
    <div className="rule-grid">
      {BARS.map(([color, words]) => (
        <button key={color} type="button" role="menuitem" title={say(words)} aria-label={say([`${words[0]} data bar`, `Datenbalken ${words[1]}`])} onClick={() => onChoose({ type: 'dataBar', color })}>
          {[80, 45, 62].map((width) => (
            <i key={width} style={{ width: `${width}%`, background: `linear-gradient(90deg, ${color}, color-mix(in srgb, ${color} 35%, transparent))` }} />
          ))}
        </button>
      ))}
    </div>
  )
}

export const ScaleGrid = ({ onChoose }: { onChoose: Choose }) => {
  const say = useWords()
  return (
    <div className="rule-grid">
      {SCALES.map((colors, at) => (
        <button key={at} type="button" role="menuitem" aria-label={say([`Colour scale ${at + 1}`, `Farbskala ${at + 1}`])} onClick={() => onChoose({ type: 'colorScale', colors })}>
          {colors.map((color) => (
            <i key={color} style={{ background: color }} />
          ))}
        </button>
      ))}
    </div>
  )
}

const iconsOf = (set: string, count: number) => (canvas: HTMLCanvasElement | null) => {
  const pen = canvas?.getContext('2d')
  if (!pen) return
  pen.setTransform(2, 0, 0, 2, 0, 0)
  pen.clearRect(0, 0, 90, 16)
  for (let at = 0; at < count; at += 1) drawIcon(pen, set, count - 1 - at, at * 17, 1, 14)
}

export const IconSets = ({ onChoose }: { onChoose: Choose }) => {
  const say = useWords()
  return (
    <div className="rule-grid icons">
      {ICONS.map(([set, count, words]) => (
        <button key={set} type="button" role="menuitem" title={say(words)} aria-label={say(words)} onClick={() => onChoose({ type: 'iconSet', set })}>
          <canvas ref={iconsOf(set, count)} width={180} height={32} style={{ width: 90, height: 16 }} />
        </button>
      ))}
    </div>
  )
}
