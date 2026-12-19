import { useState } from 'react'
import { InlineInput, Select } from '@/ui/kit'
import { projectsApi } from '../data/projectsApi'
import { act } from '../model/act'
import { CATEGORIES } from '../model/meta'
import { useScope } from '../state/context'
import { AddName, Block, ItemRow } from './SettingsParts'
import { WorkflowMatrix } from './WorkflowMatrix'

export function SettingsWorkflow() {
  const { t, project, config } = useScope()
  const [category, setCategory] = useState('todo')
  const change = (body: Parameters<typeof projectsApi.configure>[1]) => void act(() => projectsApi.configure(project.id, body))
  return (
    <>
      <Block title={t('prj.settings.statuses')} hint={t('prj.settings.statusesHint')}>
        {config.statuses.map((status) => (
          <ItemRow key={status.id} removeLabel={t('prj.delete')} onRemove={() => change({ action: 'deleteStatus', id: status.id })}>
            <div className="w-48"><InlineInput variant="plain" label={t('prj.settings.statusName')} key={status.name} defaultValue={status.name} onBlur={(event) => { const next = event.target instanceof HTMLInputElement ? event.target.value.trim() : status.name; if (next && next !== status.name) change({ action: 'renameStatus', id: status.id, name: next, category: status.category }) }} /></div>
            <Select label={t('prj.settings.category')} value={status.category} pill width={150} options={CATEGORIES.map((c) => ({ value: c, label: t.by(`prj.cat.${c}`), text: t.by(`prj.cat.${c}`) }))} onChange={(value) => change({ action: 'renameStatus', id: status.id, name: status.name, category: value })} />
          </ItemRow>
        ))}
        <AddName label={t('prj.settings.statusName')} extra={<Select field label={t('prj.settings.category')} value={category} width={170} options={CATEGORIES.map((c) => ({ value: c, label: t.by(`prj.cat.${c}`), text: t.by(`prj.cat.${c}`) }))} onChange={setCategory} />} onAdd={(name) => change({ action: 'addStatus', name, category })} />
      </Block>
      <WorkflowMatrix />
    </>
  )
}
