import { Checkbox, Dialog, Form, Select, TextField, useForm } from '@a-cloud/ui'
import { Buttons } from './ask.tsx'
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
          options={['scrum', 'kanban', 'bugs', 'tasks'].map((value) => ({ value, label: t(`prj.kind.${value}`) }))}
          onChange={(kind) => form.setData({ kind })}
        />
        {form.data.kind === 'scrum' || form.data.kind === 'kanban' ? <Checkbox label={t('prj.project.examples')} checked={form.data.examples} onChange={(examples) => form.setData({ examples })} /> : null}
        <Buttons label={t('prj.create')} disabled={form.processing} onClose={onClose} />
      </Form>
    </Dialog>
  )
}
