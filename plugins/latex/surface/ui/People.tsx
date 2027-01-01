import { othersIn } from '../editor/others.ts'
import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'
import { useAround } from './around.ts'

const MOST = 6

const initials = (name: string): string => name.split(/\s+/).map((part) => Array.from(part)[0] ?? '').slice(0, 2).join('').toUpperCase()

export function People() {
  const { work } = useAround()
  const say = useWords()
  useStore(work.seen)
  const there = othersIn(useStore(work.people)).filter(({ seat, file }) => file !== '' && seat !== work.room.seat)
  if (there.length === 0) return null
  return (
    <ul className="people" aria-label={say(['Here now', 'Gerade hier'])}>
      {there.slice(0, MOST).map((one) => {
        const label = `${one.name}, ${work.entry(one.file)?.path ?? ''}`
        return (
          <li key={one.seat}>
            <button type="button" title={label} aria-label={label} style={{ borderColor: one.colour }} onClick={() => work.point(one.file, one.to)}>{initials(one.name)}</button>
          </li>
        )
      })}
      {there.length > MOST ? <li>+{there.length - MOST}</li> : null}
    </ul>
  )
}
