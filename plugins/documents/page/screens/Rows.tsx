import { List, ListItem, useFormat, useT, type TrailMark } from '@a-cloud/ui'
import type { Named, Row, Shelf } from '../generated.ts'
import type { Browsing } from './useShelf.ts'

export const REASONS = ['locked', 'damaged', 'large', 'stopped', 'pages'] as const

export function useSaid() {
  const t = useT()
  return ({ state, reason }: Row): string => {
    const known = REASONS.find((one) => one === reason)
    if (known) return t(`reason.${known}`)
    if (state === 'waiting') return t('state.waiting')
    return state === 'reading' ? t('state.reading') : ''
  }
}

const nameOf = (names: Named[], id: number | null): string => names.find((one) => one.id === id)?.name ?? ''

export function Rows({ shelf, browsing, tiles }: { shelf: Shelf; browsing: Browsing; tiles: boolean }) {
  const t = useT()
  const { fill } = useFormat()
  const said = useSaid()
  const { rows, total, shown, wanted, senders, kinds, tags } = shelf
  const { chosen, setChosen, setOpen, open } = browsing
  const part = wanted.part ?? 0
  const about = (row: Row): string => {
    const { passage } = row
    if (passage) return `${fill('page', { number: String(passage.page) })}: ${passage.before}${passage.word}${passage.after}`
    return [nameOf(senders, row.sender), nameOf(kinds, row.kind)].filter(Boolean).join(' · ')
  }
  const marks = (row: Row): TrailMark[] => {
    const trouble = said(row)
    return [
      ...(trouble ? [{ kind: 'chip' as const, label: trouble, signal: row.state === 'failed' ? ('red' as const) : row.reason ? ('amber' as const) : ('gray' as const) }] : []),
      ...(row.copies > 1 ? [{ kind: 'chip' as const, label: fill('copies', { count: String(row.copies) }), signal: 'violet' as const }] : []),
      ...(tiles ? [] : row.tags).map((id) => ({ kind: 'tag' as const, label: nameOf(tags, id), hideOnNarrow: true })),
      ...(tiles && (trouble || row.copies > 1 || about(row)) ? [] : [{ kind: 'date' as const, value: row.date }]),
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
          title={row.name}
          description={about(row)}
          lines={tiles ? 2 : undefined}
          marked={row.passage ? [row.passage.word] : undefined}
          leading={[{ kind: 'preview', file: row.file, version: row.version }]}
          trailing={marks(row)}
          selected={open === row.id}
          onPress={() => setOpen(row.id)}
          onHold={tiles ? undefined : () => setChosen([...chosen, String(row.id)])}
        />
      ))}
    </List>
  )
}
