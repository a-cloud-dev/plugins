import { Button, Dialog, List, Row, Section, Stack, Text, useShared, useState } from '@a-cloud/ui'
import { Buttons } from './ask.tsx'
import { ListItem } from './fitting.tsx'
import { FormEditor, startOf, type FormDraft } from './form-editor.tsx'
import { get, post, put, remove } from './generated.ts'
import { usePlural, useText } from './model.ts'
import type { SettingsProps } from './settings.tsx'
import type { FormView } from './types.ts'

export function Forms({ project, config, forms, send }: SettingsProps) {
  const t = useText()
  const plural = usePlural()
  const [draft, setDraft] = useShared<FormDraft | null>(`form.${project.id}`, null)
  const [dropping, setDropping] = useState<FormView | null>(null)
  const save = ({ id, ...form }: FormDraft & { entries?: number }) => (id === undefined ? send('post', post(`/${project.key}/forms`), { form }) : send('put', put(`/forms/${id}`), { form }))
  if (draft !== null) return <FormEditor place={`form:${project.id}`} start={draft} config={config} error="" onSave={save} onClose={() => setDraft(null)} />
  const drop = async () => {
    if (dropping && (await send('delete', remove(`/forms/${dropping.id}`)))) setDropping(null)
  }
  const act = (form: FormView, id: string) => {
    if (id === 'edit') setDraft(form)
    if (id === 'drop') setDropping(form)
  }
  return (
    <Section title={t('prj.settings.forms')} hint={t('prj.form.hint')}>
      <Stack gap={3}>
        <List label={t('prj.settings.forms')} empty={t('prj.form.none')}>
          {forms.map((form) => (
            <ListItem
              key={form.id}
              title={form.name}
              description={t(form.everyone ? 'prj.form.forAll' : 'prj.form.forProject')}
              meta={plural('prj.form.entries', form.entries)}
              to={get(`/forms/${form.id}`)}
              trailing={form.open ? [] : [{ kind: 'tag', label: t('prj.form.off') }]}
              actions={[
                { id: 'edit', icon: 'edit', label: `${t('prj.edit')}: ${form.name}` },
                { id: 'drop', icon: 'trash', label: `${t('prj.delete')}: ${form.name}`, danger: true },
              ]}
              onAction={(id) => act(form, id)}
            />
          ))}
        </List>
        <Row><Button variant="outlined" onPress={() => setDraft(startOf(config))}>{t('prj.form.new')}</Button></Row>
      </Stack>
      {dropping === null ? null : (
        <Dialog title={`${t('prj.delete')}: ${dropping.name}`} open onClose={() => setDropping(null)}>
          <Text>{t('prj.form.dropBody')}</Text>
          <Buttons label={t('prj.delete')} danger onYes={() => void drop()} onClose={() => setDropping(null)} />
        </Dialog>
      )}
    </Section>
  )
}
