import { Button, Dialog, Form, Select, Text, TextField, useForm } from '@a-cloud/ui'
import { post } from './generated.ts'
import { useText } from './model.ts'

const KEY_LENGTH = 4

function keyFrom(name: string): string {
  return name.toUpperCase().replace(/[^A-Z0-9]/g, '').replace(/^[0-9]+/, '').slice(0, KEY_LENGTH)
}

export function CreateProject({ open, onClose }: { open: boolean; onClose: () => void }) {
  const t = useText()
  const form = useForm({ name: '', key: '', kind: 'scrum' })
  const rename = (name: string) => form.setData(form.data.key === keyFrom(form.data.name) ? { name, key: keyFrom(name) } : { name })
  const submit = () => form.post(post('/projects'), { onSuccess: () => { form.reset(); onClose() } })
  return (
    <Dialog title={t('prj.project.create')} open={open} onClose={onClose}>
      <Form error={form.error} onSubmit={submit}>
        <TextField label={t('prj.project.name')} required maxLength={80} value={form.data.name} error={form.errors.name} onChange={rename} />
        <TextField label={t('prj.project.key')} required maxLength={10} {...form.field('key')} />
        <Text size="small" tone="muted">{t('prj.project.keyHint')}</Text>
        <Select
          label={t('prj.project.kind')}
          value={form.data.kind}
          options={[{ value: 'scrum', label: t('prj.kind.scrum') }, { value: 'kanban', label: t('prj.kind.kanban') }]}
          onChange={(kind) => form.setData({ kind })}
        />
        <Button type="submit" variant="filled" disabled={form.processing}>{t('prj.create')}</Button>
      </Form>
    </Dialog>
  )
}
