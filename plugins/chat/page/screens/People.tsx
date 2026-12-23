import { Button, Stack, Text, useState, useT } from '@a-cloud/ui'
import { post, type People as Data } from '../generated.ts'
import { newKey, useAct, type Outcome } from '../shared/act.ts'
import { Frame } from '../shared/Frame.tsx'
import { PeoplePicker, type Chosen } from '../shared/PeoplePicker.tsx'

export function People({ frame }: Data) {
  const t = useT()
  const act = useAct()
  const [people, setPeople] = useState<Chosen[]>([])
  const [key] = useState(newKey)
  const [busy, setBusy] = useState(false)
  const start = async () => {
    setBusy(true)
    const { ok, value, reason } = await act.ask<Outcome>(post('/talk'), { people: people.map((person) => person.id), key: `${key}-${people.length}` })
    setBusy(false)
    if (!ok) act.say(reason)
    else if (value?.go) act.go(value.go)
  }
  return (
    <Frame title={t('message.new')} frame={frame} at="people" act={act}>
      <Stack gap={3}>
        <Text tone="muted">{t('people.about')}</Text>
        <PeoplePicker label={t('people.to')} chosen={people} onChange={setPeople} act={act} autoFocus most={20} />
        <Button variant="filled" disabled={people.length === 0 || busy} onPress={() => void start()}>{t(people.length > 1 ? 'people.group' : 'people.write')}</Button>
      </Stack>
    </Frame>
  )
}
