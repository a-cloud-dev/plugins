import { useEffect, useRef, useState } from 'react'
import type { FilesView } from '../../page/generated.ts'
import { whenOf } from '../../page/shared/clock.ts'
import { pathOf } from '../../page/shared/rooms.ts'
import { sizeOf } from '../../page/shared/sizes.ts'
import { useLink, useSave } from './context.ts'
import { Icon, Tool } from './icons.tsx'
import { newKey, type MessageView } from './link.ts'
import { Choices } from './Popup.tsx'
import { useDropping } from './useDropping.ts'
import { useFiles } from './useWriting.ts'

type Column = 'name' | 'by' | 'when' | 'size'
type Order = { by: Column; down: boolean }

const PER_PAGE = 50
const NONE: FilesView = { folder: null, folders: [], messages: [], sort: 'when', down: true, skip: 0, more: false }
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
    void call(`/c/${data.room}/say`, { text: '', thread: null, quote: null, everywhere: false, level: '', key: newKey() }, ready).then(async ({ ok, value, reason }) => {
      const folder = data.files?.folder ?? null
      const events = value?.events ?? (value?.event ? [value.event] : [])
      if (!ok) tell('say', reason)
      else if (folder !== null && events.length > 0) await call(`/c/${data.room}/filed`, { events, folder })
      clear()
      setSending(false)
    })
  }, [files])
  return { add, isBusy: files.length > 0 }
}

function Sharing() {
  const { t, tell } = useLink()
  const { add, isBusy } = useSharing()
  const place = useRef<HTMLElement>(null)
  const input = useRef<HTMLInputElement>(null)
  useDropping(place, t('files.drop'), (dropped) => (isBusy ? undefined : add(dropped)))
  return (
    <header ref={place} className="sharing">
      <input ref={input} type="file" multiple hidden onChange={(event) => { add(event.target.files ?? []); event.target.value = '' }} />
      <button type="button" className="button joining" disabled={isBusy} onClick={() => input.current?.click()}><Icon name="attach" /> {t(isBusy ? 'write.uploading' : 'files.upload')}</button>
      <button type="button" className="button joining" onClick={() => tell('folder', '')}><Icon name="folder" /> {t('folder.new')}</button>
    </header>
  )
}

type Folder = { id: number; name: string; count: number }

function FolderRow({ folder, onOpen }: { folder: Folder; onOpen: () => void }) {
  const { data, t, tell } = useLink()
  return (
    <tr>
      <td><button type="button" className="link" onClick={onOpen}><Icon name="folder" /> <span className="name">{folder.name}</span></button></td>
      <td>{t(folder.count === 1 ? 'folder.one' : 'folder.count').replace('{count}', String(folder.count))}</td>
      <td />
      <td />
      <td className="doings">{data.canBegin ? <Tool icon="more" label={t('folder.actions').replace('{name}', folder.name)} onPress={() => tell('folder', `${folder.id}:${folder.name}`)} /> : null}</td>
    </tr>
  )
}

function FileRow({ message, folders, folder }: { message: MessageView; folders: Folder[]; folder: number | null }) {
  const { data, t, tell, call, locale } = useLink()
  const save = useSave()
  const [isOpen, setOpen] = useState(false)
  const place = useRef<HTMLTableCellElement>(null)
  const name = message.file?.name ?? ''
  const show = () => tell('go', pathOf(data.room, { at: message.thread ?? message.id, thread: message.thread }))
  const move = async (into: number | null) => {
    const { ok, reason } = await call(`/c/${data.room}/filed`, { events: [message.id], folder: into })
    if (!ok) tell('say', reason)
  }
  const places = [...(folder === null ? [] : [{ id: 'out', label: t('folder.out') }]), ...folders.filter((one) => one.id !== folder).map((one) => ({ id: String(one.id), label: `${t('folder.move')} ${one.name}` }))]
  const items = [{ id: 'show', label: t('files.show') }, ...(data.canBegin ? places.map((one, at) => ({ ...one, apart: at === 0 })) : [])]
  const choose = (id: string) => (id === 'show' ? show() : void move(id === 'out' ? null : Number(id)))
  return (
    <tr>
      <td><button type="button" className="link" onClick={() => save(message)}><Icon name="file" /> <span className="name">{name}</span></button></td>
      <td>{message.name}</td>
      <td><button type="button" className="link plain" title={t('files.show')} onClick={show}>{whenOf(message.at, locale)}</button></td>
      <td>{message.file && message.file.size > 0 ? sizeOf(message.file.size) : ''}</td>
      <td ref={place} className="doings">
        <Tool icon="more" label={t('folder.actions').replace('{name}', name)} expanded={isOpen} onPress={() => setOpen(!isOpen)} />
        {isOpen ? <Choices anchor={place} label={name} items={items} onChoose={choose} onClose={() => setOpen(false)} /> : null}
      </td>
    </tr>
  )
}

export function FileList() {
  const { data, t, tell } = useLink()
  const { folder, folders, messages, sort, down, skip, more } = data.files ?? NONE
  const order: Order = { by: sort as Column, down }
  const files = inOrder(messages, order)
  const titles: Record<Column, string> = { name: t('files.name'), by: t('files.by'), when: t('files.when'), size: t('files.size') }
  const show = (next: Record<string, string | number | null>) => tell('files', { skip: null, ...next })
  const arrange = (by: Column) => show({ sort: by, down: String(by === sort ? !down : by === 'when' || by === 'size') })
  const inside = folders.find((one) => one.id === folder)
  const shown = inside || skip > 0 ? [] : folders
  return (
    <section className="pane main" aria-label={t('tabs.files')}>
      {data.canBegin ? <Sharing /> : null}
      {inside ? <nav className="way" aria-label={inside.name}><button type="button" className="link" onClick={() => show({ folder: null })}><Icon name="back" /> {t('folder.all')}</button><b>{inside.name}</b></nav> : null}
      {files.length + shown.length === 0 ? <p className="choose">{t(inside ? 'folder.empty' : 'files.none')}</p> : (
        <div className="feed">
          <table className="file-list">
            <thead><tr>{COLUMNS.map((id) => <th key={id} scope="col" aria-sort={id === sort ? (down ? 'descending' : 'ascending') : undefined}><button type="button" onClick={() => arrange(id)}>{titles[id]}{id === sort ? <span className={down ? 'sorted down' : 'sorted'}><Icon name="fold" /></span> : null}</button></th>)}<td className="doings" /></tr></thead>
            <tbody>
              {shown.map((one) => <FolderRow key={one.id} folder={one} onOpen={() => show({ folder: one.id })} />)}
              {files.map((message) => <FileRow key={message.id} message={message} folders={folders} folder={folder} />)}
            </tbody>
          </table>
          {skip > 0 || more ? (
            <p className="turning">
              {skip > 0 ? <button type="button" className="button" onClick={() => show({ skip: skip > PER_PAGE ? skip - PER_PAGE : null })}>{t('files.previous')}</button> : null}
              {more ? <button type="button" className="button" onClick={() => show({ skip: skip + PER_PAGE })}>{t('files.next')}</button> : null}
            </p>
          ) : null}
        </div>
      )}
    </section>
  )
}
