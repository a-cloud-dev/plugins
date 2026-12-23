import { Button, Dialog, Form, Row, Select, TextField, useCall, useState } from '@a-cloud/ui'
import { useRefusal, useTurn } from './act.ts'
import { get, post } from './generated.ts'
import { useText } from './model.ts'
import type { ProjectView } from './types.ts'

export function NewBoard({ project, onClose }: { project: ProjectView; onClose: () => void }) {
  const t = useText()
  const call = useCall()
  const refusal = useRefusal()
  const visit = useTurn()
  const [name, setName] = useState('')
  const [kind, setKind] = useState('kanban')
  const [error, setError] = useState('')
  const submit = async () => {
    const { data, errors } = await call('post', post(`/${project.key}/boards`), { board: { name, kind } })
    const first = refusal(errors)
    if (first !== undefined) return setError(first)
    onClose()
    void visit('get', get(`/${project.key}/boards/${(data as { id: number }).id}`))
  }
  return (
    <Dialog title={t('prj.board.create')} open onClose={onClose}>
      <Form error={error} onSubmit={() => void submit()}>
        <TextField label={t('prj.board.name')} required autoFocus maxLength={80} value={name} onChange={setName} />
        <Select label={t('prj.board.kind')} value={kind} options={['kanban', 'scrum'].map((value) => ({ value, label: t(`prj.board.kind.${value}`) }))} onChange={setKind} />
        <Row gap={2} align="end">
          <Button variant="text" onPress={onClose}>{t('prj.cancel')}</Button>
          <Button type="submit" variant="filled" disabled={name.trim() === ''}>{t('prj.create')}</Button>
        </Row>
      </Form>
    </Dialog>
  )
}
