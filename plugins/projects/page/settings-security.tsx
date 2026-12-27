import { Button, Checkbox, Form, List, MultiSelectField, Row, Section, Select, Stack, TextField, useState } from '@a-cloud/ui'
import { ListItem } from './fitting.tsx'
import { useText } from './model.ts'
import { dropAction } from './settings-lists.tsx'
import type { SettingsProps } from './settings.tsx'
import type { SecurityLevel } from './types.ts'

const ROLES = ['', '2', '3'] as const
const NEW: SecurityLevel = { id: 0, name: '', standard: false, least: null, people: [] }

type EditorProps = Pick<SettingsProps, 'people' | 'change'> & { level: SecurityLevel; onClose: () => void }

function Editor({ level, people, change, onClose }: EditorProps) {
  const t = useText()
  const [name, setName] = useState(level.name)
  const [least, setLeast] = useState(level.least === null ? '' : String(level.least))
  const [chosen, setChosen] = useState(level.people.map((person) => person.id))
  const [standard, setStandard] = useState(level.standard)
  const named = new Map([...level.people, ...people].map((person) => [person.id, person.name || t('prj.deletedUser')]))
  const save = async () => {
    const wanted = { id: level.id === 0 ? null : level.id, name: name.trim(), least: least === '' ? null : Number(least), people: chosen, standard }
    if (await change({ action: 'setSecurity', level: wanted })) onClose()
  }
  return (
    <Form label={t('prj.security.title')} onSubmit={() => void save()}>
      <TextField label={t('prj.security.name')} required autoFocus={level.id === 0} maxLength={60} value={name} onChange={setName} />
      <Select label={t('prj.security.role')} value={least} options={ROLES.map((id) => ({ value: id, label: t(`prj.security.role.${id}`) }))} onChange={setLeast} />
      <MultiSelectField label={t('prj.security.people')} values={chosen} options={[...named].slice(0, 500).map(([value, label]) => ({ value, label }))} onChange={setChosen} />
      <Checkbox label={t('prj.security.standard')} checked={standard} onChange={setStandard} />
      <Row gap={2}>
        <Button type="submit" variant="filled" disabled={name.trim() === '' || (least === '' && chosen.length === 0)}>{t('prj.save')}</Button>
        <Button variant="outlined" onPress={onClose}>{t('prj.cancel')}</Button>
      </Row>
    </Form>
  )
}

export function Security({ config, people, change }: SettingsProps) {
  const t = useText()
  const [opened, setOpened] = useState<number | null>(null)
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
        {edited ? <Editor key={edited.id} level={edited} people={people} change={change} onClose={() => setOpened(null)} /> : <Row gap={2}><Button variant="outlined" onPress={() => setOpened(0)}>{t('prj.security.add')}</Button></Row>}
      </Stack>
    </Section>
  )
}
