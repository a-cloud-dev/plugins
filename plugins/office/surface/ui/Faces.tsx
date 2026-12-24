import type { Near, Session } from '../core/session.ts'
import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'

const TONES = 6
const MOST = 4

export function toneOf(id: string): string {
  let hash = 0
  for (const letter of id) hash = (hash * 31 + (letter.codePointAt(0) ?? 0)) >>> 0
  return `tone-${hash % TONES}`
}

export function initialsOf(name: string): string {
  const parts = name.trim().split(/\s+/).filter(Boolean)
  const ends = parts.length > 1 ? [parts[0], parts.at(-1)] : [parts[0]]
  return ends.map((part) => [...(part ?? '?')][0]).join('').toUpperCase()
}

function Face({ one, onGo }: { one: Near; onGo: () => void }) {
  const say = useWords()
  const words = say([`${one.name} is here. Go there`, `${one.name} ist auch hier. Dorthin gehen`])
  return (
    <button type="button" className={toneOf(one.id)} title={words} aria-label={words} onClick={onGo}>
      {initialsOf(one.name)}
    </button>
  )
}

export function Faces({ session }: { session: Session }) {
  const say = useWords()
  const others = useStore(session.near, (near) => near.others)
  if (others.length === 0) return null
  const rest = others.slice(MOST)
  return (
    <div className="faces" role="group" aria-label={say(['Also here', 'Auch hier'])}>
      {others.slice(0, MOST).map((one) => (
        <Face key={one.id} one={one} onGo={() => session.near.set({ toward: one.id })} />
      ))}
      {rest.length > 0 ? <span title={rest.map(({ name }) => name).join(', ')}>+{rest.length}</span> : null}
    </div>
  )
}
