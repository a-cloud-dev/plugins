import { Button, Empty, SelectionBar, Table, Text, useState, useFormat, useT, useVisit } from '@a-cloud/ui'
import { Confirm } from '../shared/Confirm.tsx'
import { Frame } from '../shared/Frame.tsx'
import { useAct } from '../shared/act.ts'
import { pageOf, short, turned } from '../shared/format.ts'
import { withQuery } from '../shared/paths.ts'
import type { Events, FrameData, Outcome } from '../shared/types.ts'

type BinData = { frame: FrameData; events: Events }

function Removed({ events, ids, onSelect, onRestore, onPage }: { events: Events; ids: string[]; onSelect: (ids: string[]) => void; onRestore: (id: number) => void; onPage: (page: number) => void }) {
  const t = useT()
  const { when } = useFormat()
  const columns = [
    { key: 'name', title: t('column.name'), grow: true },
    { key: 'who', title: t('bin.who'), hideOnNarrow: true },
    { key: 'at', title: t('bin.at') },
  ]
  const rows = events.rows.map((event) => ({
    id: String(event.id),
    cells: [[{ kind: 'avatar' as const, name: short(event.name, 100) || '?' }, { kind: 'text' as const, text: short(event.name, 200) || t('nameless') }], event.mine ? t('me') : (event.who ?? t('elsewhere')), when(event.at)],
    actions: event.restorable ? [{ id: 'restore', icon: 'clock' as const, label: t('restore') }] : undefined,
  }))
  return <Table label={t('nav.bin')} columns={columns} rows={rows} selectable selected={ids} onSelect={onSelect} onAction={({ row }) => onRestore(Number(row))} page={pageOf(events, 50)} onPage={(way) => onPage(turned(events.page, way))} />
}

export function Bin({ frame, events }: BinData) {
  const t = useT()
  const { count, fill, many } = useFormat()
  const act = useAct()
  const visit = useVisit()
  const [ids, select] = useState<string[]>([])
  const [doomed, doom] = useState<number[] | 'all' | null>(null)
  const here = withQuery('/bin', { page: events.page })
  const restore = async (chosen: number[]) => {
    const done = await act.tell<Outcome>('/restore', { ids: chosen }, ({ restored }) => many('bin.restored', restored))
    if (!done) return
    select([])
    await visit('get', here)
  }
  const forget = async () => {
    if (!(await act.run('delete', '/bin', { ids: doomed === 'all' ? null : doomed }))) return
    doom(null)
    select([])
  }
  const several = fill('bin.forget.sure', { n: count(doomed === 'all' ? events.total : (doomed?.length ?? 0)) })
  return (
    <Frame title={t('nav.bin')} frame={frame} at="bin" act={act} here={here} actions={events.total > 0 ? <Button onPress={() => doom('all')}>{t('bin.empty')}</Button> : null}>
      {events.total > 0 ? (
        <Text tone="muted">{fill('bin.keep', { n: 30 })}</Text>
      ) : (
        <Empty icon="trash" title={t('bin.none')} body={fill('bin.keep', { n: 30 })} />
      )}
      <SelectionBar count={ids.length} onClear={() => select([])}>
        <Button disabled={act.busy} onPress={() => void restore(ids.map(Number))}>
          {t('restore')}
        </Button>
        <Button variant="danger" onPress={() => doom(ids.map(Number))}>
          {t('bin.forget')}
        </Button>
      </SelectionBar>
      {doomed === null ? null : <Confirm question={several} action={t('bin.forget')} busy={act.busy} onConfirm={() => void forget()} onCancel={() => doom(null)} />}
      {events.rows.length === 0 ? null : (
        <Removed events={events} ids={ids} onSelect={select} onRestore={(id) => void restore([id])} onPage={(page) => void visit('get', withQuery('/bin', { page }))} />
      )}
    </Frame>
  )
}
