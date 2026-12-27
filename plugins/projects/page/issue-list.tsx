import { Callout, Menu, Section, Select, Stack, ToggleChip, useNarrow, useRef, useRemember, useState, type ComponentProps } from '@a-cloud/ui'
import { BESIDE, useAct, useTurn } from './act.ts'
import { listAddress } from './address.ts'
import type { Asking } from './asking.ts'
import { changeOf, writtenIn } from './cell-edit.ts'
import { useChanging } from './changing.tsx'
import type { Chosen } from './chosen-bar.tsx'
import { Cursor } from './cursor.tsx'
import { patch } from './generated.ts'
import { IssueTable } from './issue-table.tsx'
import { COLUMNS, DEFAULT_COLUMNS, filled, isColumn, MOST_COLUMNS } from './list-columns.ts'
import { groupsOf, GROUPS, type GroupId } from './list-groups.ts'
import { useText } from './model.ts'
import { isOwn, nameOf, offeredOwn } from './own-columns.ts'
import { Pager, paging } from './pager.tsx'
import { QueryBar } from './query-bar.tsx'
import { orderOf, ordered } from './suggest.ts'
import type { Config, FilterView, Found, IssueRow, Names } from './types.ts'

const ORDERS = ['', 'key ASC', 'priority DESC', 'updated DESC', 'created DESC', 'due ASC', 'status ASC', 'assignee ASC']

type ToolsProps = { groups: readonly GroupId[]; group: GroupId; onGroup: (group: GroupId) => void; columns: string[]; offered: string[]; onColumns: (columns: string[]) => void; query: string; onOrder: (order: string) => void; typing: boolean; onTyping?: ((typing: boolean) => void) | undefined }

function Tools({ groups, group, onGroup, columns, offered, onColumns, query, onOrder, typing, onTyping }: ToolsProps) {
  const t = useText()
  const isNarrow = useNarrow()
  const order = orderOf(query)
  const orders = ORDERS.some((entry) => entry.toLowerCase() === order.toLowerCase()) ? ORDERS : [...ORDERS, order]
  const chosen = orders.find((entry) => entry.toLowerCase() === order.toLowerCase()) ?? ''
  const label = (entry: string) => (entry === '' ? t('prj.list.order.default') : ORDERS.includes(entry) ? t(`prj.list.order.${entry.split(' ')[0]}`) : entry)
  const toggle = (id: string) => onColumns(columns.includes(id) ? columns.filter((column) => column !== id) : [...columns, id])
  return (
    <>
      <Select compact label={t('prj.board.group')} value={group} options={groups.map((id) => ({ value: id, label: t(`prj.group.${id}`) }))} onChange={(next) => onGroup(next as GroupId)} />
      <Select compact label={t('prj.list.order')} value={chosen} options={orders.map((entry) => ({ value: entry, label: label(entry) }))} onChange={onOrder} />
      {isNarrow ? null : <Menu label={t('prj.list.columns')} items={[...COLUMNS, ...offered].map((id) => ({ id, label: isOwn(id) ? nameOf(id) : t(`prj.col.${id}`), checked: columns.includes(id), disabled: columns.length >= MOST_COLUMNS && !columns.includes(id) }))} onChoose={toggle} />}
      {onTyping ? <ToggleChip label={t('prj.list.typing')} pressed={typing} onChange={onTyping} /> : null}
    </>
  )
}

function sortedBy(by: string, columns: string[]): string {
  const name = by.replaceAll('"', '').toLowerCase()
  return columns.find((column) => isOwn(column) && nameOf(column).toLowerCase() === name) ?? name
}

type IssueListProps = {
  path: string
  asking: Asking
  label: string
  found: Found
  names: Names
  filters: FilterView[]
  selected: string | undefined
  canEdit: boolean
  project?: string
  config?: Config
  onImport?: (() => void) | undefined
  bulk: (chosen: Chosen) => ComponentProps<'Stack'>['children']
  empty: ComponentProps<'Stack'>['children']
}

export function IssueList({ path, asking, label, found, names, filters, selected, canEdit, project, config, onImport, bulk, empty }: IssueListProps) {
  const t = useText()
  const isNarrow = useNarrow()
  const visit = useTurn()
  const { act, error } = useAct()
  const groups = project === undefined ? GROUPS : GROUPS.filter((id) => id !== 'project')
  const [kept, setGroup] = useRemember('none', 'list.group')
  const [stored, setStored] = useRemember(DEFAULT_COLUMNS.join(','), 'list.columns')
  const [typing, setTyping] = useState(false)
  const [checked, setChecked] = useState<number[]>([])
  const { q, offset, page } = found
  const seen = useRef(new Map<number, IssueRow>())
  for (const issue of page.issues) seen.current.set(issue.id, issue)
  const group = groups.find((id) => id === kept) ?? 'none'
  const offered = offeredOwn(page.issues, config)
  const wanted = stored.split(',').map(decodeURIComponent).filter(isColumn)
  const columns = wanted.filter((column) => !isOwn(column) || offered.includes(column))
  const go = (asked: Parameters<typeof listAddress>[1]) => void visit('get', listAddress(path, { q, ...asked }))
  const open = (issue: string) => void visit('get', listAddress(path, { q, offset, issue }), undefined, path === '/search' ? undefined : BESIDE)
  const { changing, say, hush, toast } = useChanging(names.statuses, () => {
    setChecked([])
    go({ offset })
  })
  const save = (issue: IssueRow, column: string, text: string) => {
    if (text === writtenIn(issue, column, t)) return
    const change = changeOf(column, text, config)
    if (change === null) return say(t('prj.list.untyped'))
    hush()
    void act('patch', patch(`/issues/${issue.id}`), { patch: change, back: listAddress(path, { q, offset, issue: selected }) })
  }
  const order = (next: string) => go({ q: ordered(q, next) })
  const [, by, way] = /^("[^"]+"|\S+)(?:\s+(\S+))?$/.exec(orderOf(q)) ?? []
  const rows = {
    names,
    columns: typing ? columns : filled(columns, page.issues),
    checked,
    open: selected,
    onOpen: open,
    config,
    onType: typing ? save : undefined,
    onCheck: canEdit ? setChecked : undefined,
    sort: by === undefined || by === '' ? undefined : { column: sortedBy(by, columns), descending: way?.toLowerCase() === 'desc' },
    onSort: (sort: { column: string; descending: boolean }) => order(`${isOwn(sort.column) ? `"${nameOf(sort.column)}"` : sort.column} ${sort.descending ? 'DESC' : 'ASC'}`),
  }
  return (
    <Stack gap={3}>
      <QueryBar asking={asking} where={{ project: project ?? '', ...(config ? { config } : {}) }} found={found} filters={filters} onImport={onImport}>
        <Tools typing={typing} onTyping={canEdit && !isNarrow ? setTyping : undefined} groups={groups} group={group} onGroup={setGroup} columns={wanted} offered={offered} onColumns={(next) => setStored(next.map((column) => (isOwn(column) ? encodeURIComponent(column) : column)).join(','))} query={q} onOrder={order} />
      </QueryBar>
      {error === '' ? null : <Callout tone="danger">{error}</Callout>}
      {checked.length > 0 ? bulk({ ids: checked, issues: [...seen.current.values()], changing, onNone: () => setChecked([]) }) : null}
      {found.error !== null ? null : page.issues.length === 0 ? empty : group === 'none' ? (
        <IssueTable {...rows} issues={page.issues} label={label} {...paging(found, (next) => go({ offset: next }))} />
      ) : (
        groupsOf(group, page.issues, names, t).map((entry) => (
          <Section key={entry.id} title={entry.title} hint={String(entry.issues.length)}>
            <IssueTable {...rows} issues={entry.issues} label={entry.title} />
          </Section>
        ))
      )}
      {group === 'none' ? null : <Pager found={found} onPage={(next) => go({ offset: next })} />}
      <Cursor keys={page.issues.map((issue) => issue.key)} selected={selected} onOpen={open} />
      {toast}
    </Stack>
  )
}
