import { Button, Dialog, Form, PeopleField, Row, TextField, useState, type ComponentProps } from '@a-cloud/ui'
import { findParties, passOn, writeTo } from '@/app/data/people'
import { isMe } from '@/app/engine/identity'
import type { Occurrence } from '@/app/engine/occurrence'
import { useEnv } from '@/app/state/env'

type Field = ComponentProps<'PeopleField'>
type Tell = (message: string) => void
type Props = { occurrence: Occurrence; tell: Tell; onClose: () => void }

const LONGEST = 200
const MOST_FOUND = 20

function useSending(tell: Tell, onClose: () => void) {
  const { t } = useEnv()
  const [isSending, setSending] = useState(false)
  const send = async (work: () => Promise<string>) => {
    if (isSending) return
    setSending(true)
    try {
      tell(await work())
      onClose()
    } catch {
      tell(t('cal.toast.failed'))
      setSending(false)
    }
  }
  return { isSending, send }
}

export function Forward({ occurrence, tell, onClose }: Props) {
  const { t, myAddresses } = useEnv()
  const { isSending, send } = useSending(tell, onClose)
  const [chosen, setChosen] = useState<Field['value']>([])
  const [found, setFound] = useState<Field['found']>(undefined)
  const invited = Object.values(occurrence.fields.participants).map(({ email }) => email)
  const search = async (query: string) => {
    const parties = await findParties(query).catch(() => [])
    const people = parties.filter(({ kind, address }) => kind === 'user' && !isMe(myAddresses, address) && !invited.includes(address)).slice(0, MOST_FOUND)
    setFound({ query, people: people.map(({ id, name, address }) => ({ id, title: name, description: address })) })
  }
  const isKnown = (id: string) => [...chosen, ...(found?.people ?? [])].some((one) => one.id === id)
  const pass = () => {
    if (chosen.length === 0) return
    void send(async () => {
      await passOn(occurrence.source, chosen.map(({ id }) => id))
      return t('cal.forward.done', { names: chosen.map(({ title }) => title).join(', ') })
    })
  }
  return (
    <Dialog open title={t('cal.forward')} description={t(occurrence.source.recurrenceRules.length > 0 ? 'cal.forward.series' : 'cal.forward.hint')} onClose={onClose}>
      <Form label={t('cal.forward')} onSubmit={pass}>
        <PeopleField label={t('cal.guests.add')} value={chosen} {...(found ? { found } : {})} onSearch={(query) => void search(query)} onChange={(people) => setChosen(people.filter((person) => isKnown(person.id)))} />
        <Row align="end" gap={2}>
          <Button onPress={onClose}>{t('cal.cancel')}</Button>
          <Button variant="filled" type="submit" disabled={chosen.length === 0 || isSending}>{t('cal.forward.send')}</Button>
        </Row>
      </Form>
    </Dialog>
  )
}

export function Write({ occurrence, tell, onClose }: Props) {
  const { t } = useEnv()
  const { isSending, send } = useSending(tell, onClose)
  const [text, setText] = useState('')
  const words = text.trim()
  const write = () => {
    if (words === '') return
    void send(async () => {
      const missed = await writeTo(occurrence, words)
      return missed.length === 0 ? t('cal.write.done') : t('cal.write.missed', { names: missed.join(', ') })
    })
  }
  return (
    <Dialog open title={t('cal.guests.write')} description={t('cal.write.hint', { title: occurrence.title || t('cal.noTitle') }).slice(0, 500)} onClose={onClose}>
      <Form label={t('cal.guests.write')} onSubmit={write}>
        <TextField autoFocus multiline label={t('cal.write.text')} value={text} maxLength={LONGEST} hint={`${text.length} / ${LONGEST}`} onChange={setText} />
        <Row align="end" gap={2}>
          <Button onPress={onClose}>{t('cal.cancel')}</Button>
          <Button variant="filled" type="submit" disabled={words === '' || isSending}>{t('cal.write.send')}</Button>
        </Row>
      </Form>
    </Dialog>
  )
}
