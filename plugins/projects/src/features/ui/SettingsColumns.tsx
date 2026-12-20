import { Button } from '@/ui/Button'
import { MultiSelectField } from '@/ui/kit'
import { TextField } from '@/ui/Fields'
import type { BoardColumnView } from '@/types/api'
import { projectsApi } from '../data/projectsApi'
import { act } from '../model/act'
import { useScope } from '../state/context'
import { Block, ItemRow } from './SettingsParts'
import { PlusIcon } from 'lucide-react'

export function SettingsColumns() {
  const { t, project, config } = useScope()
  const save = (columns: BoardColumnView[]) =>
    void act(() => projectsApi.configure(project.id, { action: 'setColumns', columns: columns.map((c) => ({ name: c.name, wipLimit: c.wipLimit ?? undefined, statusIds: c.statusIds })) }))
  const replace = (column: BoardColumnView, next: Partial<BoardColumnView>) => save(config.columns.map((c) => (c.id === column.id ? { ...c, ...next } : c)))
  return (
    <Block title={t('prj.settings.columns')} hint={t('prj.settings.columnsHint')}>
      {config.columns.map((column) => (
        <ItemRow key={column.id} removeLabel={t('prj.delete')} onRemove={config.columns.length > 1 ? () => save(config.columns.filter((c) => c.id !== column.id)) : undefined}>
          <div className="w-40"><TextField label={t('prj.settings.columnName')} defaultValue={column.name} onBlur={(event) => { if (event.target.value.trim() && event.target.value !== column.name) replace(column, { name: event.target.value.trim() }) }} /></div>
          <div className="w-24"><TextField label={t('prj.settings.wip')} defaultValue={column.wipLimit === null ? '' : String(column.wipLimit)} onBlur={(event) => { const next = event.target.value.trim() === '' ? null : Number(event.target.value); if (next !== column.wipLimit) replace(column, { wipLimit: next }) }} /></div>
          <div className="min-w-50 flex-1"><MultiSelectField label={t('prj.settings.columnStatuses')} options={config.statuses.map((s) => ({ id: String(s.id), label: s.name }))} value={column.statusIds.map(String)} onChange={(ids) => replace(column, { statusIds: ids.map(Number) })} /></div>
        </ItemRow>
      ))}
      <div><Button variant="quiet" compact icon={PlusIcon} onClick={() => save([...config.columns, { id: 0, name: t('prj.settings.newColumn'), position: config.columns.length, wipLimit: null, statusIds: [] }])}>{t('prj.settings.addColumn')}</Button></div>
    </Block>
  )
}
