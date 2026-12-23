import { FilePlus, Trash2 } from 'lucide-react'
import { useWords } from '../../core/words.ts'
import { IconButton } from '../../ui/Button.tsx'
import { useHost, useMay, useSession } from '../host.ts'
import type { Attached } from '../model.ts'
import { pickedFiles } from '../picked.ts'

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
  const may = useMay('change')
  const take = async (place: number, name: string) => {
    const bytes = await session.attachment(place)
    if (bytes) await saving.give({ name, bytes })
  }
  const keep = async (place: number, name: string) => {
    const bytes = await session.attachment(place)
    if (bytes) await saving.keep([{ name, bytes }], session.refuse)
  }
  const add = async () => {
    for (const { name, bytes } of await pickedFiles('', true)) await session.act({ on: 'file', do: 'attach', name }, bytes)
  }
  const remove = (source: Attached['source']) => session.act({ on: 'file', do: 'detach', ...source })
  return (
    <>
      {may ? (
        <div className="tool-list">
          <button type="button" onClick={() => void add()}>
            <FilePlus size={16} aria-hidden />
            {say(['Attach files', 'Dateien anhängen'])}
          </button>
        </div>
      ) : null}
      {attached.length === 0 ? <p className="empty">{say(['No files are attached.', 'Es sind keine Dateien angehängt.'])}</p> : null}
      <ul className="files">
        {attached.map((file, place) => (
          <li key={place}>
            <b>{file.name}</b>
            <small>{[file.about, file.size === null ? null : sizeOf(file.size, say(['en', 'de']))].filter(Boolean).join(' · ')}</small>
            <button type="button" onClick={() => void take(place, file.name)}>
              {say(['Download', 'Herunterladen'])}
            </button>
            {keepable(file.name) ? (
              <button type="button" onClick={() => void keep(place, file.name)}>
                {say(['Save to Files', 'In Dateien sichern'])}
              </button>
            ) : null}
            {may && 'key' in file.source ? <IconButton icon={Trash2} words={['Remove attached file', 'Angehängte Datei entfernen']} onPress={() => void remove(file.source)} /> : null}
          </li>
        ))}
      </ul>
    </>
  )
}
