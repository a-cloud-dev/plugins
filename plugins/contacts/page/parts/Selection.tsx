import { Button, Checkbox, IconButton, Menu, NameField, Popover, Stack, useEffect, useState, useT, useVisit } from '@a-cloud/ui'
import { WriteTo } from './WriteTo.tsx'
import { Confirm } from '../shared/Confirm.tsx'
import type { Act } from '../shared/act.ts'
import { count, fill, type Texts } from '../shared/format.ts'
import { listPath, withQuery } from '../shared/paths.ts'
import { canWrite, type Book, type FrameData, type Query, type Row as Person } from '../shared/types.ts'

type Props = { frame: FrameData; query: Query; rows: Person[]; total: number; ids: number[]; act: Act; onSelect: (ids: number[]) => void }
type Opened = 'delete' | 'mail' | null

const FORMATS = ['vcard', 'google', 'outlook']

function LabelChoice({ frame, rows, ids, act, onClose }: Pick<Props, 'frame' | 'rows' | 'ids' | 'act'> & { onClose: () => void }) {
  const t = useT()
  const known = rows.filter((row) => ids.includes(row.id))
  const [marked, mark] = useState<string[]>(frame.labels.map((label) => label.name).filter((name) => known.length > 0 && known.every((row) => row.labels.includes(name))))
  const [fresh, setFresh] = useState<string[]>([])
  const [before] = useState(marked)
  const names = [...fresh, ...frame.labels.map((label) => label.name)]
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
    <Popover label={t('nav.labels')} onClose={onClose}>
      <Stack gap={2}>
        <Button variant="filled" disabled={act.busy} onPress={() => void save()}>
          {t('apply')}
        </Button>
        <NameField key={fresh.length} label={t('label.new')} placeholder={t('label.new')} onSave={create} onCancel={() => undefined} />
        {names.map((name) => (
          <Checkbox key={name} label={name} checked={marked.includes(name)} onChange={(on) => mark(on ? [...marked, name] : marked.filter((one) => one !== name))} />
        ))}
      </Stack>
    </Popover>
  )
}

function entries(t: Texts, others: Book[], hidden: boolean) {
  return [
    { id: 'mail', label: t('mail.write'), icon: 'inbox' as const },
    { id: 'star', label: t('star'), icon: 'star' as const },
    { id: 'unstar', label: t('unstar') },
    ...FORMATS.map((format, index) => ({ id: `export:${format}`, label: fill(t('export.as'), { format: t(`format.short.${format}`) }), icon: index === 0 ? ('download' as const) : undefined })),
    { id: 'print', label: t('print'), icon: 'print' as const },
    ...others.flatMap((book) => [{ id: `move:${book.id}`, label: fill(t('move.to'), { book: book.name }) }, { id: `copy:${book.id}`, label: fill(t('copy.to'), { book: book.name }) }]),
    { id: hidden ? 'show' : 'hide', label: t(hidden ? 'list.show' : 'list.hide') },
    { id: 'delete', label: t('delete'), icon: 'trash' as const, danger: true, separator: true },
  ]
}

export function useSelection({ frame, query, rows, total, ids, act, onSelect }: Props) {
  const t = useT()
  const visit = useVisit()
  const [opened, open] = useState<Opened>(null)
  const [round, setRound] = useState(0)
  useEffect(() => {
    if (ids.length === 0) open(null)
  }, [ids.length === 0])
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
  const inOrder = () => {
    const shown = rows.map((row) => row.id).filter((id) => ids.includes(id))
    return [...shown, ...ids.filter((id) => !shown.includes(id))].join(',')
  }
  const choose = (item: string) => {
    const [action, book] = item.split(':', 2)
    if (action === 'delete' || action === 'mail') return open(action)
    if (action === 'star' || action === 'unstar') return void act.run('put', '/star', { ids, on: action === 'star' })
    if (action === 'hide' || action === 'show') return void act.run('put', '/hidden', { ids, on: action === 'hide' }, t(action === 'hide' ? 'hidden.done' : 'shown.done')).then(finish)
    if (action === 'print') return void visit('get', ids.length === total ? withQuery('/print', { q: query.q, label: query.label, book: query.book, view: query.view }) : withQuery('/print', { ids: inOrder() }))
    if (action === 'export') return void act.go('/export', { ids, format: book })
    void act.run('post', '/move', { ids, book, copy: action === 'copy' }).then(finish)
  }
  const items = entries(t, canMove ? others : [], query.view === 'hidden')
  const actions = (
    <>
        <IconButton icon="close" label={t('selection.clear')} onPress={() => onSelect([])} />
        {ids.length < total ? (
          <Button variant="text" onPress={() => void everyone()}>
            {fill(t('selection.all'), { n: count(t, total) })}
          </Button>
        ) : null}
        <LabelChoice key={`${round}:${ids.join()}`} frame={frame} rows={rows} ids={ids} act={act} onClose={() => setRound(round + 1)} />
        {ids.length > 1 && ids.length <= 20 ? <Button onPress={() => void visit('get', withQuery('/merge/chosen', { ids: ids.join(',') }))}>{t('merge')}</Button> : null}
        <Menu label={t('more')} icon="more" items={items} onChoose={choose} />
    </>
  )
  const asked = ids.length === 0 ? null : (
    <>
      {opened === 'mail' ? <WriteTo path={withQuery('/addresses', { ids: ids.join(',') })} act={act} onClose={() => open(null)} /> : null}
      {opened === 'delete' ? (
        <Confirm
          question={fill(t(ids.length === 1 ? 'delete.sure.one' : 'delete.sure'), { n: count(t, ids.length) })}
          action={t('delete')}
          busy={act.busy}
          onCancel={() => open(null)}
          onConfirm={() => void act.run('post', '/delete', { ids }).then(finish)}
        />
      ) : null}
    </>
  )
  return { actions, asked, heading: fill(t('selection.count'), { n: count(t, ids.length) }) }
}

export const cleared = (query: Query): string => listPath({ ...query, q: '', page: 0 })
