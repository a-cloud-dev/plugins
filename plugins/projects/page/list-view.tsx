import { Menu, useNarrow } from '@a-cloud/ui'
import { COLUMNS, MOST_COLUMNS } from './list-columns.ts'
import type { GroupId } from './list-groups.ts'
import { useText } from './model.ts'
import { isOwn, nameOf } from './own-columns.ts'
import { orderOf } from './suggest.ts'

const ORDERS = ['', 'key ASC', 'priority DESC', 'updated DESC', 'created DESC', 'due ASC', 'status ASC', 'assignee ASC']
const GROUP = 'group:'
const ORDER = 'order:'
const COLUMN = 'column:'

type ViewMenuProps = { groups: readonly GroupId[]; group: GroupId; onGroup: (group: GroupId) => void; query: string; onOrder: (order: string) => void; columns: string[]; offered: string[]; onColumns: (columns: string[]) => void }

const same = (one: string, other: string) => one.toLowerCase() === other.toLowerCase()

export function ViewMenu({ groups, group, onGroup, query, onOrder, columns, offered, onColumns }: ViewMenuProps) {
  const t = useText()
  const isNarrow = useNarrow()
  const order = orderOf(query)
  const orders = ORDERS.some((entry) => same(entry, order)) ? ORDERS : [...ORDERS, order]
  const orderName = (entry: string) => (entry === '' ? t('prj.list.order.default') : ORDERS.includes(entry) ? t(`prj.list.order.${entry.split(' ')[0]}`) : entry)
  const chosen = orders.find((entry) => same(entry, order)) ?? ''
  const named = (title: string, now: string | null) => (now === null ? title : `${title}: ${now}`)
  const items = [
    { id: 'group', label: named(t('prj.board.group'), group === 'none' ? null : t(`prj.group.${group}`)), items: groups.map((id) => ({ id: `${GROUP}${id}`, label: t(`prj.group.${id}`), checked: id === group })) },
    { id: 'order', label: named(t('prj.list.order'), chosen === '' ? null : orderName(chosen)), items: orders.map((entry) => ({ id: `${ORDER}${entry}`, label: orderName(entry), checked: entry === chosen })) },
    ...(isNarrow ? [] : [{ id: 'columns', label: t('prj.list.columns'), items: [...COLUMNS, ...offered].map((id) => ({ id: `${COLUMN}${id}`, label: isOwn(id) ? nameOf(id) : t(`prj.col.${id}`), checked: columns.includes(id), disabled: columns.length >= MOST_COLUMNS && !columns.includes(id) })) }]),
  ]
  const choose = (id: string) => {
    if (id.startsWith(ORDER)) return onOrder(id.slice(ORDER.length))
    if (id.startsWith(GROUP)) return onGroup(groups.find((entry) => entry === id.slice(GROUP.length)) ?? 'none')
    const column = id.slice(COLUMN.length)
    onColumns(columns.includes(column) ? columns.filter((entry) => entry !== column) : [...columns, column])
  }
  return <Menu label={t('prj.list.view')} items={items} onChoose={choose} />
}
