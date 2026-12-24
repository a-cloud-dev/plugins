import type { Other, Together } from '../core/together.ts'
import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'

const MOST = 3
const TONES = ['#4f56b8', '#a8410f', '#7b3fa8', '#a02a63', '#1b6a99', '#7a5a00']

export function initialsOf(name: string): string {
  const parts = name.trim().split(/\s+/).filter(Boolean)
  const ends = parts.length > 1 ? [parts[0], parts.at(-1)] : [parts[0]]
  return ends.map((part) => [...(part ?? '?')][0]).join('').toUpperCase()
}

const toneOf = (id: string): string => TONES[[...id].reduce((sum, letter) => (sum * 31 + (letter.codePointAt(0) ?? 0)) >>> 0, 0) % TONES.length] ?? '#4f56b8'

function Face({ one }: { one: Other }) {
  const say = useWords()
  const words = say([`${one.name} has this file open too`, `${one.name} hat diese Datei auch offen`])
  return (
    <li title={words} style={{ background: toneOf(one.id) }}>
      <span aria-hidden>{initialsOf(one.name)}</span>
      <span className="unseen">{words}</span>
    </li>
  )
}

export function Faces({ live }: { live: Together }) {
  const say = useWords()
  const others = useStore(live.store, (held) => held.others)
  if (others.length === 0) return null
  const rest = others.slice(MOST)
  return (
    <ul className="faces" aria-label={say(['Also here', 'Auch hier'])}>
      {others.slice(0, MOST).map((one) => (
        <Face key={one.id} one={one} />
      ))}
      {rest.length > 0 ? <li title={rest.map(({ name }) => name).join(', ')}>+{rest.length}</li> : null}
    </ul>
  )
}
