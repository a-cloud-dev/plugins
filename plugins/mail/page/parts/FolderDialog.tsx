import { Button, Dialog, Form, Row, TextField, useState, useT } from '@a-cloud/ui'
import { post, put } from '../generated.ts'
import type { Teller } from '../shared/act.ts'
import type { Folder } from '../shared/types.ts'

type Props = { folder?: Folder; here: string; teller: Teller; onClose: () => void }

export function FolderDialog({ folder, here, teller, onClose }: Props) {
  const t = useT()
  const [name, setName] = useState(folder?.name ?? '')
  const save = async () => {
    if (name.trim() === '') return
    const done = folder ? await teller.run('put', put(`/folders/${folder.id}`), { name }, here) : await teller.run('post', post('/folders'), { name }, here)
    if (done) onClose()
  }
  return (
    <Dialog title={folder ? t('folder.rename') : t('folder.new')} open onClose={onClose}>
      <Form onSubmit={() => void save()}>
        <TextField label={t('name')} value={name} autoFocus maxLength={100} onChange={setName} />
        <Row gap={2} align="end">
          <Button variant="text" onPress={onClose}>{t('cancel')}</Button>
          <Button variant="filled" type="submit" disabled={name.trim() === '' || teller.busy}>{t('save')}</Button>
        </Row>
      </Form>
    </Dialog>
  )
}
