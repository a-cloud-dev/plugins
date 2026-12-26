import { ChevronRight, Pause, Play, RotateCcw } from 'lucide-react'
import { useEffect, useMemo, useState } from 'react'
import { useWords, type Words } from '../../core/words.ts'
import { Pace, shownTime } from './pace.ts'
import type { Told } from './run.ts'

const BEAT_MS = 250

export function usePace(wanted: boolean, told: Told | null, stopped: boolean): Pace | null {
  const pace = useMemo(() => (wanted ? new Pace() : null), [wanted])
  const slide = told && !told.ended && !stopped ? told.slide : null
  if (told) pace?.enter(slide, performance.now())
  return pace
}

export function Rehearse({ pace, onNext }: { pace: Pace; onNext: () => void }) {
  const say = useWords()
  const [, beat] = useState(0)
  useEffect(() => {
    const timer = setInterval(() => beat((held) => held + 1), BEAT_MS)
    return () => clearInterval(timer)
  }, [])
  const now = performance.now()
  const act = (words: Words, Icon: typeof Play, run: () => void, on?: boolean) => (
    <button type="button" title={say(words)} aria-label={say(words)} aria-pressed={on} onClick={() => (run(), beat((held) => held + 1))}>
      <Icon size={18} aria-hidden />
    </button>
  )
  return (
    <div className="pace" role="toolbar" aria-label={say(['Rehearse timings', 'Anzeigedauern testen'])}>
      {act(['Next', 'Weiter'], ChevronRight, onNext)}
      {act(['Pause', 'Anhalten'], pace.held ? Play : Pause, () => pace.hold(performance.now()), pace.held)}
      {act(['Start this slide again', 'Diese Folie neu beginnen'], RotateCcw, () => pace.again(performance.now()))}
      <time title={say(['Time of this slide', 'Dauer dieser Folie'])}>{shownTime(pace.slide(now))}</time>
      <time className="soft" title={say(['Whole time', 'Gesamtdauer'])}>
        {shownTime(pace.all(now))}
      </time>
    </div>
  )
}
