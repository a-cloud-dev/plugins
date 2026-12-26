import { Checkbox, Dialog, Form, Select, Text, TextField, useForm, useLocale, useState } from '@a-cloud/ui'
import { Buttons } from './ask.tsx'
import { post } from './generated.ts'
import { ALL_AREAS, kindsOf } from './kinds.ts'
import { useText } from './model.ts'
import { sharedOptions } from './settings-shared.tsx'
import type { ProjectView } from './types.ts'

const KEY_LENGTH = 4

function keyFrom(name: string): string {
  return name.toUpperCase().replace(/[^A-Z0-9]/g, '').replace(/^[0-9]+/, '').slice(0, KEY_LENGTH)
}

type CreateProjectProps = { projects: ProjectView[]; open: boolean; examples?: boolean; onClose: () => void }

export function CreateProject({ projects, open, examples = false, onClose }: CreateProjectProps) {
  const t = useText()
  const form = useForm({ name: examples ? t('prj.project.exampleName') : '', key: examples ? keyFrom(t('prj.project.exampleName')) : '', kind: 'scrum', examples, like: '', language: useLocale() })
  const options = sharedOptions(projects, '')
  const [area, setArea] = useState('')
  const kinds = kindsOf(area)
  const narrow = (next: string) => {
    const [first] = kindsOf(next)
    setArea(next)
    if (first !== undefined && !kindsOf(next).includes(form.data.kind)) form.setData({ kind: first })
  }
  const rename = (name: string) => form.setData(form.data.key === keyFrom(form.data.name) ? { name, key: keyFrom(name) } : { name })
  const submit = () => form.post(post('/projects'), { onSuccess: () => { form.reset(); onClose() } })
  return (
    <Dialog title={t('prj.project.create')} open={open} onClose={onClose}>
      <Form error={form.error} onSubmit={submit}>
        <TextField label={t('prj.project.name')} required maxLength={80} value={form.data.name} error={form.errors.name} onChange={rename} />
        <TextField label={t('prj.project.key')} required maxLength={10} {...form.field('key')} hint={t('prj.project.keyHint')} />
        <Select label={t('prj.area.label')} search value={area} options={[{ value: '', label: t('prj.area.all') }, ...ALL_AREAS.map((value) => ({ value, label: t(`prj.area.${value}`) }))]} onChange={narrow} />
        <Select label={t('prj.project.kind')} search value={form.data.kind} options={kinds.map((value) => ({ value, label: t(`prj.kind.${value}`) }))} onChange={(kind) => form.setData({ kind })} />
        <Text tone="muted">{t(`prj.kindHint.${form.data.kind}`)}</Text>
        {options.length === 0 ? null : <Select label={t('prj.shared.from')} search value={form.data.like} options={[{ value: '', label: t('prj.shared.own') }, ...options]} onChange={(like) => form.setData({ like })} />}
        {form.data.like === '' ? <Checkbox label={t('prj.project.examples')} checked={form.data.examples} onChange={(examples) => form.setData({ examples })} /> : null}
        <Buttons label={t('prj.create')} disabled={form.processing} onClose={onClose} />
      </Form>
    </Dialog>
  )
}
