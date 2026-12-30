import { Button, CommandPicker, Crumbs, DropArea, Empty, FileField, Row, Table, Text, useNarrow, useState, useT } from '@a-cloud/ui'
import type { Talk } from '../generated.ts'
import type { Wished } from '../room/Wishes.tsx'
import type { Act } from '../shared/act.ts'
import { isPicture } from '../shared/carried.ts'
import { Inset } from '../shared/Inset.tsx'
import { pathOf } from '../shared/rooms.ts'
import { Linking } from './Linking.tsx'
import { columnsOf, foldersOf, pageOf, rowsOf, turned } from './rows.ts'
import { useFiles } from './useFiles.ts'

type Props = { data: Talk; files: NonNullable<Talk['files']>; act: Act; onWish: (wished: Wished) => void; onKey: (does: string, value?: string) => void }

function Moving({ files: { folder, folders }, onChoose, onClose }: { files: Props['files']; onChoose: (into: number | null) => void; onClose: () => void }) {
  const t = useT()
  const places = [...(folder === null ? [] : [{ id: 'out', label: t('folder.out') }]), ...folders.filter((one) => one.id !== folder).map((one) => ({ id: String(one.id), label: one.name }))]
  const choose = (into: string) => {
    onChoose(into === 'out' ? null : Number(into))
    onClose()
  }
  return <CommandPicker label={t('folder.move')} placeholder={t('folder.move')} open options={places} onChoose={choose} onClose={onClose} />
}

export function Files({ data, files, act, onWish, onKey }: Props) {
  const t = useT()
  const [moving, move] = useState<string | null>(null)
  const [round, setRound] = useState(0)
  const does = useFiles(data, files, act)
  const { room, head, list } = data
  const { folder, folders } = files
  const isNarrow = useNarrow()
  const mayAdd = head.can_send && head.can_begin
  const canAdd = mayAdd && does.isOpen
  const isUntold = mayAdd && (does.state === 'unsure' || (does.state === 'asking' && isNarrow))
  const shelf = folders.find((one) => one.id === folder)
  const at = (more: Record<string, string | null> = {}) => pathOf(room.id, { list, ...more })
  const press = (id: string) => {
    if (id.startsWith('folder:')) return does.show({ folder: id.slice(7) })
    const message = files.messages.find((one) => one.id === id)
    if (message?.file && (message.file.node !== null || (message.file.ready && isPicture(message)))) onWish({ wish: 'file', message, more: [] })
    else if (message) void does.save(message)
  }
  const choose = ({ row, action }: { row: string; action: string }) => {
    if (action === 'move') return move(row)
    if (action === 'edit') return onKey('folder', `${row.slice(7)}:${folders.find((one) => `folder:${one.id}` === row)?.name ?? ''}`)
    const message = files.messages.find((one) => one.id === row)
    if (message && (action === 'keep' || action === 'share')) return onWish({ wish: action, message, more: [] })
    if (action === 'copy') return does.copy(row)
    if (message) act.go(pathOf(room.id, { at: message.thread ?? message.id, thread: message.thread }))
  }
  const add = (picked: Parameters<typeof does.add>[0]) => {
    setRound((before) => before + 1)
    void does.add(picked)
  }
  const inside = isUntold ? <Row gap={2} wrap><Text tone="muted">{t('files.inside')}</Text><Button onPress={() => act.go(pathOf(room.id))}>{t('files.toChat')}</Button></Row> : null
  const field = canAdd ? <Row gap={2} wrap><FileField key={round} label="" multiple onChange={add} />{room.encrypted ? null : <Linking onAdd={(node) => void does.link(node)} />}</Row> : inside
  return (
    <>
      <Inset>
        {shelf ? <Crumbs label={t('folder.all')} items={[{ label: t('folder.all'), to: at({ panel: 'files' }) }, { label: shelf.name }]} /> : null}
        {canAdd ? <DropArea label={t('files.drop')} onDrop={add} /> : null}
        {files.messages.length + foldersOf(files).length === 0 ? (
          <Empty icon="file" title={t(shelf ? 'folder.empty' : 'files.none')}>{field}</Empty>
        ) : (
          <>
            {mayAdd ? <Row gap={2} wrap>{field}{shelf ? null : <Button onPress={() => onKey('folder', '')}>{t('folder.new')}</Button>}</Row> : null}
            {isNarrow && files.sort !== 'when' ? <Row><Button variant="quiet" onPress={() => does.show({ sort: 'when', down: 'true' })}>{t('files.newest')}</Button></Row> : null}
            {files.partly ? <Text tone="muted">{t('files.partly')}</Text> : null}
            <Table
              label={t('tabs.files')}
              columns={columnsOf(t, isNarrow)}
              rows={rowsOf(files, mayAdd, t)}
              sort={isNarrow && files.sort === 'when' ? undefined : { column: files.sort, descending: files.down }}
              page={pageOf(files)}
              onSort={({ column, descending }) => does.show({ sort: column, down: String(descending) })}
              onPage={(way) => does.show({ skip: turned(files.skip, way) })}
              onPress={press}
              onAction={choose}
            />
          </>
        )}
      </Inset>
      {moving === null ? null : <Moving files={files} onClose={() => move(null)} onChoose={(into) => does.move(moving, into)} />}
    </>
  )
}
