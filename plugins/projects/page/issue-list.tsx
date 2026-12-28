import { Section, Stack, useRemember, useState, type ComponentProps } from '@a-cloud/ui'
import { listAddress } from './address.ts'
import type { Asking } from './asking.ts'
import type { Editing } from './cell-choices.ts'
import type { Chosen } from './chosen-bar.tsx'
import { Cursor } from './cursor.tsx'
import { IssueTable } from './issue-table.tsx'
import { useListChanges } from './list-changes.ts'
import { DEFAULT_COLUMNS, filled, isColumn } from './list-columns.ts'
import { groupsOf, GROUPS, isElsewhere, type Group } from './list-groups.ts'
import { ViewMenu } from './list-view.tsx'
import { useText } from './model.ts'
import { isOwn, nameOf, offeredOwn } from './own-columns.ts'
import { Pager, paging } from './pager.tsx'
import { QueryBar } from './query-bar.tsx'
import { orderOf, ordered } from './suggest.ts'
import type { FilterView, Found, Names } from './types.ts'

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
  editing: Omit<Editing, 'offers'>
  onImport?: (() => void) | undefined
  bulk: (chosen: Chosen) => ComponentProps<'Stack'>['children']
  empty: ComponentProps<'Stack'>['children']
}

export function IssueList({ path, asking, label, found: given, names, filters, selected, canEdit, project, editing, onImport, bulk, empty }: IssueListProps) {
  const t = useText()
  const { config } = editing
  const groups = project === undefined ? GROUPS : GROUPS.filter((id) => id !== 'project')
  const [chosen, setGroup] = useRemember('none', 'list.group')
  const [stored, setStored] = useRemember(DEFAULT_COLUMNS.join(','), 'list.columns')
  const [checked, setChecked] = useState<number[]>([])
  const { found, issues, grouped, seen, go, open, save, changing, toast } = useListChanges({ addressOf: (asked) => listAddress(path, asked), isBeside: path !== '/search', given, selected, editing, onTogether: () => setChecked([]) })
  const { q, unfit = [], offers = [] } = found
  const group = groups.find((id) => id === chosen) ?? 'none'
  const offered = offeredOwn(issues, config)
  const wanted = stored.split(',').map(decodeURIComponent).filter(isColumn)
  const columns = wanted.filter((column) => !isOwn(column) || offered.includes(column))
  const order = (next: string) => void go({ q: ordered(q, next) })
  const [, by, way] = /^("[^"]+"|\S+)(?:\s+(\S+))?$/.exec(orderOf(q)) ?? []
  const rows = {
    names,
    columns: filled(columns, issues, canEdit, config),
    checked,
    open: selected,
    onOpen: open,
    editing: { ...editing, offers },
    staying: new Set(unfit),
    onType: canEdit ? save : undefined,
    onCheck: canEdit ? setChecked : undefined,
    sort: by === undefined || by === '' ? undefined : { column: sortedBy(by, columns), descending: way?.toLowerCase() === 'desc' },
    onSort: (sort: { column: string; descending: boolean }) => order(`${isOwn(sort.column) ? `"${nameOf(sort.column)}"` : sort.column} ${sort.descending ? 'DESC' : 'ASC'}`),
  }
  const standingIn = (entry: Group) => {
    const own = entry.issues.map(({ id }) => seen.get(id)).filter((issue) => issue !== undefined)
    const moved = own.filter((issue) => isElsewhere(group, entry, issue, names, t))
    return { issues: own, staying: new Set([...unfit, ...moved.map(({ id }) => id)]) }
  }
  return (
    <Stack gap={3}>
      <QueryBar asking={asking} where={{ project: project ?? '', ...(config ? { config } : {}) }} found={found} filters={filters} onImport={onImport} around={(resting) => (canEdit ? bulk({ ids: checked, issues: [...seen.values()], changing, resting, onNone: () => setChecked([]) }) : resting)}>
        <ViewMenu groups={groups} group={group} onGroup={setGroup} columns={wanted} offered={offered} onColumns={(next) => setStored(next.map((column) => (isOwn(column) ? encodeURIComponent(column) : column)).join(','))} query={q} onOrder={order} />
      </QueryBar>
      {found.error !== null ? null : issues.length === 0 ? empty : group === 'none' ? (
        <IssueTable {...rows} issues={issues} label={label} {...paging(found, (next) => void go({ offset: next }))} />
      ) : (
        groupsOf(group, grouped, names, t).map((entry) => (
          <Section key={entry.id} title={entry.title} hint={String(entry.issues.length)}>
            <IssueTable {...rows} {...standingIn(entry)} label={entry.title} />
          </Section>
        ))
      )}
      {group === 'none' ? null : <Pager found={found} onPage={(next) => void go({ offset: next })} />}
      <Cursor keys={issues.map((issue) => issue.key)} selected={selected} onOpen={open} />
      {toast}
    </Stack>
  )
}
