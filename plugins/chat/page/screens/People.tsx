import { Button, Form, Row, Text, TextField, useState, useT } from '@a-cloud/ui'
import { post, type People as Data } from '../generated.ts'
import { newKey, useAct, type Outcome } from '../shared/act.ts'
import { Frame } from '../shared/Frame.tsx'
import { PeoplePicker, type Chosen } from '../shared/PeoplePicker.tsx'

export function People({ frame }: Data) {
  const t = useT()
  const act = useAct()
  const [people, setPeople] = useState<Chosen[]>([])
  const [name, setName] = useState('')
  const [text, setText] = useState('')
  const [key] = useState(newKey)
  const [busy, setBusy] = useState(false)
  const say = (at: string) => act.run(post(`/c/${at.slice(3)}/say`), { text: text.trim(), thread: null, quote: null, everywhere: false, key })
  const start = async () => {
    setBusy(true)
    const { ok, value, reason } = await act.ask<Outcome>(post('/talk'), { people: people.map((person) => person.id), name: people.length > 1 ? name : '', key: `${key}-${people.length}` })
    const isSaid = ok && value?.go ? text.trim() === '' || (await say(value.go)) : false
    setBusy(false)
    if (!ok) act.say(reason)
    else if (isSaid && value?.go) act.go(value.go)
  }
  return (
    <Frame title={t('message.new')} frame={frame} at="chat" act={act} listed writing unsaved={text !== '' || name !== ''}>
      <Form label={t('message.new')} onSubmit={() => void start()}>
        <PeoplePicker label={t('people.to')} chosen={people} onChange={setPeople} act={act} autoFocus own />
        {people.length > 1 ? <TextField label={t('group.name')} value={name} onChange={setName} maxLength={80} /> : null}
        <TextField label={t('people.message')} value={text} onChange={setText} multiline maxLength={8000} />
        <Row gap={3}>
          <Button type="submit" variant="filled" disabled={people.length === 0 || busy}>{t(text.trim() !== '' ? 'people.send' : people.length > 1 ? 'people.group' : 'people.write')}</Button>
          <Text tone="muted">{t('people.about')}</Text>
        </Row>
      </Form>
    </Frame>
  )
}
