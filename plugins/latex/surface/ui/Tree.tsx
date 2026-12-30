import { Icon } from '@a-cloud/ui/surface-react'
import { useRef, useState, type DragEvent, type KeyboardEvent, type MouseEvent } from 'react'
import { mayWrite, type Entry } from '../core/given.ts'
import { isHidden } from '../core/linked.ts'
import { useStore } from '../core/store.ts'
import { useWords, type Words } from '../core/words.ts'
import { useAround } from './around.ts'
import { FileSign } from './FileSign.tsx'
import { isDocument } from './converting.ts'
import { isPacked } from './unpacking.ts'
import { hasFiles, type Filing } from './filing.ts'
import { Key } from './Key.tsx'
import { forJournal, zip } from './zipping.ts'
import { folderOf, joinedPath, nameOf, rowsOf, type Row } from './tree.ts'

const LINKED: Words = ['Linked from Files', 'Verknüpft aus Dateien']
const HIDDEN: Words = ['Lies in Files, you may not see it', 'Liegt in Dateien, du darfst es nicht sehen']

type Props = { filing: Filing; onOpen: () => void; onFind: () => void }

export function Tree({ filing, onOpen, onFind }: Props) {
  const around = useAround()
  const { work } = around
  const say = useWords()
  const { entries, active, main, role } = useStore(work.seen)
  const [closed, setClosed] = useState<ReadonlySet<string>>(new Set())
  const [chosen, setChosen] = useState<string | null>(null)
  const input = useRef<HTMLInputElement>(null)
  const mayChange = mayWrite({ role })
  const rows = rowsOf(entries, closed)
  const marked = work.entry(chosen) ?? work.entry(active)
  const fold = (path: string) => setClosed((before) => new Set(before.has(path) ? [...before].filter((one) => one !== path) : [...before, path]))
  const press = ({ entry }: Row) => {
    setChosen(entry.id)
    if (entry.kind === 'folder') return fold(entry.path)
    if (entry.kind === 'text') work.open(entry.id)
    else if (entry.kind === 'linked') return work.surface.send('linked', entry.id)
    else void work.surface.download(nameOf(entry.path)).catch(() => undefined)
    onOpen()
  }
  const menu = async (at: MouseEvent | KeyboardEvent, entry: Entry) => {
    setChosen(entry.id)
    const isMain = entry.path === main
    const wanted = await work.surface.menu(
      [
        ...(entry.path.endsWith('.tex') ? [{ id: 'main', label: say(['Use as main file', 'Als Hauptdatei nehmen']), icon: 'star', checked: isMain } as const] : []),
        ...(isDocument(entry.path) && entry.kind !== 'folder' ? [{ id: 'turn', label: say(['Make LaTeX of it', 'In LaTeX umwandeln']), icon: 'refresh' } as const] : []),
        ...(isPacked(entry.path) && entry.kind === 'file' ? [{ id: 'unpack', label: say(['Unpack here', 'Hier entpacken']), icon: 'archive' } as const] : []),
        { id: 'rename', label: say(['Rename or move', 'Umbenennen oder verschieben']), icon: 'edit' },
        { id: 'remove', label: say(['Delete', 'Löschen']), icon: 'trash', danger: true },
      ],
      { at: at.nativeEvent, label: nameOf(entry.path) },
    )
    if (wanted === 'turn') void filing.turned(entry)
    if (wanted === 'unpack') void filing.unpacked(entry)
    if (wanted === 'main') filing.main(entry)
    if (wanted === 'rename') void filing.rename(entry)
    if (wanted === 'remove') void filing.remove(entry)
  }
  const pack = async (at: MouseEvent) => {
    const wanted = await work.surface.menu(
      [
        { id: 'all', label: say(['All files', 'Alle Dateien']), icon: 'archive' },
        { id: 'journal', label: say(['For a journal, with the finished list of sources', 'Zum Einreichen, mit der fertigen Liste der Quellen']), icon: 'send' },
      ],
      { at: at.nativeEvent, label: say(['Download as zip', 'Als Zip herunterladen']) },
    )
    if (wanted === 'all') void zip(around)
    if (wanted === 'journal') void forJournal(around)
  }
  const drop = (event: DragEvent, folder: string) => {
    event.preventDefault()
    event.stopPropagation()
    if (!mayChange) return
    if (event.dataTransfer.files.length > 0) return void filing.bring([...event.dataTransfer.files], folder)
    const moved = work.entry(event.dataTransfer.getData('text/plain'))
    if (moved && folderOf(moved) !== folder) work.surface.send('entry', { kind: 'rename', id: moved.id, path: joinedPath(folder, nameOf(moved.path)) })
  }
  const step = (event: KeyboardEvent<HTMLElement>) => {
    const buttons = [...event.currentTarget.querySelectorAll<HTMLButtonElement>('.name')]
    const at = buttons.findIndex((one) => one === document.activeElement)
    const row = rows[at]
    const to = { ArrowDown: at + 1, ArrowUp: at - 1, Home: 0, End: buttons.length - 1 }[event.key]
    if (to !== undefined) buttons[Math.max(0, Math.min(buttons.length - 1, to))]?.focus()
    else if (row && mayChange && event.key === 'F2') void filing.rename(row.entry)
    else if (row && mayChange && event.key === 'Delete') void filing.remove(row.entry)
    else if (row?.entry.kind === 'folder' && ((event.key === 'ArrowLeft' && row.isOpen) || (event.key === 'ArrowRight' && !row.isOpen))) fold(row.entry.path)
    else return
    event.preventDefault()
  }
  return (
    <section className="tree" aria-label={say(['Files', 'Dateien'])} onDragOver={(event) => (hasFiles(event.dataTransfer) || mayChange) && event.preventDefault()} onDrop={(event) => drop(event, '')}>
      <header className="strip">
        <h2>{say(['Files', 'Dateien'])}</h2>
        <span className="room" />
        {mayChange ? (
          <>
            <Key icon="plus" words={['New file', 'Neue Datei']} onPress={() => void filing.add(false, marked)} />
            <Key icon="folder" words={['New folder', 'Neuer Ordner']} onPress={() => void filing.add(true, marked)} />
            <Key icon="upload" words={['Bring files from this device', 'Dateien von diesem Gerät']} onPress={() => input.current?.click()} />
            <Key icon="open" words={['Take from Files', 'Aus Dateien nehmen']} onPress={() => work.surface.send('pick', folderOf(marked))} />
          </>
        ) : null}
        <span className="slim">
          <Key icon="search" words={['Search in all files', 'In allen Dateien suchen']} onPress={onFind} />
        </span>
        <Key icon="download" words={['Download as zip', 'Als Zip herunterladen']} onPress={(event) => void pack(event)} />
        <input ref={input} type="file" multiple hidden onChange={({ target }) => (void filing.bring([...(target.files ?? [])], folderOf(marked)), (target.value = ''))} />
      </header>
      <ul className="ac-scroll" onKeyDown={step}>
        {rows.map((row, at) => (
          <li key={row.entry.id} style={{ paddingInlineStart: row.depth * 16 }} aria-current={row.entry.id === active} draggable={mayChange} onDragStart={({ dataTransfer }) => dataTransfer.setData('text/plain', row.entry.id)} onDrop={(event) => drop(event, folderOf(row.entry))}>
            <button type="button" className="name" tabIndex={row.entry.id === active || (active === null && at === 0) ? 0 : -1} aria-expanded={row.entry.kind === 'folder' ? row.isOpen : undefined} onClick={() => press(row)} onContextMenu={(event) => (event.preventDefault(), mayChange && void menu(event, row.entry))}>
              <span className="turn" data-is={row.entry.kind !== 'folder' ? 'none' : row.isOpen ? 'open' : 'closed'} />
              <FileSign entry={row.entry} />
              <span>{row.name}</span>
              {row.entry.kind === 'linked' ? <span className="mark" role="img" aria-label={say(isHidden(row.entry) ? HIDDEN : LINKED)} title={say(isHidden(row.entry) ? HIDDEN : LINKED)}><Icon name={isHidden(row.entry) ? 'warning' : 'link'} size={14} /></span> : null}
              {row.entry.path === main ? <span className="ac-chip">{say(['Main', 'Haupt'])}</span> : null}
            </button>
            {mayChange ? <Key icon="more" words={[`More for ${row.name}`, `Mehr für ${row.name}`]} onPress={(event) => void menu(event, row.entry)} /> : null}
          </li>
        ))}
      </ul>
    </section>
  )
}
