import { useWords, type Words } from '../core/words.ts'
import { CLEAR, INK } from '../model/thing.ts'
import { SHADES } from '../tools/style.ts'

type Kind = 'note' | 'fill' | 'ink'
type Props = { kind: Kind; chosen: string | null; words: Words; onChoose: (colour: string) => void }

export function Swatches({ kind, chosen, words, onChoose }: Props) {
  const say = useWords()
  const plain: { colour: string; words: Words }[] = kind === 'note' ? [{ colour: '#ffffff', words: ['White', 'Weiß'] }] : kind === 'fill' ? [{ colour: CLEAR, words: ['No fill', 'Keine Füllung'] }, { colour: '#ffffff', words: ['White', 'Weiß'] }] : [{ colour: INK, words: ['Black', 'Schwarz'] }]
  const all = [...plain, ...SHADES.map((shade) => ({ colour: shade[kind], words: shade.words }))]
  return (
    <div className="swatches" role="group" aria-label={say(words)}>
      {all.map((one) => (
        <button key={one.colour} type="button" className={one.colour === CLEAR ? 'swatch clear' : one.colour === INK ? 'swatch ink' : 'swatch'} style={one.colour === CLEAR || one.colour === INK ? undefined : { background: one.colour }} aria-label={say(one.words)} title={say(one.words)} aria-pressed={one.colour === chosen} onClick={() => onChoose(one.colour)} />
      ))}
    </div>
  )
}

export function Dots({ sizes, chosen, words, onChoose }: { sizes: readonly number[]; chosen: number | null; words: Words; onChoose: (size: number) => void }) {
  const say = useWords()
  const names: readonly Words[] = [['Thin', 'Dünn'], ['Medium', 'Mittel'], ['Thick', 'Dick']]
  return (
    <div className="dots" role="group" aria-label={say(words)}>
      {sizes.map((size, at) => (
        <button key={size} type="button" className="ac-icon-button ac-large" aria-label={say(names[at] ?? words)} title={say(names[at] ?? words)} aria-pressed={size === chosen} onClick={() => onChoose(size)}>
          <i style={{ width: 5 + at * 5, height: 5 + at * 5 }} />
        </button>
      ))}
    </div>
  )
}
