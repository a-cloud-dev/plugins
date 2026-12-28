import { useState } from 'react'
import { listed } from '../core/keeping.ts'
import { useWords, type Words } from '../core/words.ts'

export type Choices = { words: Words; start: string; options: readonly (readonly [string, Words])[] }
export type Special = { part: Words; choices?: Choices; params: (choice: string) => object }
export type Format = { extension: string; words: Words; special?: Special; keepsPassword?: boolean }
export type Goal = 'cloud' | 'device'

export type Exporting = {
  own: Format
  formats: readonly Format[]
  isLocked: boolean
  onExport: (format: Format, choice: string) => Promise<void>
  onDevice: (format: Format, choice: string) => Promise<(() => Promise<void>) | null>
}

type Waiting = { key: string; give: () => Promise<void> }

const GOALS: readonly (readonly [Goal, Words])[] = [
  ['cloud', ['My files', 'Meine Dateien']],
  ['device', ['This device', 'Dieses Gerät']],
]

const NOTES: Readonly<Record<Goal, Words>> = {
  cloud: ['The new file goes into the folder of your new files.', 'Die neue Datei kommt in den Ordner deiner neuen Dateien.'],
  device: ['The new file is saved on this device, as a download.', 'Die neue Datei wird als Download auf diesem Gerät gespeichert.'],
}

const bareNames = (formats: readonly Format[], and: string): string => {
  const bare = formats.filter(({ keepsPassword }) => !keepsPassword).map(({ extension }) => extension.toUpperCase())
  return listed([...new Set(bare)], and)
}

const BUSY: Words = ['Being written…', 'Wird geschrieben …']
const READY: Words = ['The file is ready. Save it now', 'Die Datei ist fertig. Jetzt speichern']
const FAILED: Words = ['The file could not be written.', 'Die Datei konnte nicht geschrieben werden.']

const keyOf = ({ extension, special }: Format, choice: string): string => [extension, special?.part[0] ?? '', choice].join(':')

function Row({ format, busy, words, onPress }: { format: Format; busy: boolean; words: (format: Format, choice: string) => Words; onPress: (format: Format, choice: string) => void }) {
  const say = useWords()
  const choices = format.special?.choices
  const [choice, setChoice] = useState(choices?.start ?? '')
  return (
    <li>
      <button type="button" disabled={busy} onClick={() => onPress(format, choice)}>
        <b>{format.extension.toUpperCase()}</b>
        <span>{say(words(format, choice))}</span>
      </button>
      {choices ? (
        <select className="ac-field" aria-label={say(choices.words)} value={choice} onChange={(event) => setChoice(event.currentTarget.value)}>
          {choices.options.map(([value, name]) => (
            <option key={value} value={value}>
              {say(name)}
            </option>
          ))}
        </select>
      ) : null}
    </li>
  )
}

export function Export({ own, formats, isLocked, onExport, onDevice }: Exporting) {
  const say = useWords()
  const [goal, setGoal] = useState<Goal>('cloud')
  const [busy, setBusy] = useState<string | null>(null)
  const [waiting, setWaiting] = useState<Waiting | null>(null)
  const [failed, setFailed] = useState(false)
  const write = async (format: Format, choice: string) => {
    if (goal === 'cloud') return onExport(format, choice)
    const key = keyOf(format, choice)
    if (waiting?.key === key) return waiting.give().then(() => setWaiting(null))
    const give = await onDevice(format, choice)
    setWaiting(give ? { key, give } : null)
  }
  const press = (format: Format, choice: string) => {
    setBusy(keyOf(format, choice))
    setFailed(false)
    void write(format, choice)
      .catch(() => setFailed(true))
      .finally(() => setBusy(null))
  }
  const told = (format: Format, choice: string): Words => {
    const key = keyOf(format, choice)
    if (busy === key) return BUSY
    return goal === 'device' && waiting?.key === key ? READY : format.words
  }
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
      {isLocked ? <p className="soft">{say([`This file is protected with a password. Saved as ${bareNames(formats, 'and')} it is not.`, `Diese Datei ist mit einem Kennwort geschützt. Gespeichert als ${bareNames(formats, 'und')} ist sie es nicht.`])}</p> : null}
      <ul className="formats">
        {(goal === 'device' ? [own, ...formats.filter(({ extension }) => extension !== own.extension)] : formats).map((format) => (
          <Row key={keyOf(format, '')} format={format} busy={busy !== null} words={told} onPress={press} />
        ))}
      </ul>
      <p role="alert">{failed ? say(FAILED) : ''}</p>
    </section>
  )
}
