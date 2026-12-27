import { Button, Checkbox, Dialog, Form, Row, Select, TextField, useState, useT } from '@a-cloud/ui'
import { post, type TeamLine } from '../generated.ts'
import { newKey, type Act, type Outcome } from '../shared/act.ts'
import { PeoplePicker, type Chosen } from '../shared/PeoplePicker.tsx'

export function NewChannel({ teams, team, act, onClose }: { teams: TeamLine[]; team?: number; act: Act; onClose: () => void }) {
  const t = useT()
  const inUse = teams.filter((one) => !one.shut)
  const [name, setName] = useState('')
  const [topic, setTopic] = useState('')
  const [listed, setListed] = useState(true)
  const [within, setWithin] = useState(team === undefined ? '' : String(team))
  const [people, setPeople] = useState<Chosen[]>([])
  const [problem, setProblem] = useState('')
  const [busy, setBusy] = useState(false)
  const [key] = useState(newKey)
  const create = async () => {
    setBusy(true)
    const { ok, value, reason } = await act.ask<Outcome>(post('/channels'), { name, topic, listed, team: within === '' ? null : Number(within), people: people.map((person) => person.id), key })
    setBusy(false)
    if (!ok) return setProblem(reason)
    onClose()
    if (value?.go) act.go(value.go)
  }
  return (
    <Dialog title={t('channel.new')} description={t('channel.about')} open onClose={onClose}>
      <Form label={t('channel.new')} onSubmit={() => void create()}>
        <TextField label={t('channel.name')} placeholder={t('channel.example')} value={name} onChange={setName} error={problem === '' ? undefined : problem} maxLength={80} required />
        <TextField label={t('channel.topic')} value={topic} onChange={setTopic} maxLength={250} />
        {inUse.length > 0 ? <Select label={t('channel.team')} value={within} options={[{ value: '', label: t('channel.noTeam') }, ...inUse.map((one) => ({ value: String(one.id), label: one.name }))]} onChange={setWithin} /> : null}
        <Checkbox label={t(within === '' ? 'channel.listed' : 'channel.forTeam')} checked={listed} onChange={setListed} />
        {within !== '' && listed ? null : <PeoplePicker label={t('channel.people')} chosen={people} onChange={setPeople} act={act} />}
        <Row align="end" gap={2}>
          <Button onPress={onClose}>{t('cancel')}</Button>
          <Button type="submit" variant="filled" disabled={busy || name.trim() === ''}>{t('channel.create')}</Button>
        </Row>
      </Form>
    </Dialog>
  )
}
