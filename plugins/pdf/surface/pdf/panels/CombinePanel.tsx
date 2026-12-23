import { ArrowDown, ArrowUp, Trash2 } from 'lucide-react'
import { useState } from 'react'
import { useWords } from '../../core/words.ts'
import { IconButton } from '../../ui/Button.tsx'
import { useHost, useMay, useSession } from '../host.ts'
import type { Bytes } from '../model.ts'
import { pickedFiles } from '../picked.ts'
import { PanelFrame } from './Panel.tsx'

type Taken = { name: string; bytes: Bytes }

export function CombinePanel() {
  const { session, file } = useHost()
  const say = useWords()
  const may = useMay('arrange')
  const own = useSession((state) => state.view.pages.length)
  const [files, setFiles] = useState<Taken[]>([])
  const [first, setFirst] = useState(0)
  const [busy, setBusy] = useState(false)
  const list = [...files.slice(0, first), null, ...files.slice(first)]
  const move = (at: number, way: 1 | -1) => {
    const next = [...list]
    const [held] = next.splice(at, 1)
    next.splice(at + way, 0, held ?? null)
    setFirst(next.indexOf(null))
    setFiles(next.filter((entry) => entry !== null))
  }
  const combine = async () => {
    setBusy(true)
    let at = 0
    for (const taken of list) {
      const before = session.store.get().view.pages.length
      if (taken && !(await session.act({ on: 'sheet', do: 'insert', at, name: taken.name, pages: null }, taken.bytes.slice()))) break
      at += taken ? session.store.get().view.pages.length - before : own
    }
    setBusy(false)
    setFiles([])
    setFirst(0)
  }
  return (
    <PanelFrame words={['Combine files', 'Dateien zusammenführen']}>
      <p className="soft">{say(['Add PDFs or pictures to this file, in the order you want.', 'Füge dieser Datei PDFs oder Bilder hinzu, in der Reihenfolge, die du willst.'])}</p>
      <ol className="files">
        {list.map((entry, at) => (
          <li key={at}>
            <b>{entry?.name ?? file.name}</b>
            <div>
              <IconButton icon={ArrowUp} words={['Up', 'Nach oben']} off={at === 0} onPress={() => move(at, -1)} />
              <IconButton icon={ArrowDown} words={['Down', 'Nach unten']} off={at === list.length - 1} onPress={() => move(at, 1)} />
              {entry ? <IconButton icon={Trash2} words={['Leave out', 'Weglassen']} onPress={() => (setFiles(files.filter((held) => held !== entry)), at < first && setFirst(first - 1))} /> : null}
            </div>
          </li>
        ))}
      </ol>
      <div className="choices">
        <button type="button" disabled={!may || busy} onClick={() => void pickedFiles('application/pdf,image/png,image/jpeg', true).then((more) => setFiles((held) => [...held, ...more]))}>
          {say(['Add files', 'Dateien hinzufügen'])}
        </button>
        <button type="button" className="filled" disabled={!may || busy || files.length === 0} onClick={() => void combine()}>
          {busy ? say(['Working…', 'Wird erstellt …']) : say(['Combine', 'Zusammenführen'])}
        </button>
      </div>
    </PanelFrame>
  )
}
