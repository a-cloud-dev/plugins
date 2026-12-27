import { Button, Dialog, Form, Row, TextField, useState, useT } from '@a-cloud/ui'
import { post, remove } from '../generated.ts'
import type { Act } from '../shared/act.ts'

export type Folder = { id: number; name: string } | null

export function folderOf(told: string): Folder {
  const [, id = '', name = ''] = /^(\d+):([\s\S]*)$/.exec(told) ?? []
  return id === '' ? null : { id: Number(id), name }
}

export function FolderDialog({ room, folder, act, onClose }: { room: string; folder: Folder; act: Act; onClose: () => void }) {
  const t = useT()
  const [name, setName] = useState(folder?.name ?? '')
  const [problem, setProblem] = useState('')
  const title = t(folder === null ? 'folder.new' : 'folder.edit')
  const save = async () => {
    const { ok, reason } = await act.ask(folder === null ? post(`/c/${room}/folders`) : post(`/c/${room}/folders/${folder.id}`), { name })
    if (ok) onClose()
    else setProblem(reason)
  }
  const discard = async (id: number) => {
    if (await act.drop(remove(`/c/${room}/folders/${id}`))) onClose()
  }
  return (
    <Dialog title={title} description={t(folder === null ? 'folder.about' : 'folder.removing')} open onClose={onClose}>
      <Form label={title} onSubmit={() => void save()}>
        <TextField label={t('folder.name')} value={name} onChange={setName} error={problem === '' ? undefined : problem} maxLength={60} required />
        <Row align={folder === null ? 'end' : 'between'} gap={2}>
          {folder === null ? <Button onPress={onClose}>{t('cancel')}</Button> : <Button variant="danger" onPress={() => void discard(folder.id)}>{t('folder.remove')}</Button>}
          <Button type="submit" variant="filled" disabled={name.trim() === ''}>{t(folder === null ? 'create' : 'save')}</Button>
        </Row>
      </Form>
    </Dialog>
  )
}
