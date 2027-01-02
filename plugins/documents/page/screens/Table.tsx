import type { ComponentProps } from 'react'
import { Table as Sheet, useT } from '@a-cloud/ui'
import type { Row, Shelf } from '../generated.ts'
import { useDue } from './dues.ts'
import { written } from './numbers.ts'
import { useOwn } from './own.ts'
import { nameOf, useFields, useMoney, useSaid } from './said.ts'
import { signalOf } from './tags.ts'
import type { Browsing } from './useShelf.ts'

const MOST_COLUMNS = 14
const MOST_TAGS = 3

type Cell = ComponentProps<typeof Sheet>['rows'][number]['cells'][number]

export function Table({ shelf, browsing }: { shelf: Shelf; browsing: Browsing }) {
  const t = useT()
  const said = useSaid()
  const money = useMoney()
  const { shown } = useOwn()
  const { saidOf, signalOf: dueSignal } = useDue()
  const { linesOf } = useFields(shelf)
  const { rows, total, shown: size, wanted, tags, archive, state } = shelf
  const { chosen, setChosen, setOpen, open } = browsing
  const part = wanted.part ?? 0
  const own = shelf.fields.filter((field) => field.is_column).slice(0, MOST_COLUMNS)
  const isEnd = (sort: string) => (sort === 'number' || sort === 'money' ? ('end' as const) : undefined)
  const cellsOf = (row: Row): Cell[] => {
    const [title, below] = linesOf(row)
    return [
      { text: title, below: said(row) || below },
      money(row),
      ...(archive ? [typeof row.archived?.number === 'number' ? written(archive.prefix, row.archived.number) : ''] : []),
      ...own.map((field) => shown(field, row.own.find((one) => one.field === field.id)?.text ?? '')),
      ...(state.due > 0 ? [row.due && !row.due.done ? { kind: 'chip' as const, label: saidOf(row.due), signal: dueSignal(row.due) } : ''] : []),
      row.tags.slice(0, MOST_TAGS).map((id) => ({ kind: 'tag' as const, label: nameOf(tags, id), signal: signalOf(shelf, id) })),
      { kind: 'date', value: row.date },
    ]
  }
  const order = wanted.order ?? 'newest'
  const sort = order === 'name' ? { column: 'title', descending: false } : order === 'added' ? undefined : { column: 'date', descending: order === 'newest' }
  return (
    <Sheet
      label={t('all')}
      columns={[
        { key: 'title', title: t('document'), grow: true, sortable: true },
        { key: 'amount', title: t('amount'), align: 'end', hideOnNarrow: true },
        ...(archive ? [{ key: 'archive', title: t('archive.number'), hideOnNarrow: true }] : []),
        ...own.map((field) => ({ key: `own-${field.id}`, title: field.name, align: isEnd(field.sort), hideOnNarrow: true })),
        ...(state.due > 0 ? [{ key: 'due', title: t('due'), hideOnNarrow: true }] : []),
        { key: 'tags', title: t('tags'), hideOnNarrow: true },
        { key: 'date', title: t('date'), align: 'end', sortable: true },
      ]}
      rows={rows.map((row) => ({ id: String(row.id), cells: cellsOf(row) }))}
      sort={sort}
      onSort={({ column, descending }) => browsing.narrow({ order: column === 'title' ? 'name' : descending ? 'newest' : 'oldest' })}
      selectable
      selected={chosen}
      onSelect={setChosen}
      current={open === null ? undefined : String(open)}
      onPress={(id) => setOpen(Number(id))}
      page={total > size ? { from: part * size + 1, to: part * size + rows.length, total } : undefined}
      onPage={(way) => browsing.show({ ...wanted, part: way === 'next' ? part + 1 : Math.max(0, part - 1) })}
    />
  )
}
