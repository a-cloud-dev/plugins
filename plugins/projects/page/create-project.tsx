import { Button, Checkbox, Dialog, Form, Row, Select, TextField, useForm } from '@a-cloud/ui'
import { post } from './generated.ts'
import { useText } from './model.ts'

const KEY_LENGTH = 4

function keyFrom(name: string): string {
  return name.toUpperCase().replace(/[^A-Z0-9]/g, '').replace(/^[0-9]+/, '').slice(0, KEY_LENGTH)
}

export function CreateProject({ open, onClose }: { open: boolean; onClose: () => void }) {
  const t = useText()
  const form = useForm({ name: '', key: '', kind: 'scrum', examples: false })
  const rename = (name: string) => form.setData(form.data.key === keyFrom(form.data.name) ? { name, key: keyFrom(name) } : { name })
  const submit = () => form.post(post('/projects'), { onSuccess: () => { form.reset(); onClose() } })
  return (
    <Dialog title={t('prj.project.create')} open={open} onClose={onClose}>
      <Form error={form.error} onSubmit={submit}>
        <TextField label={t('prj.project.name')} required autoFocus maxLength={80} value={form.data.name} error={form.errors.name} onChange={rename} />
        <TextField label={t('prj.project.key')} required maxLength={10} {...form.field('key')} hint={t('prj.project.keyHint')} />
        <Select
          label={t('prj.project.kind')}
          value={form.data.kind}
          options={[{ value: 'scrum', label: t('prj.kind.scrum') }, { value: 'kanban', label: t('prj.kind.kanban') }]}
          onChange={(kind) => form.setData({ kind })}
        />
        <Checkbox label={t('prj.project.examples')} checked={form.data.examples} onChange={(examples) => form.setData({ examples })} />
        <Row gap={2} align="end">
          <Button variant="text" onPress={onClose}>{t('prj.cancel')}</Button>
          <Button type="submit" variant="filled" disabled={form.processing}>{t('prj.create')}</Button>
        </Row>
      </Form>
    </Dialog>
  )
}
