import { useEffect, useRef, useState } from 'react'
import { useWords, type Words } from '../../core/words.ts'
import { useHost } from '../host.ts'
import { cleanScans, straightenScans } from '../reading.ts'
import { LEVELS, type Scan } from '../scans.ts'
import { Running } from './Running.tsx'
import { PagesField, StrengthField, useScanChoices } from './ScanChoices.tsx'

type Way = 'straighten' | 'clean'

const TOLD: Record<Way, (count: number) => Words> = {
  straighten: (count) => {
    if (count === 0) return ['Every page is straight already.', 'Alle Seiten sind schon gerade.']
    return count === 1 ? ['1 page was put straight.', '1 Seite wurde gerade gerückt.'] : [`${count} pages were put straight.`, `${count} Seiten wurden gerade gerückt.`]
  },
  clean: (count) => {
    if (count === 0) return ['There was nothing to clean up.', 'Es gab nichts zu säubern.']
    return count === 1 ? ['1 page was cleaned up.', '1 Seite wurde gesäubert.'] : [`${count} pages were cleaned up.`, `${count} Seiten wurden gesäubert.`]
  },
}

export function ScanLook({ scans, off }: { scans: readonly Scan[]; off: boolean }) {
  const host = useHost()
  const say = useWords()
  const choices = useScanChoices(scans)
  const { chosen, strength } = choices
  const running = useRef<AbortController | null>(null)
  const [busy, setBusy] = useState<Way | null>(null)
  const none = off || busy !== null || choices.trouble !== null
  const [done, setDone] = useState(0)
  const [told, setTold] = useState<Words | null>(null)
  const used = useRef<Way | null>(null)
  const buttons = useRef<Partial<Record<Way, HTMLButtonElement | null>>>({})
  useEffect(() => () => running.current?.abort(), [])
  useEffect(() => {
    if (busy || !used.current) return
    buttons.current[used.current]?.focus()
    used.current = null
  }, [busy])
  const run = async (way: Way) => {
    const stop = new AbortController()
    running.current = stop
    used.current = way
    setTold(null)
    setDone(0)
    setBusy(way)
    const count = await (way === 'clean' ? cleanScans(host, chosen, LEVELS[strength]) : straightenScans(host, chosen, { stopped: stop.signal, onRead: setDone }))
    running.current = null
    setBusy(null)
    if (count !== null) setTold(TOLD[way](count))
  }
  if (busy === 'straighten') return <Running done={done} all={chosen.length} words={['Measuring', 'Seiten werden vermessen']} onStop={() => running.current?.abort()} />
  return (
    <section className="outcome" aria-label={say(['Look of the scans', 'Aussehen der Scans'])}>
      <p>{say(['Pages lie crooked, or the paper looks grey? Both can be mended and undone.', 'Seiten liegen schief, oder das Papier wirkt grau? Beides lässt sich beheben und rückgängig machen.'])}</p>
      {scans.length > 1 ? <PagesField choices={choices} off={off || busy !== null} /> : null}
      <button ref={(button) => void (buttons.current.straighten = button)} type="button" disabled={none} onClick={() => void run('straighten')}>
        {say(['Straighten pages', 'Seiten gerade rücken'])}
      </button>
      <StrengthField choices={choices} off={off || busy !== null} />
      <button ref={(button) => void (buttons.current.clean = button)} type="button" disabled={none} onClick={() => void run('clean')}>
        {busy === 'clean' ? say(['Cleaning up…', 'Wird gesäubert …']) : say(['Lighten and clean up', 'Aufhellen und säubern'])}
      </button>
      <p role="status">{told ? say(told) : null}</p>
    </section>
  )
}
