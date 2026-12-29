import { Switch, Text, TextField, useRef, useState, useT, useVisit } from '@a-cloud/ui'
import type { People as Data } from '../generated.ts'
import { Area } from '../room/Area.tsx'
import { useAct } from '../shared/act.ts'
import { keepWaiting, lookOf, metIn, peoplePath, waiting, type Begins } from '../shared/beginning.ts'
import { Frame, type Pressed } from '../shared/Frame.tsx'
import { Inset } from '../shared/Inset.tsx'
import { PeoplePicker, type Chosen } from '../shared/PeoplePicker.tsx'

export function People(data: Data) {
  const { frame, to } = data
  const t = useT()
  const act = useAct()
  const visit = useVisit()
  const [people, setPeople] = useState<Chosen[]>(to.map(({ id, name }) => ({ id, name })))
  const [name, setName] = useState('')
  const [wantsSealed, setSealed] = useState(false)
  const [words] = useState(waiting())
  const [isWritten, setWritten] = useState(words !== '')
  const [pressed, press] = useState<Pressed>(null)
  const [isFailed, setFailed] = useState(false)
  const [tries, setTries] = useState(0)
  const asked = useRef(0)
  const { isKnown, talk } = metIn(data, people, name)
  const lookUp = async (next: Chosen[]) => {
    asked.current += 1
    const turn = asked.current
    setTries(turn)
    setFailed(false)
    const errors = await visit('get', peoplePath(next), undefined, { background: true })
    if (turn === asked.current && Object.keys(errors).length > 0) setFailed(true)
  }
  const choose = (next: Chosen[]) => {
    setPeople(next)
    void lookUp(next)
  }
  const isGroup = people.length > 1
  const canSeal = frame.sealing !== null && people.length === 1 && people[0]?.id !== frame.me
  const isAway = frame.sealed_away && people.length === 1
  const sealed = canSeal && wantsSealed
  const begins: Begins = { people: people.map((person) => person.id), names: people.map((person) => person.name), name: isGroup ? name.trim() : '', look: lookOf(isKnown, isFailed), tries, words, sealed }
  const hear = (written: string) => {
    keepWaiting(written)
    setWritten(written !== '')
  }
  return (
    <Frame title={t('message.new')} frame={frame} at="chat" act={act} pressed={pressed} listed filled writing unsaved={isWritten || name !== ''}>
      <Inset>
        <PeoplePicker label={t('people.to')} chosen={people} onChange={choose} act={act} autoFocus={to.length === 0} own line />
        {isGroup ? <TextField variant="line" label={t(isKnown && data.met ? 'people.another' : 'group.name')} value={name} onChange={setName} maxLength={80} /> : null}
        {canSeal ? <Switch label={t('sealed.switch')} checked={wantsSealed} onChange={setSealed} /> : null}
        {isAway ? <Text tone="muted">{t('sealed.away')}</Text> : null}
      </Inset>
      <Area frame={frame} area="chat" data={sealed ? null : talk} notices={null} calls={null} act={act} onWish={() => undefined} onKey={(does, value) => press({ does, value, count: (pressed?.count ?? 0) + 1 })} onWritten={hear} onLookup={() => void lookUp(people)} barred={false} begins={begins} />
    </Frame>
  )
}
