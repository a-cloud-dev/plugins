import { Button, Checkbox, IconButton, Menu, NameField, Popover, Row, Stack, Text, useState, useT, useVisit } from '@a-cloud/ui'
import { Confirm } from '../shared/Confirm.tsx'
import type { Act } from '../shared/act.ts'
import { count, fill } from '../shared/format.ts'
import { listPath, withQuery } from '../shared/paths.ts'
import { canWrite, type FrameData, type Query, type Row as Person } from '../shared/types.ts'

type Props = { frame: FrameData; query: Query; rows: Person[]; total: number; ids: number[]; act: Act; onSelect: (ids: number[]) => void }
type Opened = 'labels' | 'delete' | null

const EXPORT_BY_ID = 150

function LabelChoice({ frame, rows, ids, act, onClose }: Pick<Props, 'frame' | 'rows' | 'ids' | 'act'> & { onClose: () => void }) {
  const t = useT()
  const known = rows.filter((row) => ids.includes(row.id))
  const [marked, mark] = useState<string[]>(frame.labels.map((label) => label.name).filter((name) => known.length > 0 && known.every((row) => row.labels.includes(name))))
  const [fresh, setFresh] = useState<string[]>([])
  const [before] = useState(marked)
  const names = [...frame.labels.map((label) => label.name), ...fresh]
  const save = async () => {
    const add = marked.filter((name) => !before.includes(name))
    const remove = before.filter((name) => !marked.includes(name))
    if (add.length + remove.length > 0 && !(await act.run('put', '/labels/apply', { ids, add, remove }))) return
    onClose()
  }
  const create = (name: string) => {
    const wanted = name.trim()
    if (wanted === '' || names.includes(wanted)) return
    setFresh([...fresh, wanted])
    mark([...marked, wanted])
  }
  return (
    <Popover label={t('labels.choose')} onClose={onClose}>
      <Stack gap={2}>
        {names.map((name) => (
          <Checkbox key={name} label={name} checked={marked.includes(name)} onChange={(on) => mark(on ? [...marked, name] : marked.filter((one) => one !== name))} />
        ))}
        <NameField key={fresh.length} label={t('label.new')} placeholder={t('label.new')} onSave={create} onCancel={onClose} />
        <Button variant="filled" disabled={act.busy} onPress={() => void save()}>
          {t('apply')}
        </Button>
      </Stack>
    </Popover>
  )
}

export function Selection({ frame, query, rows, total, ids, act, onSelect }: Props) {
  const t = useT()
  const visit = useVisit()
  const [opened, open] = useState<Opened>(null)
  const others = frame.books.filter((book) => canWrite(book) && book.id !== query.book)
  const canMove = frame.books.filter(canWrite).length > 1
  const everyone = async () => {
    const all = await act.ask<number[]>(withQuery('/ids', { q: query.q, label: query.label, book: query.book, view: query.view }), [])
    if (all.length > 0) onSelect(all)
  }
  const finish = (done: boolean) => {
    if (done) onSelect([])
    open(null)
  }
  const choose = (item: string) => {
    const [action, book] = item.split(':', 2)
    if (action === 'delete') return open('delete')
    if (action === 'star' || action === 'unstar') return void act.run('put', '/star', { ids, on: action === 'star' })
    if (action === 'export') return void visit('get', ids.length > EXPORT_BY_ID ? withQuery('/exchange', { label: query.label, book: query.book }) : withQuery('/exchange', { ids: ids.join(',') }))
    void act.run('post', '/move', { ids, book, copy: action === 'copy' }).then(finish)
  }
  const items = [
    { id: 'star', label: t('star'), icon: 'star' as const },
    { id: 'unstar', label: t('unstar') },
    { id: 'export', label: t('export'), icon: 'download' as const },
    ...(canMove ? others.flatMap((book) => [{ id: `move:${book.id}`, label: fill(t('move.to'), { book: book.name }) }, { id: `copy:${book.id}`, label: fill(t('copy.to'), { book: book.name }) }]) : []),
    { id: 'delete', label: t('delete'), icon: 'trash' as const, danger: true, separator: true },
  ]
  return (
    <Stack gap={2}>
      <Row gap={2} wrap>
        <IconButton icon="close" label={t('selection.clear')} onPress={() => onSelect([])} />
        <Text>{fill(t('selection.count'), { n: count(t, ids.length) })}</Text>
        {ids.length < total ? (
          <Button variant="text" onPress={() => void everyone()}>
            {fill(t('selection.all'), { n: count(t, total) })}
          </Button>
        ) : null}
        <Button onPress={() => open(opened === 'labels' ? null : 'labels')}>{t('nav.labels')}</Button>
        {ids.length > 1 && ids.length <= 20 ? <Button onPress={() => void visit('get', withQuery('/merge/chosen', { ids: ids.join(',') }))}>{t('merge')}</Button> : null}
        <Menu label={t('more')} icon="more" items={items} onChoose={choose} />
      </Row>
      {opened === 'labels' ? <LabelChoice frame={frame} rows={rows} ids={ids} act={act} onClose={() => open(null)} /> : null}
      {opened === 'delete' ? (
        <Confirm
          question={fill(t(ids.length === 1 ? 'delete.sure.one' : 'delete.sure'), { n: count(t, ids.length) })}
          action={t('delete')}
          busy={act.busy}
          onCancel={() => open(null)}
          onConfirm={() => void act.run('post', '/delete', { ids }).then(finish)}
        />
      ) : null}
    </Stack>
  )
}

export const cleared = (query: Query): string => listPath({ ...query, q: '', page: 0 })
