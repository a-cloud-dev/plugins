import { Dialog, Stack, TextField, useState, useT } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'

export function SaveTemplate({ page, title, act, onClose }: { page: number; title: string; act: Act; onClose: () => void }) {
  const t = useT()
  const [name, setName] = useState(title)
  const [description, setDescription] = useState('')
  const save = async () => {
    if (await act.run('post', `/pages/${page}/template`, { title: name, description }, { done: t('template.done') })) onClose()
  }
  return (
    <Dialog title={t('template.save')} description={t('template.save.body')} open confirm={{ label: t('save'), disabled: act.busy || name.trim() === '' }} onConfirm={() => void save()} onClose={onClose}>
      <Stack gap={3}>
        <TextField label={t('page.title')} required maxLength={250} value={name} onChange={setName} />
        <TextField label={t('space.description')} maxLength={500} value={description} onChange={setDescription} />
      </Stack>
    </Dialog>
  )
}
