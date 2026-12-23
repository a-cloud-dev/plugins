import { useState } from 'react'
import { useWords } from '../core/words.ts'
import { Dialog } from '../ui/Dialog.tsx'
import { useFrame, useHost, useSession } from './host.ts'

export function AimDialog() {
  const { session, frame } = useHost()
  const say = useWords()
  const writer = useFrame((held) => held.writer)
  const count = useSession((state) => state.view.pages.length)
  const link = writer?.link
  const [way, setWay] = useState<'url' | 'page'>(link && 'page' in link.to ? 'page' : 'url')
  const [address, setAddress] = useState(link && 'url' in link.to ? link.to.url : 'https://')
  const [page, setPage] = useState(link && 'page' in link.to ? link.to.page + 1 : 1)
  const close = () => frame.set({ writer: null })
  if (writer?.tool !== 'link') return null
  const good = way === 'page' || /^(https?:\/\/|mailto:)\S+\w/.test(address)
  const keep = () => {
    if (!good) return
    close()
    const to = way === 'url' ? { url: address } : { page: Math.min(count, page) - 1 }
    void session.act(link ? { on: 'content', do: 'changeLink', page: link.page, index: link.index, to } : { on: 'content', do: 'addLink', page: writer.page, area: writer.box, to })
  }
  return (
    <Dialog words={['Where does the link lead?', 'Wohin führt der Verweis?']} submit={link ? ['Change', 'Ändern'] : ['Add', 'Hinzufügen']} onClose={close} onSubmit={keep}>
      <label className="whole">
        <span>{say(['Goal', 'Ziel'])}</span>
        <select value={way} onChange={(event) => setWay(event.currentTarget.value as typeof way)}>
          <option value="url">{say(['Web or mail address', 'Web- oder Mailadresse'])}</option>
          <option value="page">{say(['Page of this file', 'Seite dieser Datei'])}</option>
        </select>
      </label>
      {way === 'url' ? (
        <label className="whole">
          <span>{say(['Address', 'Adresse'])}</span>
          <input type="url" value={address} aria-invalid={!good} onChange={(event) => setAddress(event.currentTarget.value.trim())} />
        </label>
      ) : (
        <label>
          <span>{say(['Page', 'Seite'])}</span>
          <input type="number" min={1} max={count} value={page} onChange={(event) => setPage(Math.max(1, Number(event.currentTarget.value) || 1))} />
        </label>
      )}
    </Dialog>
  )
}
