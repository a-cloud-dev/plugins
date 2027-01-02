import { List, ListItem, useFormat, useT, type TrailMark } from '@a-cloud/ui'
import type { Row, Shelf } from '../generated.ts'
import { useDue } from './dues.ts'
import { frontOf, nameOf, useFields, useMoney, useSaid } from './said.ts'
import { signalOf } from './tags.ts'
import type { Browsing } from './useShelf.ts'

export function Rows({ shelf, browsing, tiles }: { shelf: Shelf; browsing: Browsing; tiles: boolean }) {
  const t = useT()
  const { fill, when } = useFormat()
  const said = useSaid()
  const money = useMoney()
  const { saidOf, signalOf: dueSignal } = useDue()
  const { linesOf } = useFields(shelf)
  const { rows, total, shown, wanted, tags } = shelf
  const { chosen, setChosen, setOpen, open } = browsing
  const part = wanted.part ?? 0
  const isInbox = wanted.show === 'open'
  const about = (row: Row): string => {
    const { passage } = row
    if (passage) return `${fill('page', { number: String(passage.page) })}: ${passage.before}${passage.word}${passage.after}`
    const isOpen = tiles && row.about.proposed.length > 0 && !isInbox
    return [linesOf(row)[1], isInbox && row.about.dated ? when(row.date, 'date') : '', tiles ? said(row) : '', isOpen ? t('proposed') : '', money(row)].filter(Boolean).join(' · ')
  }
  const marks = (row: Row): TrailMark[] => {
    if (tiles) return []
    const trouble = said(row)
    return [
      ...(trouble ? [{ kind: 'chip' as const, label: trouble, signal: row.state === 'failed' ? ('red' as const) : row.reason ? ('amber' as const) : ('gray' as const) }] : []),
      ...(row.due && !row.due.done ? [{ kind: 'chip' as const, label: saidOf(row.due), signal: dueSignal(row.due) }] : []),
      ...(row.copies > 1 ? [{ kind: 'chip' as const, label: fill('copies', { count: String(row.copies) }), signal: 'violet' as const, hideOnNarrow: true }] : []),
      ...row.tags.map((id) => ({ kind: 'tag' as const, label: nameOf(tags, id), signal: signalOf(shelf, id), hideOnNarrow: true })),
      ...(row.about.proposed.length > 0 && !trouble && !isInbox ? [{ kind: 'chip' as const, label: t('proposed'), signal: 'indigo' as const }] : []),
      ...(isInbox ? [] : [{ kind: 'date' as const, value: row.date }]),
    ]
  }
  const range = total > shown ? { from: part * shown + 1, to: part * shown + rows.length, total } : undefined
  return (
    <List
      label={t('all')}
      tiles={tiles || undefined}
      selectable={!tiles}
      selected={chosen}
      onSelect={setChosen}
      page={range}
      onPage={(way) => browsing.show({ ...wanted, part: way === 'next' ? part + 1 : Math.max(0, part - 1) })}
    >
      {rows.map((row) => (
        <ListItem
          key={row.id}
          id={String(row.id)}
          title={linesOf(row)[0]}
          description={about(row)}
          lines={tiles ? 2 : undefined}
          marked={row.passage ? [row.passage.word] : undefined}
          leading={[frontOf(row)]}
          trailing={marks(row)}
          selected={open === row.id}
          onPress={() => setOpen(row.id)}
          onHold={tiles ? undefined : () => setChosen([...chosen, String(row.id)])}
        />
      ))}
    </List>
  )
}
