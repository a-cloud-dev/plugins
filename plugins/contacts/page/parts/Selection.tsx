import { Button, Menu, SelectionBar, useEffect, useState, useFormat, useT, useVisit, type Format } from '@a-cloud/ui'
import { LabelTicks } from './LabelTicks.tsx'
import { WriteTo } from './WriteTo.tsx'
import { Confirm } from '../shared/Confirm.tsx'
import type { Act } from '../shared/act.ts'
import type { Texts } from '../shared/format.ts'
import { listPath, withQuery } from '../shared/paths.ts'
import { canWrite, type Book, type FrameData, type Query, type Row as Person } from '../shared/types.ts'

type Props = { frame: FrameData; query: Query; rows: Person[]; total: number; ids: number[]; act: Act; onSelect: (ids: number[]) => void; children: Children }
type Children = Parameters<typeof SelectionBar>[0]['resting']
type Opened = 'delete' | 'mail' | null

const MOST_MERGED = 20
const FORMATS = ['vcard', 'google', 'outlook']

function entries(t: Texts, { fill }: Format, others: Book[], hidden: boolean, isLocked: boolean) {
  const stars = [
    { id: 'star', label: t('star'), icon: 'star' as const },
    { id: 'unstar', label: t('unstar') },
  ]
  return [
    ...(isLocked ? [] : stars),
    ...FORMATS.map((format, index) => ({ id: `export:${format}`, label: fill('export.as', { format: t(`format.short.${format}`) }), icon: index === 0 ? ('download' as const) : undefined })),
    { id: 'print', label: t('print'), icon: 'print' as const },
    ...others.flatMap((book) => [...(isLocked ? [] : [{ id: `move:${book.id}`, label: fill('move.to', { book: book.name }) }]), { id: `copy:${book.id}`, label: fill('copy.to', { book: book.name }) }]),
    { id: hidden ? 'show' : 'hide', label: t(hidden ? 'list.show' : 'list.hide') },
    ...(isLocked ? [] : [{ id: 'delete', label: t('delete'), icon: 'trash' as const, danger: true, separator: true }]),
  ]
}

const MOST_IN_A_LINK = 1000

export function Selection({ frame, query, rows, total, ids, act, onSelect, children }: Props) {
  const t = useT()
  const format = useFormat()
  const visit = useVisit()
  const [opened, open] = useState<Opened>(null)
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
  const isTooMany = ids.length > MOST_IN_A_LINK
  const write = () => (isTooMany ? act.say(t('select.many')) : open('mail'))
  const choose = (item: string) => {
    const [action, book] = item.split(':', 2)
    if (action === 'print' && isTooMany && ids.length !== total) return act.say(t('select.many'))
    if (action === 'delete') return open('delete')
    if (action === 'star' || action === 'unstar') return void act.set('/star', { ids, on: action === 'star' })
    if (action === 'hide' || action === 'show') return void act.set('/hidden', { ids, on: action === 'hide' }, t(action === 'hide' ? 'hidden.done' : 'shown.done')).then(finish)
    if (action === 'print') return void visit('get', ids.length === total ? withQuery('/print', { q: query.q, label: query.label, book: query.book, view: query.view }) : withQuery('/print', { ids: inOrder() }))
    if (action === 'export') return void act.go('/export', { ids, format: book })
    void act.run('post', '/move', { ids, book, copy: action === 'copy' }).then(finish)
  }
  const known = rows.filter((row) => ids.includes(row.id))
  const areAllHere = known.length === ids.length
  const locked = new Set(frame.books.filter((book) => !canWrite(book)).map((book) => book.id))
  const isLocked = locked.has(query.book) || (areAllHere && known.every((row) => locked.has(row.book)))
  const items = entries(t, format, canMove || isLocked ? others : [], query.view === 'hidden', isLocked)
  const given = frame.labels.map((label) => label.name).filter((name) => name === query.label || (areAllHere && known.every((row) => row.labels.includes(name))))
  const some = known.flatMap((row) => row.labels).filter((name) => !given.includes(name))
  return (
    <>
      <SelectionBar count={ids.length} total={total} onAll={() => void everyone()} onClear={() => onSelect([])} resting={children}>
        {ids.length === 0 ? null : (
          <>
            <Button onPress={write}>{t('field.email')}</Button>
            {isLocked ? null : <LabelTicks key={ids.join()} button={t('nav.labels')} known={frame.labels.map((label) => label.name)} given={given} some={some} busy={act.busy} onSave={(add, remove) => void act.set('/labels/apply', { ids, add, remove })} />}
            {!isLocked && ids.length > 1 && ids.length <= MOST_MERGED ? <Button onPress={() => void visit('get', withQuery('/merge/chosen', { ids: ids.join(',') }))}>{t('merge')}</Button> : null}
            <Menu label={t('more')} icon="more" items={items} onChoose={choose} />
          </>
        )}
      </SelectionBar>
      {opened === 'mail' ? <WriteTo path={withQuery('/addresses', { ids: ids.join(',') })} act={act} onClose={() => open(null)} /> : null}
      {opened === 'delete' ? (
        <Confirm
          question={format.many('delete.sure', ids.length)}
          action={t('delete')}
          busy={act.busy}
          onCancel={() => open(null)}
          onConfirm={() => void act.run('post', '/delete', { ids }).then(finish)}
        />
      ) : null}
    </>
  )
}

export const cleared = (query: Query): string => listPath({ ...query, q: '', page: 0 })
