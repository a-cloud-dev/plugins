import { useState } from 'react'
import { Button } from '@/ui/Button'
import { Select } from '@/ui/kit'
import { projectsApi } from '../data/projectsApi'
import { act } from '../model/act'
import { useScope } from '../state/context'
import { TypeIcon } from './Glyphs'
import { AddName, Block, ItemRow } from './SettingsParts'

export function SettingsLists() {
  const { t, project, config } = useScope()
  const [pick, setPick] = useState({ level: '1', kind: 'text' })
  const { level, kind } = pick
  const change = (body: Parameters<typeof projectsApi.configure>[1]) => void act(() => projectsApi.configure(project.id, body))
  return (
    <>
      <Block title={t('prj.settings.types')}>
        {config.types.map((type) => (
          <ItemRow key={type.id} removeLabel={t('prj.delete')} onRemove={() => change({ action: 'deleteType', id: type.id })}>
            <TypeIcon type={type} /><span>{type.name}</span>
            <span className="text-xs text-muted-foreground">{t.by(`prj.level.${type.level}`)}</span>
          </ItemRow>
        ))}
        <AddName label={t('prj.settings.typeName')} extra={<Select field label={t('prj.settings.level')} value={level} width={150} options={[0, 1, 2].map((n) => ({ value: String(n), label: t.by(`prj.level.${n}`), text: t.by(`prj.level.${n}`) }))} onChange={(value) => setPick({ ...pick, level: value })} />} onAdd={(name) => change({ action: 'addType', name, icon: 'task_alt', color: '#1a73e8', level: Number(level) })} />
      </Block>
      <Block title={t('prj.settings.components')}>
        {config.components.map((item) => <ItemRow key={item.id} removeLabel={t('prj.delete')} onRemove={() => change({ action: 'deleteComponent', id: item.id })}><span>{item.name}</span></ItemRow>)}
        <AddName label={t('prj.settings.componentName')} onAdd={(name) => change({ action: 'addComponent', name })} />
      </Block>
      <Block title={t('prj.settings.versions')}>
        {config.versions.map((item) => (
          <ItemRow key={item.id} removeLabel={t('prj.delete')} onRemove={() => change({ action: 'deleteVersion', id: item.id })}>
            <span>{item.name}</span>
            <Button variant="quiet" compact onClick={() => change({ action: 'releaseVersion', id: item.id, released: !item.released })}>{item.released ? t('prj.version.unrelease') : t('prj.version.release')}</Button>
          </ItemRow>
        ))}
        <AddName label={t('prj.settings.versionName')} onAdd={(name) => change({ action: 'addVersion', name })} />
      </Block>
      <Block title={t('prj.settings.fields')} hint={t('prj.settings.fieldsHint')}>
        {config.fields.map((item) => <ItemRow key={item.id} removeLabel={t('prj.delete')} onRemove={() => change({ action: 'deleteField', id: item.id })}><span>{item.name}</span><span className="text-xs text-muted-foreground">{item.kind}</span></ItemRow>)}
        <AddName label={t('prj.settings.fieldName')} extra={<Select field label={t('prj.settings.fieldKind')} value={kind} width={150} options={['text', 'number', 'date', 'select'].map((k) => ({ value: k, label: k, text: k }))} onChange={(value) => setPick({ ...pick, kind: value })} />} onAdd={(name) => change({ action: 'addField', name, kind, options: kind === 'select' ? ['A', 'B'] : [] })} />
      </Block>
    </>
  )
}
