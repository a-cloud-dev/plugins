import { Button, Callout, Empty, Menu, Section, Select, Stack, Toast, ToggleChip, useNarrow, useRemember, useState } from '@a-cloud/ui'
import { useAct, useTurn } from './act.ts'
import { listAddress } from './address.ts'
import { BulkBar } from './bulk-bar.tsx'
import type { IssueRequest } from './create-issue.tsx'
import { changeOf, writtenIn } from './cell-edit.ts'
import { Cursor } from './cursor.tsx'
import { ProjectHeader } from './header.tsx'
import { ImportDialog } from './import-dialog.tsx'
import { patch } from './generated.ts'
import { groupsOf, GROUPS, type GroupId } from './list-groups.ts'
import { IssueTable } from './issue-table.tsx'
import { COLUMNS, DEFAULT_COLUMNS, filled, isColumn } from './list-columns.ts'
import { ROLE, useText } from './model.ts'
import { Pager, paging } from './pager.tsx'
import { Panel } from './panel.tsx'
import { QueryBar } from './query-bar.tsx'
import { Shell } from './shell.tsx'
import { orderOf, ordered } from './suggest.ts'
import type { Config, Found, Frame, IssueRow, PanelData, Person, ProjectView } from './types.ts'

type ProjectIssuesProps = { frame: Frame; project: ProjectView; config: Config; people: Person[]; found: Found; panel?: PanelData | null }

const ORDERS = ['', 'key ASC', 'priority DESC', 'updated DESC', 'created DESC', 'due ASC', 'status ASC', 'assignee ASC']

type ToolsProps = { group: GroupId; onGroup: (group: GroupId) => void; columns: string[]; onColumns: (columns: string[]) => void; query: string; onOrder: (order: string) => void; typing: boolean; onTyping?: ((typing: boolean) => void) | undefined }

function Tools({ group, onGroup, columns, onColumns, query, onOrder, typing, onTyping }: ToolsProps) {
  const t = useText()
  const isNarrow = useNarrow()
  const order = orderOf(query)
  const orders = ORDERS.some((entry) => entry.toLowerCase() === order.toLowerCase()) ? ORDERS : [...ORDERS, order]
  const chosen = orders.find((entry) => entry.toLowerCase() === order.toLowerCase()) ?? ''
  const label = (entry: string) => (entry === '' ? t('prj.list.order.default') : ORDERS.includes(entry) ? t(`prj.list.order.${entry.split(' ')[0]}`) : entry)
  const toggle = (id: string) => onColumns(COLUMNS.filter((column) => (column === id ? !columns.includes(id) : columns.includes(column))))
  return (
    <>
      <Select compact label={t('prj.board.group')} value={group} options={GROUPS.map((id) => ({ value: id, label: t(`prj.group.${id}`) }))} onChange={(next) => onGroup(next as GroupId)} />
      <Select compact label={t('prj.list.order')} value={chosen} options={orders.map((entry) => ({ value: entry, label: label(entry) }))} onChange={onOrder} />
      {isNarrow ? null : <Menu label={t('prj.list.columns')} items={COLUMNS.map((id) => ({ id, label: t(`prj.col.${id}`), checked: columns.includes(id) }))} onChoose={toggle} />}
      {onTyping ? <ToggleChip label={t('prj.list.typing')} pressed={typing} onChange={onTyping} /> : null}
    </>
  )
}

export function ProjectIssues({ frame, project, config, people, found, panel }: ProjectIssuesProps) {
  const t = useText()
  const isNarrow = useNarrow()
  const visit = useTurn()
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const [importing, setImporting] = useState(false)
  const [group, setGroup] = useRemember('none', 'list.group')
  const [stored, setStored] = useRemember(DEFAULT_COLUMNS.join(','), 'list.columns')
  const { act, error } = useAct()
  const [typing, setTyping] = useState(false)
  const [checked, setChecked] = useState<number[]>([])
  const [said, setSaid] = useState('')
  const path = `/${project.key}/issues`
  const { q, offset, page } = found
  const selected = panel?.detail.issue.key
  const closed = listAddress(path, { q, offset })
  const back = listAddress(path, { q, offset, issue: selected })
  const columns = stored.split(',').filter(isColumn)
  const canEdit = project.role >= ROLE.member && !project.archived
  const open = (key: string) => void visit('get', listAddress(path, { q, offset, issue: key }))
  const done = (text: string) => {
    setSaid(text)
    setChecked([])
    void visit('get', closed)
  }
  const save = (issue: IssueRow, column: string, text: string) => {
    if (text === writtenIn(issue, column)) return
    const change = changeOf(column, text)
    if (change === null) return setSaid(t('prj.list.untyped'))
    setSaid('')
    void act('patch', patch(`/issues/${issue.id}`), { patch: change, back })
  }
  const goto = (next: number) => void visit('get', listAddress(path, { q, offset: next }))
  const [by, way] = orderOf(q).split(' ')
  const rows = {
    names: config,
    columns: typing ? columns : filled(columns, page.issues),
    checked,
    onOpen: open,
    onType: typing ? save : undefined,
    onCheck: canEdit ? setChecked : undefined,
    sort: by === undefined || by === '' ? undefined : { column: by.toLowerCase(), descending: way?.toLowerCase() === 'desc' },
    onSort: (sort: { column: string; descending: boolean }) => void visit('get', listAddress(path, { q: ordered(q, `${sort.column} ${sort.descending ? 'DESC' : 'ASC'}`) })),
  }
  return (
    <Shell frame={frame} title={project.name} active="issues" back={back} current={project} creating={creating} onCreating={setCreating}>
      <ProjectHeader project={project} active="issues" back={back} />
      <Stack gap={3}>
        <QueryBar path={path} found={found} filters={frame.filters} project={project.key} config={config} onImport={canEdit ? () => setImporting(true) : undefined}>
          <Tools
          typing={typing}
          onTyping={canEdit && !isNarrow ? setTyping : undefined}
          group={group as GroupId}
          onGroup={setGroup}
          columns={columns}
          onColumns={(next) => setStored(next.join(','))}
          query={q}
          onOrder={(order) => void visit('get', listAddress(path, { q: ordered(q, order) }))}
          />
        </QueryBar>
        {error === '' ? null : <Callout tone="danger">{error}</Callout>}
        {checked.length > 0 ? <BulkBar ids={checked} project={project} projects={frame.projects} config={config} people={people} onDone={done} onNone={() => setChecked([])} /> : null}
        {found.error !== null ? null : page.issues.length === 0 ? (
          <Empty icon={q === '' ? 'task' : 'search'} title={t(q === '' ? 'prj.list.none' : 'prj.list.empty')} body={t(q === '' ? 'prj.list.noneBody' : 'prj.list.emptyBody')}>
            {canEdit ? <Button variant="filled" onPress={() => setCreating({})}>{t('prj.issue.create')}</Button> : null}
          </Empty>
        ) : group === 'none' ? (
          <IssueTable {...rows} open={selected} issues={page.issues} label={t('prj.tab.issues')} {...paging(found, goto)} />
        ) : (
          groupsOf(group as GroupId, page.issues, config, t).map((entry) => (
            <Section key={entry.id} title={entry.title} hint={String(entry.issues.length)}>
              <IssueTable {...rows} open={selected} issues={entry.issues} label={entry.title} />
            </Section>
          ))
        )}
        {group === 'none' ? null : <Pager found={found} onPage={goto} />}
      </Stack>
      <Cursor keys={page.issues.map((issue) => issue.key)} selected={selected} onOpen={open} />
      {said === '' ? null : <Toast message={said} />}
      {importing ? <ImportDialog projectKey={project.key} mayAdd={project.role >= ROLE.admin} onClose={(changed) => { setImporting(false); if (changed) void visit('get', closed) }} /> : null}
      {panel ? <Panel key={panel.detail.issue.id} data={panel} projects={frame.projects} back={back} closed={closed} onSubtask={setCreating} /> : null}
    </Shell>
  )
}
