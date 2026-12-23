import { shaded } from '../../ui/Colours.tsx'
import { useWords, type Words } from '../../core/words.ts'

const ACCENTS = ['7F7F7F', '156082', 'E97132', '196B24', '0F9ED5', 'A02B93', '4EA72E']
const GROUPS: readonly (readonly [name: string, count: number, Words])[] = [
  ['Light', 21, ['Light', 'Hell']],
  ['Medium', 28, ['Medium', 'Mittel']],
  ['Dark', 11, ['Dark', 'Dunkel']],
]

function tileOf(group: string, at: number): { head: string; band: string; paper: string; ink: string } {
  const colour = ACCENTS[(at - 1) % 7] ?? '156082'
  const row = Math.floor((at - 1) / 7)
  if (group === 'Light') return { head: row === 1 ? `#${colour}` : 'transparent', band: row === 0 || row === 2 ? `#${shaded(colour, 0.8)}` : '#fff', paper: '#fff', ink: `#${colour}` }
  if (group === 'Medium') return { head: `#${colour}`, band: `#${shaded(colour, row === 1 ? 0.6 : 0.8)}`, paper: row === 1 || row === 3 ? `#${shaded(colour, 0.8)}` : '#fff', ink: `#${colour}` }
  return { head: '#111111', band: `#${shaded(colour, -0.25)}`, paper: `#${colour}`, ink: '#ffffff' }
}

type Props = { prefix: 'Table' | 'Pivot'; value: string | null; onChoose: (style: string) => void }

export function TableLooks({ prefix, value, onChoose }: Props) {
  const say = useWords()
  return (
    <div className="looks">
      {GROUPS.map(([group, count, words]) => (
        <section key={group} aria-label={say(words)}>
          <h4>{say(words)}</h4>
          <div>
            {Array.from({ length: prefix === 'Pivot' && group !== 'Dark' ? 28 : count }, (_, index) => {
              const name = `${prefix}Style${group}${index + 1}`
              const { head, band, paper, ink } = tileOf(group, index + 1)
              return (
                <button key={name} type="button" role="menuitemradio" aria-checked={value === name} title={`${say(words)} ${index + 1}`} aria-label={`${say(words)} ${index + 1}`} style={{ background: paper, borderColor: ink }} onClick={() => onChoose(name)}>
                  <i style={{ background: head, borderBottom: `1px solid ${ink}` }} />
                  <i style={{ background: band }} />
                  <i />
                  <i style={{ background: band }} />
                </button>
              )
            })}
          </div>
        </section>
      ))}
    </div>
  )
}

type CellLook = readonly [name: string, words: Words, ink: string, paper: string, bold?: boolean]

const CELL_LOOKS: readonly (readonly [Words, readonly CellLook[]])[] = [
  [
    ['Good, bad and neutral', 'Gut, schlecht und neutral'],
    [
      ['Normal', ['Normal', 'Standard'], '#111', '#fff'],
      ['Good', ['Good', 'Gut'], '#006100', '#C6EFCE'],
      ['Bad', ['Bad', 'Schlecht'], '#9C0006', '#FFC7CE'],
      ['Neutral', ['Neutral', 'Neutral'], '#9C5700', '#FFEB9C'],
    ],
  ],
  [
    ['Data and model', 'Daten und Modell'],
    [
      ['Input', ['Input', 'Eingabe'], '#3F3F76', '#FFCC99'],
      ['Output', ['Output', 'Ausgabe'], '#3F3F3F', '#F2F2F2', true],
      ['Calculation', ['Calculation', 'Berechnung'], '#FA7D00', '#F2F2F2', true],
      ['Note', ['Note', 'Notiz'], '#111', '#FFFFCC'],
    ],
  ],
  [
    ['Titles and headings', 'Titel und Überschriften'],
    [
      ['Title', ['Title', 'Überschrift'], '#0E2841', '#fff', true],
      ['Heading 1', ['Heading 1', 'Überschrift 1'], '#0E2841', '#fff', true],
      ['Heading 2', ['Heading 2', 'Überschrift 2'], '#0E2841', '#fff', true],
      ['Total', ['Total', 'Ergebnis'], '#111', '#fff', true],
    ],
  ],
  [
    ['Coloured cells', 'Farbige Zellen'],
    ACCENTS.slice(1).map((colour, at) => [`Accent${at + 1}`, [`Accent ${at + 1}`, `Akzent ${at + 1}`], '#fff', `#${colour}`] as const),
  ],
]

export function CellLooks({ onChoose }: { onChoose: (name: string) => void }) {
  const say = useWords()
  return (
    <div className="cell-looks">
      {CELL_LOOKS.map(([words, looks]) => (
        <section key={words[0]} aria-label={say(words)}>
          <h4>{say(words)}</h4>
          <div>
            {looks.map(([name, label, color, background, bold]) => (
              <button key={name} type="button" role="menuitem" style={{ color, background, fontWeight: bold ? 700 : 400 }} onClick={() => onChoose(name)}>
                {say(label)}
              </button>
            ))}
          </div>
        </section>
      ))}
    </div>
  )
}
