import { useWords } from '../../core/words.ts'
import { useHost, useSession } from '../host.ts'

export const sizeOf = (bytes: number, locale: string): string => {
  const [amount, unit] = bytes >= 1_000_000 ? [bytes / 1_000_000, 'megabyte'] : bytes >= 1000 ? [bytes / 1000, 'kilobyte'] : [bytes, 'byte']
  return new Intl.NumberFormat(locale, { style: 'unit', unit, maximumFractionDigits: 1 }).format(amount)
}

export function Attachments() {
  const { session } = useHost()
  const say = useWords()
  const attached = useSession((state) => state.view.attachments)
  const keepable = (name: string) => /\.pdf$/i.test(name)
  const { saving } = useHost()
  const keep = async (place: number, name: string) => {
    const bytes = await session.attachment(place)
    if (bytes) await saving.export([{ name, bytes }])
  }
  if (attached.length === 0) return <p className="empty">{say(['No files are attached.', 'Es sind keine Dateien angehängt.'])}</p>
  return (
    <ul className="files">
      {attached.map((file, place) => (
        <li key={place}>
          <b>{file.name}</b>
          <small>{[file.about, file.size === null ? null : sizeOf(file.size, say(['en', 'de']))].filter(Boolean).join(' · ')}</small>
          {keepable(file.name) ? (
            <button type="button" onClick={() => void keep(place, file.name)}>
              {say(['Save to Files', 'In Dateien sichern'])}
            </button>
          ) : null}
        </li>
      ))}
    </ul>
  )
}
