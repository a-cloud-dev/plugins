import { Download } from 'lucide-react'
import { useEffect } from 'react'
import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'
import { useHost } from './host.ts'
import { Bar } from './Notices.tsx'

export function Where() {
  const { saving } = useHost()
  const say = useWords()
  const here = useStore(saving.made, (made) => made.here)
  return (
    <div className="segments" role="radiogroup" aria-label={say(['Where to', 'Wohin'])}>
      {[false, true].map((wanted) => (
        <button key={String(wanted)} type="button" role="radio" aria-checked={here === wanted} onClick={() => saving.made.set({ here: wanted })}>
          {wanted ? say(['This computer', 'Dieser Computer']) : say(['Files', 'Dateien'])}
        </button>
      ))}
    </div>
  )
}

export function Waiting() {
  const { saving, frame } = useHost()
  const say = useWords()
  const waiting = useStore(saving.made, (made) => made.waiting)
  const given = useStore(saving.made, (made) => made.given)
  useEffect(() => {
    if (given) frame.set({ told: say([`“${given}” was saved to this computer.`, `„${given}“ wurde auf diesem Computer gesichert.`]) })
  }, [given, frame, say])
  if (!waiting) return null
  return (
    <Bar>
      <Download size={16} aria-hidden />
      <p>{say([`“${waiting.name}” is ready.`, `„${waiting.name}“ ist fertig.`])}</p>
      <button type="button" onClick={() => saving.made.set({ waiting: null })}>
        {say(['Discard', 'Verwerfen'])}
      </button>
      <button type="button" className="filled" onClick={() => void saving.give(waiting)}>
        {say(['Save to this computer', 'Auf diesem Computer sichern'])}
      </button>
    </Bar>
  )
}
