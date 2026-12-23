import { useState } from 'react'
import { useWords, type Words } from '../core/words.ts'

export type Format = { extension: string; words: Words }
export type Goal = 'cloud' | 'device'

export type Exporting = {
  own: Format
  formats: readonly Format[]
  onExport: (extension: string) => Promise<void>
  onDevice: (extension: string) => Promise<(() => Promise<void>) | null>
}

type Waiting = { extension: string; give: () => Promise<void> }

const GOALS: readonly (readonly [Goal, Words])[] = [
  ['cloud', ['My files', 'Meine Dateien']],
  ['device', ['This device', 'Dieses Gerät']],
]

const NOTES: Readonly<Record<Goal, Words>> = {
  cloud: ['The new file goes into the folder of your new files.', 'Die neue Datei kommt in den Ordner deiner neuen Dateien.'],
  device: ['The new file is saved on this device, as a download.', 'Die neue Datei wird als Download auf diesem Gerät gespeichert.'],
}

const BUSY: Words = ['Being written…', 'Wird geschrieben …']
const READY: Words = ['The file is ready. Save it now', 'Die Datei ist fertig. Jetzt speichern']
const FAILED: Words = ['The file could not be written.', 'Die Datei konnte nicht geschrieben werden.']

export function Export({ own, formats, onExport, onDevice }: Exporting) {
  const say = useWords()
  const [goal, setGoal] = useState<Goal>('cloud')
  const [busy, setBusy] = useState<string | null>(null)
  const [waiting, setWaiting] = useState<Waiting | null>(null)
  const [failed, setFailed] = useState(false)
  const write = async (extension: string) => {
    if (goal === 'cloud') return onExport(extension)
    if (waiting?.extension === extension) return waiting.give().then(() => setWaiting(null))
    const give = await onDevice(extension)
    setWaiting(give ? { extension, give } : null)
  }
  const press = (extension: string) => {
    setBusy(extension)
    setFailed(false)
    void write(extension)
      .catch(() => setFailed(true))
      .finally(() => setBusy(null))
  }
  const told = ({ extension, words }: Format): Words => (busy === extension ? BUSY : goal === 'device' && waiting?.extension === extension ? READY : words)
  return (
    <section>
      <h2>{say(['Export', 'Exportieren'])}</h2>
      <div className="goals" role="radiogroup" aria-label={say(['Save to', 'Speichern in'])}>
        {GOALS.map(([key, words]) => (
          <label key={key}>
            <input type="radio" name="goal" checked={goal === key} onChange={() => setGoal(key)} />
            {say(words)}
          </label>
        ))}
      </div>
      <p className="soft">{say(NOTES[goal])}</p>
      <ul className="formats">
        {(goal === 'device' ? [own, ...formats.filter(({ extension }) => extension !== own.extension)] : formats).map((format) => (
          <li key={format.extension}>
            <button type="button" disabled={busy !== null} onClick={() => press(format.extension)}>
              <b>{format.extension.toUpperCase()}</b>
              <span>{say(told(format))}</span>
            </button>
          </li>
        ))}
      </ul>
      <p role="alert">{failed ? say(FAILED) : ''}</p>
    </section>
  )
}
