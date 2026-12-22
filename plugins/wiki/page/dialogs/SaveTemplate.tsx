import { Button, Dialog, Form, Row, Stack, TextField, useState, useT } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'

export function SaveTemplate({ page, title, act, onClose }: { page: number; title: string; act: Act; onClose: () => void }) {
  const t = useT()
  const [name, setName] = useState(title)
  const [description, setDescription] = useState('')
  const save = async () => {
    if (await act.run('post', `/pages/${page}/template`, { title: name, description }, t('template.done'))) onClose()
  }
  return (
    <Dialog title={t('template.save')} description={t('template.save.body')} open onClose={onClose}>
      <Form onSubmit={() => void save()}>
        <Stack gap={3}>
          <TextField label={t('page.title')} required autoFocus maxLength={250} value={name} onChange={setName} />
          <TextField label={t('space.description')} maxLength={500} value={description} onChange={setDescription} />
          <Row align="end" gap={2}>
            <Button onPress={onClose}>{t('cancel')}</Button>
            <Button type="submit" variant="filled" disabled={act.busy || name.trim() === ''}>
              {t('save')}
            </Button>
          </Row>
        </Stack>
      </Form>
    </Dialog>
  )
}
