import { ChevronDown, ChevronUp } from 'lucide-react'
import { useState } from 'react'
import { useWords, type Words } from '../../core/words.ts'
import { IconButton } from '../../ui/Button.tsx'
import { useFrame, useHost } from '../host.ts'
import { pickedFiles } from '../picked.ts'
import { PanelFrame } from './Panel.tsx'

const LISTED = 500
const KINDS: Record<string, Words> = {
  replaced: ['Changed', 'Geändert'],
  inserted: ['New', 'Neu'],
  deleted: ['Gone', 'Entfallen'],
}

export function ComparePanel() {
  const { session, frame, go } = useHost()
  const say = useWords()
  const { changes, change } = useFrame((held) => held)
  const [other, setOther] = useState<string | null>(null)
  const [busy, setBusy] = useState(false)
  const show = (at: number) => {
    const wanted = changes[at]
    if (!wanted) return
    frame.set({ change: at })
    go({ page: wanted.page, ...(wanted.boxes[0] ? { box: wanted.boxes[0] } : {}) })
  }
  const pick = async () => {
    const [file] = await pickedFiles('application/pdf')
    if (!file) return
    setBusy(true)
    const found = await session.compare(file.name, file.bytes)
    setBusy(false)
    if (!found) return
    setOther(file.name)
    frame.set({ changes: found.changes, change: -1 })
  }
  return (
    <PanelFrame words={['Compare', 'Vergleichen']}>
      <p className="soft">{say(['Choose the older version. What differs in this file is marked on the pages.', 'Wähle die ältere Fassung. Was in dieser Datei anders ist, wird auf den Seiten markiert.'])}</p>
      <div className="choices">
        <button type="button" className={other ? undefined : 'filled'} disabled={busy} onClick={() => void pick()}>
          {busy ? say(['Comparing…', 'Wird verglichen …']) : say(['Choose older version', 'Ältere Fassung wählen'])}
        </button>
      </div>
      {other && !busy ? (
        <div className="line" role="status">
          <p>{changes.length === 0 ? say([`No difference to ${other}.`, `Kein Unterschied zu ${other}.`]) : say([`${changes.length} differences to ${other}`, `${changes.length} Unterschiede zu ${other}`])}</p>
          {changes.length > 0 ? (
            <div className="tools">
              <IconButton icon={ChevronUp} words={['Previous', 'Vorige']} off={change <= 0} onPress={() => show(change - 1)} />
              <IconButton icon={ChevronDown} words={['Next', 'Nächste']} off={change >= changes.length - 1} onPress={() => show(change + 1)} />
            </div>
          ) : null}
        </div>
      ) : null}
      <ol className="differences">
        {changes.slice(0, LISTED).map(({ kind, before, after, page }, at) => (
          <li key={at}>
            <button type="button" aria-current={at === change} onClick={() => show(at)}>
              <small>
                {say(KINDS[kind] ?? [kind, kind])} · {say([`Page ${page + 1}`, `Seite ${page + 1}`])}
              </small>
              {before ? <del>{before.slice(0, 200)}</del> : null}
              {after ? <ins>{after.slice(0, 200)}</ins> : null}
            </button>
          </li>
        ))}
      </ol>
    </PanelFrame>
  )
}
