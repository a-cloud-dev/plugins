import { Button, Empty, IconButton, List, ListItem, Menu, Row, Section, Select, Spacer, Stack, Toast, useRemember, useState, type Mark } from '@a-cloud/ui'
import { useTurn } from './act.ts'
import { listAddress } from './address.ts'
import { BulkBar } from './bulk-bar.tsx'
import type { IssueRequest } from './create-issue.tsx'
import { Cursor } from './cursor.tsx'
import { ProjectHeader } from './header.tsx'
import { ImportDialog } from './import-dialog.tsx'
import { groupsOf, GROUPS, type GroupId } from './list-groups.ts'
import { columnMarks, COLUMNS, DEFAULT_COLUMNS, isColumn, leading, second } from './list-columns.ts'
import { ROLE, useText } from './model.ts'
import { Panel } from './panel.tsx'
import { QueryBar } from './query-bar.tsx'
import { Shell } from './shell.tsx'
import { orderOf, ordered } from './suggest.ts'
import type { Config, Found, Frame, IssueRow, PanelData, Person, ProjectView } from './types.ts'

export const PAGE_ROWS = 50

type ProjectIssuesProps = { frame: Frame; project: ProjectView; config: Config; people: Person[]; found: Found; panel?: PanelData | null }

const ORDERS = ['', 'key ASC', 'priority DESC', 'updated DESC', 'created DESC', 'due ASC', 'status ASC', 'assignee ASC']

export function Pager({ found, onPage }: { found: Found; onPage: (offset: number) => void }) {
  const t = useText()
  const { offset, page } = found
  if (page.total <= PAGE_ROWS) return null
  return (
    <Row gap={3}>
      <Button variant="outlined" disabled={offset === 0} onPress={() => onPage(Math.max(0, offset - PAGE_ROWS))}>{t('prj.list.previous')}</Button>
      <Button variant="text" disabled>{`${offset + 1}–${Math.min(offset + PAGE_ROWS, page.total)} / ${page.total}`}</Button>
      <Button variant="outlined" disabled={offset + PAGE_ROWS >= page.total} onPress={() => onPage(offset + PAGE_ROWS)}>{t('prj.list.next')}</Button>
    </Row>
  )
}

type ToolsProps = { group: GroupId; onGroup: (group: GroupId) => void; columns: string[]; onColumns: (columns: string[]) => void; query: string; onOrder: (order: string) => void; onImport?: () => void }

function Tools({ group, onGroup, columns, onColumns, query, onOrder, onImport }: ToolsProps) {
  const t = useText()
  const order = orderOf(query)
  const orders = ORDERS.some((entry) => entry.toLowerCase() === order.toLowerCase()) ? ORDERS : [...ORDERS, order]
  const chosen = orders.find((entry) => entry.toLowerCase() === order.toLowerCase()) ?? ''
  const label = (entry: string) => (entry === '' ? t('prj.list.order.default') : ORDERS.includes(entry) ? t(`prj.list.order.${entry.split(' ')[0]}`) : entry)
  const toggle = (id: string) => onColumns(COLUMNS.filter((column) => (column === id ? !columns.includes(id) : columns.includes(column))))
  return (
    <Row gap={2} wrap>
      <Select compact label={t('prj.board.group')} value={group} options={GROUPS.map((id) => ({ value: id, label: t(`prj.group.${id}`) }))} onChange={(next) => onGroup(next as GroupId)} />
      <Select compact label={t('prj.list.order')} value={chosen} options={orders.map((entry) => ({ value: entry, label: label(entry) }))} onChange={onOrder} />
      <Menu label={t('prj.list.columns')} items={COLUMNS.map((id) => ({ id, label: t(`prj.col.${id}`), checked: columns.includes(id) }))} onChoose={toggle} />
      <Spacer />
      {onImport ? <IconButton icon="upload" label={t('prj.import.action')} onPress={onImport} /> : null}
    </Row>
  )
}

type RowsProps = { issues: IssueRow[]; config: Config; columns: string[]; label: string; selected?: string; checked: number[]; canEdit: boolean; onOpen: (key: string) => void; onCheck: (id: number) => void }

function IssueRows({ issues, config, columns, label, selected, checked, canEdit, onOpen, onCheck }: RowsProps) {
  const t = useText()
  return (
    <List label={label}>
      {issues.map((issue) => {
        const isChecked = checked.includes(issue.id)
        const picked: Mark[] = isChecked ? [{ kind: 'icon', icon: 'check', label: t('prj.list.selected'), signal: 'blue' }] : []
        return (
          <ListItem
            key={issue.id}
            title={issue.summary}
            leading={[...picked, ...leading(issue, config, columns, t)]}
            description={second(issue, config, columns, t) || undefined}
            trailing={columnMarks(issue, columns, t)}
            struck={issue.resolved}
            selected={selected === issue.key}
            onPress={() => onOpen(issue.key)}
            actions={canEdit ? [{ id: 'check', icon: 'check', label: `${t('prj.list.select')}: ${issue.key}`, pressed: isChecked }] : undefined}
            onAction={() => onCheck(issue.id)}
          />
        )
      })}
    </List>
  )
}

export function ProjectIssues({ frame, project, config, people, found, panel }: ProjectIssuesProps) {
  const t = useText()
  const visit = useTurn()
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const [importing, setImporting] = useState(false)
  const [group, setGroup] = useRemember('none', 'list.group')
  const [stored, setStored] = useRemember(DEFAULT_COLUMNS.join(','), 'list.columns')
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
  const check = (id: number) => setChecked(checked.includes(id) ? checked.filter((entry) => entry !== id) : [...checked, id])
  const done = (text: string) => {
    setSaid(text)
    setChecked([])
    void visit('get', closed)
  }
  const rows = { config, columns, selected, checked, canEdit, onOpen: open, onCheck: check }
  return (
    <Shell frame={frame} title={project.name} active="issues" back={back} current={project} creating={creating} onCreating={setCreating}>
      <ProjectHeader project={project} active="issues" back={back} />
      <Stack gap={3}>
        <QueryBar path={path} found={found} filters={frame.filters} config={config} />
        <Tools
          group={group as GroupId}
          onGroup={setGroup}
          columns={columns}
          onColumns={(next) => setStored(next.join(','))}
          query={q}
          onOrder={(order) => void visit('get', listAddress(path, { q: ordered(q, order) }))}
          onImport={canEdit ? () => setImporting(true) : undefined}
        />
        {checked.length > 0 ? <BulkBar ids={checked} project={project} config={config} people={people} onDone={done} onAll={() => setChecked(page.issues.map((issue) => issue.id))} onNone={() => setChecked([])} /> : null}
        {page.issues.length === 0 ? (
          <Empty icon="search" title={t('prj.list.empty')} body={t('prj.list.emptyBody')}>
            {canEdit ? <Button variant="filled" onPress={() => setCreating({})}>{t('prj.issue.create')}</Button> : null}
          </Empty>
        ) : group === 'none' ? (
          <IssueRows {...rows} issues={page.issues} label={t('prj.tab.issues')} />
        ) : (
          groupsOf(group as GroupId, page.issues, config, t).map((entry) => (
            <Section key={entry.id} title={entry.title} hint={String(entry.issues.length)}>
              <IssueRows {...rows} issues={entry.issues} label={entry.title} />
            </Section>
          ))
        )}
        <Pager found={found} onPage={(next) => void visit('get', listAddress(path, { q, offset: next }))} />
      </Stack>
      <Cursor keys={page.issues.map((issue) => issue.key)} selected={selected} onOpen={open} />
      {said === '' ? null : <Toast message={said} />}
      {importing ? <ImportDialog projectKey={project.key} onClose={(changed) => { setImporting(false); if (changed) void visit('get', closed) }} /> : null}
      {panel ? <Panel key={panel.detail.issue.id} data={panel} projects={frame.projects} back={back} closed={closed} onSubtask={setCreating} /> : null}
    </Shell>
  )
}
