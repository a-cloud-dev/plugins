import { Button, Callout, Row, Stack, Text, ToggleChip, useCall, useEffect, useRef, useState, useT } from '@a-cloud/ui'
import type { GetPath } from '../generated.ts'
import { post } from '../generated.ts'
import type { Teller } from '../shared/act.ts'
import { fill, headline, span, times } from '../shared/format.ts'
import { nameOf, written } from '../shared/people.ts'
import type { Facts, Invitation, Meeting, Message, Reply } from '../shared/types.ts'

type Props = { message: Message; index: number; teller: Teller }
const REPLIES: Reply[] = ['yes', 'maybe', 'no']

function Answers({ event, onAnswer }: { event: Meeting; onAnswer: (answer: Reply) => void }) {
  const t = useT()
  if (event.called_off) return <Text>{t('invitation.off')}</Text>
  if (event.outdated) return <Text>{t('invitation.old')}</Text>
  if (!event.is_guest) return <Text>{t('invitation.stranger')}</Text>
  return (
    <Row gap={2} wrap>
      <Text>{t('invitation.question')}</Text>
      {REPLIES.map((reply) => (
        <ToggleChip key={reply} label={t(`invitation.${reply}`)} pressed={event.answer === reply} onChange={() => onAnswer(reply)} />
      ))}
    </Row>
  )
}

function About({ event, message }: { event: Omit<Facts, 'zone'> & { zone?: string }; message: Message }) {
  const t = useT()
  const when = span(t, event.start, event.end, event.whole_day, event.zone)
  const isOther = message.from.address.toLowerCase() !== event.address.toLowerCase()
  return (
    <>
      <Text>{event.repeats ? `${when} (${t('invitation.repeats')})` : when}</Text>
      {event.place ? <Text>{event.place.slice(0, 500)}</Text> : null}
      {event.address ? <Text tone="muted">{fill(t('invitation.from'), { who: written({ name: event.organizer, address: event.address }) })}</Text> : null}
      {event.address && isOther ? <Text tone="muted">{fill(t('invitation.other'), { who: written(message.from) })}</Text> : null}
    </>
  )
}

export function Invited({ message, index, teller }: Props) {
  const t = useT()
  const call = useCall()
  const [found, setFound] = useState<Invitation | 'loading' | 'silent'>('loading')
  const running = useRef(false)
  const load = async () => {
    setFound('loading')
    const { data, errors } = await call('get', `/invitation?message=${encodeURIComponent(message.id)}&index=${index}` as GetPath)
    setFound(Object.keys(errors).length > 0 || !data ? 'silent' : (data as unknown as Invitation))
  }
  useEffect(() => void load(), [message.id, index])

  if (found === 'loading') return <Text tone="muted">{t('invitation.loading')}</Text>
  if (found === 'silent') {
    return (
      <Callout title={t('invitation')}>
        <Text>{t('invitation.silent')}</Text>
        <Row><Button variant="outlined" onPress={() => void load()}>{t('invitation.again')}</Button></Row>
      </Callout>
    )
  }
  const { event, facts } = found
  if (found.missing && facts) {
    return (
      <Callout tone={facts.called_off ? 'warning' : 'info'} title={headline(facts.title || t('invitation.untitled'), 200)}>
        <Stack gap={2}>
          <Stack gap={0}><About event={facts} message={message} /></Stack>
          <Text tone={facts.called_off ? undefined : 'muted'}>{t(facts.called_off ? 'invitation.off' : 'invitation.missing')}</Text>
        </Stack>
      </Callout>
    )
  }
  if (!event) return null

  const host = { name: event.organizer, address: event.address }
  const answer = async (reply: Reply) => {
    if (running.current || reply === event.answer) return
    running.current = true
    setFound({ ...found, event: { ...event, answer: reply } })
    const told = await teller.ask<Invitation>('post', post('/invitation'), { message: message.id, index, answer: reply })
    running.current = false
    setFound(told ?? found)
    if (told) teller.say(fill(t('invitation.told'), { who: nameOf(host) }))
  }
  const clashes = event.clashes.map((one) => `${one.title || t('invitation.busy')} (${times(t, one.start, one.end)})`).join(', ')
  return (
    <Callout tone={event.called_off || event.outdated ? 'warning' : 'info'} title={(event.title || t('invitation.untitled')).slice(0, 200)}>
      <Stack gap={2}>
        <Stack gap={0}>
          <About event={event} message={message} />
          {clashes ? <Text>{fill(t('invitation.clash'), { what: clashes })}</Text> : null}
        </Stack>
        <Answers event={event} onAnswer={(reply) => void answer(reply)} />
      </Stack>
    </Callout>
  )
}
