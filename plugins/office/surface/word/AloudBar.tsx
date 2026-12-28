import { Pause, Play, SkipBack, SkipForward, X } from 'lucide-react'
import { useWords } from '../core/words.ts'
import type { Speaker } from './aloud.ts'

const RATES = [0.75, 1, 1.25, 1.5, 2]

export function AloudBar({ speaker }: { speaker: Speaker }) {
  const say = useWords()
  const { aloud, stop, pause, step, pace } = speaker
  if (aloud.state === 'off') return null
  const paused = aloud.state === 'paused'
  return (
    <div className="aloud" role="group" aria-label={say(['Read aloud', 'Laut vorlesen'])}>
      {aloud.state === 'silent' ? <span role="status">{say(['This device has no voice for reading aloud.', 'Dieses Gerät hat keine Stimme zum Vorlesen.'])}</span> : null}
      <button type="button" className="control small" title={say(['Previous sentence', 'Vorheriger Satz'])} aria-label={say(['Previous sentence', 'Vorheriger Satz'])} onClick={() => step(-1)}>
        <SkipBack size={16} aria-hidden />
      </button>
      <button type="button" className="control small" title={say(paused ? ['Go on', 'Weiter'] : ['Pause', 'Pause'])} aria-label={say(paused ? ['Go on', 'Weiter'] : ['Pause', 'Pause'])} onClick={pause}>
        {paused ? <Play size={16} aria-hidden /> : <Pause size={16} aria-hidden />}
      </button>
      <button type="button" className="control small" title={say(['Next sentence', 'Nächster Satz'])} aria-label={say(['Next sentence', 'Nächster Satz'])} onClick={() => step(1)}>
        <SkipForward size={16} aria-hidden />
      </button>
      <select className="ac-field" value={aloud.rate} aria-label={say(['Reading speed', 'Lesetempo'])} onChange={(event) => pace(Number(event.currentTarget.value))}>
        {RATES.map((rate) => (
          <option key={rate} value={rate}>
            {say([`${rate}×`, `${String(rate).replace('.', ',')}×`])}
          </option>
        ))}
      </select>
      <button type="button" className="control small" title={say(['Stop', 'Beenden'])} aria-label={say(['Stop', 'Beenden'])} onClick={stop}>
        <X size={16} aria-hidden />
      </button>
    </div>
  )
}
