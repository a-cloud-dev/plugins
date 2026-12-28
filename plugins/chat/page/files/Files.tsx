import { Button, CommandPicker, Crumbs, DropArea, Empty, FileField, IconButton, Row, Stack, Table, Tabs, useState, useT } from '@a-cloud/ui'
import type { Frame as FrameData, Talk } from '../generated.ts'
import { Bar } from '../room/Bar.tsx'
import type { Wished } from '../room/Wishes.tsx'
import type { Act } from '../shared/act.ts'
import { searchPath } from '../shared/finding.ts'
import { startCall } from '../shared/keys.ts'
import { isChannel, pathOf } from '../shared/rooms.ts'
import { columnsOf, foldersOf, pageOf, rowsOf, turned } from './rows.ts'
import { useFiles } from './useFiles.ts'

type Props = { data: Talk; files: NonNullable<Talk['files']>; frame: FrameData; act: Act; onWish: (wished: Wished) => void; onKey: (does: string, value?: string) => void }

function Moving({ files: { folder, folders }, onChoose, onClose }: { files: Props['files']; onChoose: (into: number | null) => void; onClose: () => void }) {
  const t = useT()
  const places = [...(folder === null ? [] : [{ id: 'out', label: t('folder.out') }]), ...folders.filter((one) => one.id !== folder).map((one) => ({ id: String(one.id), label: one.name }))]
  const choose = (into: string) => {
    onChoose(into === 'out' ? null : Number(into))
    onClose()
  }
  return <CommandPicker label={t('folder.move')} placeholder={t('folder.move')} open options={places} onChoose={choose} onClose={onClose} />
}

export function Files({ data, files, frame, act, onWish, onKey }: Props) {
  const t = useT()
  const [moving, move] = useState<string | null>(null)
  const [round, setRound] = useState(0)
  const does = useFiles(data, files, act)
  const { room, head, list } = data
  const { folder, folders } = files
  const canAdd = head.can_send && head.can_begin
  const inside = folders.find((one) => one.id === folder)
  const at = (more: Record<string, string | null> = {}) => pathOf(room.id, { list, ...more })
  const press = (id: string) => {
    if (id.startsWith('folder:')) return does.show({ folder: id.slice(7) })
    const message = files.messages.find((one) => one.id === id)
    if (message?.file?.ready && message.file.media_type.startsWith('image/')) onWish({ wish: 'file', message, more: [] })
    else if (message) void does.save(message)
  }
  const choose = ({ row, action }: { row: string; action: string }) => {
    if (action === 'move') return move(row)
    if (action === 'edit') return onKey('folder', `${row.slice(7)}:${folders.find((one) => `folder:${one.id}` === row)?.name ?? ''}`)
    const message = files.messages.find((one) => one.id === row)
    if (message) act.go(pathOf(room.id, { at: message.thread ?? message.id, thread: message.thread }))
  }
  const add = (picked: Parameters<typeof does.add>[0]) => {
    setRound((before) => before + 1)
    void does.add(picked)
  }
  const field = canAdd ? <FileField key={round} label="" multiple onChange={add} /> : null
  return (
    <>
      <Bar data={data} frame={frame} act={act} onHere={(words) => act.go(searchPath(`in:"${room.name}" ${words}`))}>
        {canAdd && head.members.length > 1 ? <IconButton icon="phone" label={t('meeting.meetNow')} onPress={() => void startCall(act, room.id)} /> : null}
      </Bar>
      <Stack gap={3}>
        <Tabs label={t('tabs.title')} active="files" items={[{ id: 'chat', label: t(isChannel(room) ? 'tabs.posts' : 'tabs.chat'), to: at() }, { id: 'files', label: t('tabs.files'), to: at({ panel: 'files' }) }]} />
        {inside ? <Crumbs label={t('folder.all')} items={[{ label: t('folder.all'), to: at({ panel: 'files' }) }, { label: inside.name }]} /> : null}
        {canAdd ? <DropArea label={t('files.drop')} onDrop={add} /> : null}
        {files.messages.length + foldersOf(files).length === 0 ? (
          <Empty icon="file" title={t(inside ? 'folder.empty' : 'files.none')}>{field}</Empty>
        ) : (
          <>
            {canAdd ? <Row gap={2}>{field}{inside ? null : <Button onPress={() => onKey('folder', '')}>{t('folder.new')}</Button>}</Row> : null}
            <Table
              label={t('tabs.files')}
              columns={columnsOf(t)}
              rows={rowsOf(files, canAdd, t)}
              sort={{ column: files.sort, descending: files.down }}
              page={pageOf(files)}
              onSort={({ column, descending }) => does.show({ sort: column, down: String(descending) })}
              onPage={(way) => does.show({ skip: turned(files.skip, way) })}
              onPress={press}
              onAction={choose}
            />
          </>
        )}
      </Stack>
      {moving === null ? null : <Moving files={files} onClose={() => move(null)} onChoose={(into) => does.move(moving, into)} />}
    </>
  )
}
