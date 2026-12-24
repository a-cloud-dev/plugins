import { Button, Dialog, Form, List, ListItem, Row, Stack, Text, TextField, useState, useT } from '@a-cloud/ui'
import type { Act } from '../shared/act.ts'
import { fill } from '../shared/format.ts'
import type { Party } from '../shared/types.ts'
import { PeoplePicker } from './PeoplePicker.tsx'

export function Share({ page, me, act, onClose }: { page: number; me: string; act: Act; onClose: () => void }) {
  const t = useT()
  const [people, setPeople] = useState<Party[]>([])
  const [words, setWords] = useState('')
  const [failed, setFailed] = useState(false)
  const send = async () => {
    const done = await act.run('post', `/pages/${page}/share`, { people: people.map((one) => one.id), words }, t('share.done'))
    if (done) onClose()
    else setFailed(true)
  }
  return (
    <Dialog title={t('share.title')} description={t('share.body')} open onClose={onClose}>
      <Form onSubmit={() => void send()}>
        <Stack gap={3}>
          <PeoplePicker label={t('share.people')} persons without={[{ kind: 'user', id: me, name: '' }, ...people]} onPick={(party) => setPeople([...people, party])} />
          {people.length === 0 ? null : (
            <List label={t('share.people')}>
              {people.map((one) => (
                <ListItem
                  key={one.id}
                  title={one.name}
                  leading={[{ kind: 'avatar', name: one.name }]}
                  actions={[{ id: 'remove', icon: 'close', label: fill(t('people.remove'), { name: one.name }) }]}
                  onAction={() => setPeople(people.filter((other) => other.id !== one.id))}
                />
              ))}
            </List>
          )}
          <TextField label={t('share.words')} multiline maxLength={300} value={words} onChange={setWords} />
          {failed && act.message !== '' ? <Text tone="danger">{act.message}</Text> : null}
          <Row align="end" gap={2}>
            <Button onPress={onClose}>{t('cancel')}</Button>
            <Button type="submit" variant="filled" disabled={act.busy || people.length === 0}>
              {t('share.send')}
            </Button>
          </Row>
        </Stack>
      </Form>
    </Dialog>
  )
}
