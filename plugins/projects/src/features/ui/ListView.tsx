import { useState } from 'react'
import { router } from '@inertiajs/react'
import type { IssueFilterView, IssuePage } from '@/types/api'
import { Button } from '@/ui/Button'
import { Menu, type MenuEntry } from '@/ui/Menu'
import { Select } from '@/ui/kit'
import { useStoredValue, writeStored } from '@/ui/hooks/useStoredValue'
import { Empty } from '@/ui/Empty'
import { useProjectsT } from '../messages'
import { COLUMNS, GROUPS, parseColumns, type ColumnId, type GroupId } from '../model/columns'
import { choose } from '../model/choose'
import { withParam } from '../model/nav'
import { useScope } from '../state/context'
import { BulkBar } from './BulkBar'
import { IssueTable } from './IssueTable'
import { ImportDialog } from './ImportDialog'
import { QueryBar } from './QueryBar'
import { useCursor } from './useCursor'
import { SearchIcon, UploadIcon } from 'lucide-react'

type ViewState = { group: GroupId; sort: { column: ColumnId; desc: boolean }; checked: ReadonlySet<number> }

const STORE = 'projects.columns'
const PAGE = 50

type Props = { url: string; result: IssuePage; query: string; error: string | null; filters: IssueFilterView[]; selected: string | null; offset: number }

export function ListView({ url, result, query, error, filters, selected, offset }: Props) {
  const t = useProjectsT()
  const { canEdit, project, config } = useScope()
  const columns = parseColumns(useStoredValue(STORE, ''))
  const [importing, setImporting] = useState(false)
  const [view, setView] = useState<ViewState>({ group: 'none', sort: { column: 'key', desc: true }, checked: new Set() })
  const { group, sort, checked } = view
  useCursor(result.issues.map((issue) => issue.key), selected)
  const toggle = (id: ColumnId) => {
    const next = columns.includes(id) ? columns.filter((column) => column !== id) : COLUMNS.filter((column) => column === id || columns.includes(column))
    writeStored(STORE, (next.length > 0 ? next : columns).join(','))
  }
  const entries: MenuEntry[] = COLUMNS.map((id) => ({ id, label: t.by(`prj.col.${id}`), checked: columns.includes(id), onSelect: () => toggle(id) }))
  const check = (ids: number[], on: boolean) => setView((current) => ({ ...current, checked: new Set(on ? [...current.checked, ...ids] : [...current.checked].filter((id) => !ids.includes(id))) }))
  const page = (next: number) => router.visit(withParam(url, 'offset', next > 0 ? String(next) : null), { preserveState: true, preserveScroll: false })
  return (
    <div className="grid gap-4 px-4 md:px-6 py-4">
      <QueryBar url={url} query={query} error={error} total={result.total} filters={filters} config={config} />
      <div className="flex flex-wrap items-center gap-3">
        {checked.size > 0 && canEdit ? <BulkBar ids={[...checked]} onDone={() => setView({ ...view, checked: new Set() })} /> : null}
        <div className="flex-1" />
        <Select label={t('prj.board.group')} value={group} pill width={170} options={GROUPS.map((id) => ({ value: id, label: t.by(`prj.group.${id}`) }))} onChange={(value) => setView({ ...view, group: choose(GROUPS, value) ?? 'none' })} />
        {canEdit ? <Button variant="outlined" compact icon={UploadIcon} onClick={() => setImporting(true)}>{t('prj.import.action')}</Button> : null}
        <Menu trigger={<Button variant="outlined" compact>{t('prj.list.columns')}</Button>} entries={entries} align="end" />
      </div>
      {importing ? <ImportDialog project={project.id} onClose={() => setImporting(false)} /> : null}
      {result.issues.length === 0 ? (
        <Empty icon={SearchIcon} title={t('prj.list.empty')} body={t('prj.list.emptyBody')} />
      ) : (
        <IssueTable issues={result.issues} columns={columns} group={group} sort={sort} onSort={(column) => setView((current) => ({ ...current, sort: { column, desc: current.sort.column === column ? !current.sort.desc : false } }))} selected={selected} checked={checked} onCheck={check} />
      )}
      {result.total > PAGE ? (
        <div className="flex items-center justify-center gap-3">
          <Button variant="quiet" compact disabled={offset === 0} onClick={() => page(Math.max(0, offset - PAGE))}>{t('prj.list.previous')}</Button>
          <span className="text-sm text-muted-foreground">{`${offset + 1}–${Math.min(offset + PAGE, result.total)} / ${result.total}`}</span>
          <Button variant="quiet" compact disabled={offset + PAGE >= result.total} onClick={() => page(offset + PAGE)}>{t('prj.list.next')}</Button>
        </div>
      ) : null}
    </div>
  )
}
