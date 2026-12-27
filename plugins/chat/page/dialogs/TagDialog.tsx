import { Button, Checkbox, Dialog, Form, Row, SearchField, Stack, Text, TextField, useState, useT } from '@a-cloud/ui'
import { post, type TagView, type TeammateView } from '../generated.ts'
import type { Act } from '../shared/act.ts'

const MANY = 10
const MOST_SHOWN = 40

export function TagDialog({ team, tag, mates, act, onClose }: { team: number; tag: TagView | null; mates: TeammateView[]; act: Act; onClose: () => void }) {
  const t = useT()
  const [name, setName] = useState(tag?.name ?? '')
  const [people, setPeople] = useState(tag?.people ?? [])
  const [typed, setTyped] = useState('')
  const [problem, setProblem] = useState('')
  const found = mates.filter((mate) => mate.name.toLowerCase().includes(typed.trim().toLowerCase())).slice(0, MOST_SHOWN)
  const save = async () => {
    const { ok, reason } = await act.ask(tag === null ? post(`/teams/${team}/tags`) : post(`/teams/${team}/tags/${tag.id}`), { name, people })
    if (!ok) return setProblem(reason)
    act.say(t('saved'))
    onClose()
  }
  const title = t(tag === null ? 'tag.new' : 'tag.edit')
  return (
    <Dialog title={title} description={t('tag.about')} open onClose={onClose}>
      <Form label={title} onSubmit={() => void save()}>
        <TextField label={t('tag.name')} placeholder={t('tag.example')} value={name} onChange={setName} error={problem === '' ? undefined : problem} maxLength={60} required />
        {mates.length > MANY ? <SearchField label={t('panel.members')} value={typed} onChange={setTyped} /> : null}
        <Stack gap={1}>
          {found.map(({ person, name: called }) => <Checkbox key={person} label={called} checked={people.includes(person)} onChange={(on) => setPeople(on ? [...people, person] : people.filter((one) => one !== person))} />)}
        </Stack>
        <Text tone="muted" size="small">{t('choose.count').replace('{count}', String(people.length))}</Text>
        <Row align="end" gap={2}>
          <Button onPress={onClose}>{t('cancel')}</Button>
          <Button type="submit" variant="filled" disabled={name.trim() === '' || people.length === 0}>{t('save')}</Button>
        </Row>
      </Form>
    </Dialog>
  )
}
