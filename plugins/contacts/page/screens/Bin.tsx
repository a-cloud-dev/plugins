import { Button, Empty, Row, Table, Text, useState, useT, useVisit } from '@a-cloud/ui'
import { Pager } from '../parts/Pager.tsx'
import { Confirm } from '../shared/Confirm.tsx'
import { Bar } from '../shared/Bar.tsx'
import { Frame } from '../shared/Frame.tsx'
import { useAct } from '../shared/act.ts'
import { count, fill, when } from '../shared/format.ts'
import { withQuery } from '../shared/paths.ts'
import type { Events, FrameData, Outcome } from '../shared/types.ts'

export type BinData = { frame: FrameData; events: Events }

function Removed({ events, ids, onSelect, onRestore }: { events: Events; ids: string[]; onSelect: (ids: string[]) => void; onRestore: (id: number) => void }) {
  const t = useT()
  const columns = [
    { key: 'name', title: t('column.name'), grow: true },
    { key: 'who', title: t('bin.who'), hideOnNarrow: true },
    { key: 'at', title: t('bin.at') },
  ]
  const rows = events.rows.map((event) => ({
    id: String(event.id),
    cells: [[{ kind: 'avatar' as const, name: event.name.slice(0, 100) || '?' }, { kind: 'text' as const, text: event.name.slice(0, 200) || t('nameless') }], event.mine ? t('me') : (event.who ?? t('elsewhere')), when(t, event.at)],
    actions: event.restorable ? [{ id: 'restore', icon: 'clock' as const, label: t('restore') }] : undefined,
  }))
  return <Table label={t('nav.bin')} columns={columns} rows={rows} selectable selected={ids} onSelect={onSelect} onAction={({ row }) => onRestore(Number(row))} />
}

export function Bin({ frame, events }: BinData) {
  const t = useT()
  const act = useAct()
  const visit = useVisit()
  const [ids, select] = useState<string[]>([])
  const [doomed, doom] = useState<number[] | 'all' | null>(null)
  const here = withQuery('/bin', { page: events.page })
  const restore = async (chosen: number[]) => {
    const done = await act.tell<Outcome>('/restore', { ids: chosen }, ({ restored }) => fill(t(restored === 1 ? 'bin.restored.one' : 'bin.restored'), { n: count(t, restored) }))
    if (!done) return
    select([])
    await visit('get', here)
  }
  const forget = async () => {
    if (!(await act.run('delete', '/bin', { ids: doomed === 'all' ? null : doomed }))) return
    doom(null)
    select([])
  }
  const several = fill(t('bin.forget.sure'), { n: count(t, doomed === 'all' ? events.total : (doomed?.length ?? 0)) })
  return (
    <Frame title={t('nav.bin')} frame={frame} at="bin" act={act} here={here}>
      {events.total > 0 ? (
        <Bar hint={fill(t('bin.keep'), { n: 30 })}>
          <Button onPress={() => doom('all')}>{t('bin.empty')}</Button>
        </Bar>
      ) : (
        <Empty icon="trash" title={t('bin.none')} body={fill(t('bin.keep'), { n: 30 })} />
      )}
      {ids.length > 0 && doomed === null ? (
        <Row gap={2} wrap>
          <Text>{fill(t('selection.count'), { n: ids.length })}</Text>
          <Button variant="filled" disabled={act.busy} onPress={() => void restore(ids.map(Number))}>
            {t('restore')}
          </Button>
          <Button onPress={() => doom(ids.map(Number))}>{t('bin.forget')}</Button>
        </Row>
      ) : null}
      {doomed === null ? null : <Confirm question={several} action={t('bin.forget')} busy={act.busy} onConfirm={() => void forget()} onCancel={() => doom(null)} />}
      {events.rows.length === 0 ? null : (
        <Removed events={events} ids={ids} onSelect={select} onRestore={(id) => void restore([id])} />
      )}
      <Pager path="/bin" events={events} />
    </Frame>
  )
}
