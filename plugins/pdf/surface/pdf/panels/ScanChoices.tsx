import { useState } from 'react'
import { useWords, type Words } from '../../core/words.ts'
import { useSession } from '../host.ts'
import { chosenScans, type Scan, type Strength } from '../scans.ts'

const STRENGTHS: readonly [Strength, Words][] = [
  ['gentle', ['Gentle', 'Sanft']],
  ['usual', ['Normal', 'Normal']],
  ['strong', ['Strong', 'Kräftig']],
]

function troubleOf(chosen: Scan[] | null, count: number): Words | null {
  if (!chosen) return [`Write pages between 1 and ${count}, for example 1-3, 8.`, `Schreib Seiten zwischen 1 und ${count}, zum Beispiel 1-3, 8.`]
  return chosen.length === 0 ? ['None of these pages is a scan.', 'Keine dieser Seiten ist ein Scan.'] : null
}

export function useScanChoices(scans: readonly Scan[]) {
  const count = useSession(({ view }) => view.pages.length)
  const [text, setText] = useState('')
  const [strength, setStrength] = useState<Strength>('usual')
  const chosen = chosenScans(scans, text, count)
  return { chosen: chosen ?? [], trouble: troubleOf(chosen, count), text, setText, strength, setStrength }
}

type Choices = ReturnType<typeof useScanChoices>

export function PagesField({ choices: { text, setText, trouble }, off }: { choices: Choices; off: boolean }) {
  const say = useWords()
  return (
    <>
      <label className="language">
        <span>{say(['Pages, empty for all scans', 'Seiten, leer für alle Scans'])}</span>
        <input value={text} placeholder="1-3, 8" disabled={off} aria-invalid={trouble !== null} aria-describedby="scan-pages" onChange={(event) => setText(event.currentTarget.value)} />
      </label>
      <p id="scan-pages" role="alert">
        {trouble ? say(trouble) : null}
      </p>
    </>
  )
}

export function StrengthField({ choices: { strength, setStrength }, off }: { choices: Choices; off: boolean }) {
  const say = useWords()
  return (
    <label className="language">
      <span>{say(['How strongly to lighten', 'Wie stark aufhellen'])}</span>
      <select value={strength} disabled={off} onChange={(event) => setStrength(event.currentTarget.value as Strength)}>
        {STRENGTHS.map(([value, words]) => (
          <option key={value} value={value}>
            {say(words)}
          </option>
        ))}
      </select>
    </label>
  )
}
