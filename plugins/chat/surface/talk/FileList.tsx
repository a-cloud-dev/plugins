import { useEffect, useRef, useState } from 'react'
import { whenOf } from '../../page/shared/clock.ts'
import { pathOf } from '../../page/shared/rooms.ts'
import { sizeOf } from '../../page/shared/sizes.ts'
import { useLink, useSave } from './context.ts'
import { Icon } from './icons.tsx'
import { newKey, type MessageView } from './link.ts'
import { useDropping } from './useDropping.ts'
import { useFiles } from './useWriting.ts'

type Column = 'name' | 'by' | 'when' | 'size'
type Order = { by: Column; down: boolean }

const COLUMNS: readonly Column[] = ['name', 'by', 'when', 'size']

const compared: Record<Column, (one: MessageView, other: MessageView) => number> = {
  name: (one, other) => (one.file?.name ?? '').localeCompare(other.file?.name ?? '', undefined, { numeric: true }),
  by: (one, other) => one.name.localeCompare(other.name),
  when: (one, other) => Date.parse(one.at) - Date.parse(other.at),
  size: (one, other) => (one.file?.size ?? 0) - (other.file?.size ?? 0),
}

export const inOrder = (files: MessageView[], { by, down }: Order): MessageView[] => files.toSorted((one, other) => compared[by](one, other) * (down ? -1 : 1))

function useSharing() {
  const { data, call, tell, t } = useLink()
  const { files, add, clear } = useFiles()
  const [isSending, setSending] = useState(false)
  const isUploading = files.some((one) => one.id === null && !one.failed)
  useEffect(() => {
    if (files.length === 0 || isUploading || isSending) return
    const ready = files.flatMap((one) => (one.id === null ? [] : [one.id]))
    const lost = files.filter((one) => one.failed).map((one) => one.name)
    if (lost.length > 0) tell('say', `${t('write.uploadFailed')}: ${lost.join(', ')}`)
    if (ready.length === 0) return clear()
    setSending(true)
    void call(`/c/${data.room}/say`, { text: '', thread: null, quote: null, everywhere: false, level: '', key: newKey() }, ready).then(({ ok, reason }) => {
      if (!ok) tell('say', reason)
      clear()
      setSending(false)
    })
  }, [files])
  return { add, isBusy: files.length > 0 }
}

function Sharing() {
  const { t } = useLink()
  const { add, isBusy } = useSharing()
  const place = useRef<HTMLElement>(null)
  const input = useRef<HTMLInputElement>(null)
  useDropping(place, t('files.drop'), (dropped) => (isBusy ? undefined : add(dropped)))
  return (
    <header ref={place} className="sharing">
      <input ref={input} type="file" multiple hidden onChange={(event) => { add(event.target.files ?? []); event.target.value = '' }} />
      <button type="button" className="button joining" disabled={isBusy} onClick={() => input.current?.click()}><Icon name="attach" /> {t(isBusy ? 'write.uploading' : 'files.upload')}</button>
    </header>
  )
}

export function FileList() {
  const { data, t, tell, locale } = useLink()
  const save = useSave()
  const [order, setOrder] = useState<Order>({ by: 'when', down: true })
  const files = inOrder(data.files ?? [], order)
  const titles: Record<Column, string> = { name: t('files.name'), by: t('files.by'), when: t('files.when'), size: t('files.size') }
  const sort = (by: Column) => setOrder(by === order.by ? { by, down: !order.down } : { by, down: by === 'when' || by === 'size' })
  return (
    <section className="pane main" aria-label={t('tabs.files')}>
      {data.canBegin ? <Sharing /> : null}
      {files.length === 0 ? <p className="choose">{t('files.none')}</p> : (
        <div className="feed">
          <table className="file-list">
            <thead><tr>{COLUMNS.map((id) => <th key={id} scope="col" aria-sort={id === order.by ? (order.down ? 'descending' : 'ascending') : undefined}><button type="button" onClick={() => sort(id)}>{titles[id]}{id === order.by ? <span className={order.down ? 'sorted down' : 'sorted'}><Icon name="fold" /></span> : null}</button></th>)}</tr></thead>
            <tbody>
              {files.map((message) => (
                <tr key={message.id}>
                  <td><button type="button" className="link" onClick={() => save(message)}><Icon name="file" /> <span className="name">{message.file?.name}</span></button></td>
                  <td>{message.name}</td>
                  <td><button type="button" className="link plain" title={t('files.show')} onClick={() => tell('go', pathOf(data.room, { at: message.thread ?? message.id, thread: message.thread }))}>{whenOf(message.at, locale)}</button></td>
                  <td>{message.file && message.file.size > 0 ? sizeOf(message.file.size) : ''}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </section>
  )
}
