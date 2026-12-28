import { Button, Checkbox, Form, List, MultiSelectField, Row, Section, Select, Stack, TextField, useShared } from '@a-cloud/ui'
import { ListItem } from './fitting.tsx'
import { useText } from './model.ts'
import { dropAction } from './settings-lists.tsx'
import { useDraft } from './unsaved.ts'
import type { SettingsProps } from './settings.tsx'
import type { SecurityLevel } from './types.ts'

const ROLES = ['', '2', '3'] as const
const NEW: SecurityLevel = { id: 0, name: '', standard: false, least: null, people: [] }

type EditorProps = Pick<SettingsProps, 'people' | 'change'> & { level: SecurityLevel; place: string; onClose: () => void }

function Editor({ level, place, people, change, onClose: onLeave }: EditorProps) {
  const t = useText()
  const { draft, set, forget } = useDraft(place, { name: level.name, least: level.least === null ? '' : String(level.least), chosen: level.people.map((person) => person.id), standard: level.standard })
  const { name, least, chosen, standard } = draft
  const onClose = () => {
    forget()
    onLeave()
  }
  const named = new Map([...level.people, ...people].map((person) => [person.id, person.name || t('prj.deletedUser')]))
  const save = async () => {
    const wanted = { id: level.id === 0 ? null : level.id, name: name.trim(), least: least === '' ? null : Number(least), people: chosen, standard }
    if (await change({ action: 'setSecurity', level: wanted })) onClose()
  }
  return (
    <Form label={t('prj.security.title')} onSubmit={() => void save()}>
      <TextField label={t('prj.security.name')} required autoFocus={level.id === 0} maxLength={60} value={name} onChange={(next) => set({ name: next })} />
      <Select label={t('prj.security.role')} value={least} options={ROLES.map((id) => ({ value: id, label: t(`prj.security.role.${id}`) }))} onChange={(next) => set({ least: next })} />
      <MultiSelectField label={t('prj.security.people')} values={chosen} options={[...named].slice(0, 500).map(([value, label]) => ({ value, label }))} onChange={(next) => set({ chosen: next })} />
      <Checkbox label={t('prj.security.standard')} checked={standard} onChange={(next) => set({ standard: next })} />
      <Row gap={2}>
        <Button type="submit" variant="filled" disabled={name.trim() === '' || (least === '' && chosen.length === 0)}>{t('prj.save')}</Button>
        <Button variant="outlined" onPress={onClose}>{t('prj.cancel')}</Button>
      </Row>
    </Form>
  )
}

export function Security({ project, config, people, change }: SettingsProps) {
  const t = useText()
  const [opened, setOpened] = useShared<number | null>(`security.${project.id}`, null)
  const edited = opened === 0 ? NEW : config.security.find((level) => level.id === opened)
  const seers = (level: SecurityLevel) => [...(level.least === null ? [] : [t(`prj.security.role.${level.least}`)]), ...level.people.map((person) => person.name)].join(', ')
  return (
    <Section title={t('prj.security.title')} hint={t('prj.security.hint')}>
      <Stack gap={3}>
        {config.security.length === 0 ? null : (
          <List label={t('prj.security.title')}>
            {config.security.map((level) => (
              <ListItem key={level.id} title={level.name} description={seers(level)} meta={level.standard ? t('prj.security.isStandard') : undefined} selected={level.id === opened} leading={[{ kind: 'icon', icon: 'lock', label: '' }]} actions={dropAction(`${t('prj.delete')}: ${level.name}`)} onPress={() => setOpened(level.id === opened ? null : level.id)} onAction={() => void change({ action: 'deleteSecurity', id: level.id })} />
            ))}
          </List>
        )}
        {edited ? <Editor key={edited.id} place={`security:${project.id}:${edited.id}`} level={edited} people={people} change={change} onClose={() => setOpened(null)} /> : <Row gap={2}><Button variant="outlined" onPress={() => setOpened(0)}>{t('prj.security.add')}</Button></Row>}
      </Stack>
    </Section>
  )
}
