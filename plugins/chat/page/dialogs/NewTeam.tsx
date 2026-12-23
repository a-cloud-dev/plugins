import { Button, Dialog, Form, Row, TextField, useState, useT } from '@a-cloud/ui'
import { post } from '../generated.ts'
import { newKey, type Act, type Outcome } from '../shared/act.ts'
import { PeoplePicker, type Chosen } from '../shared/PeoplePicker.tsx'

export function NewTeam({ act, onClose }: { act: Act; onClose: () => void }) {
  const t = useT()
  const [name, setName] = useState('')
  const [about, setAbout] = useState('')
  const [people, setPeople] = useState<Chosen[]>([])
  const [problem, setProblem] = useState('')
  const [busy, setBusy] = useState(false)
  const [key] = useState(newKey)
  const create = async () => {
    setBusy(true)
    const { ok, value, reason } = await act.ask<Outcome>(post('/teams'), { name, about, general: t('team.general'), people, key })
    setBusy(false)
    if (!ok) return setProblem(reason)
    onClose()
    if (value?.go) act.go(value.go)
  }
  return (
    <Dialog title={t('team.new')} description={t('teams.about')} open onClose={onClose}>
      <Form label={t('team.new')} onSubmit={() => void create()}>
        <TextField label={t('team.name')} placeholder={t('team.example')} value={name} onChange={setName} error={problem === '' ? undefined : problem} maxLength={60} autoFocus required />
        <TextField label={t('team.words')} value={about} onChange={setAbout} maxLength={250} />
        <PeoplePicker label={t('channel.people')} chosen={people} onChange={setPeople} act={act} />
        <Row align="end" gap={2}>
          <Button onPress={onClose}>{t('cancel')}</Button>
          <Button type="submit" variant="filled" disabled={busy || name.trim() === ''}>{t('team.create')}</Button>
        </Row>
      </Form>
    </Dialog>
  )
}
