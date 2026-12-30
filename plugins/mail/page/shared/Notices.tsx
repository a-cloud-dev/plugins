import { Button, Callout, Row, Stack, Text, useState, useT } from '@a-cloud/ui'
import { post, remove } from '../generated.ts'
import type { Teller } from './act.ts'
import { addressTitle, fill, headline, many, type Texts } from './format.ts'
import { boxOf, isFar, mailPath, setupPath } from './paths.ts'
import type { Frame } from './types.ts'
import type { Unanswered } from '../generated.ts'
import { useGoing } from './visit.ts'

type Trouble = Frame['troubles'][number]
type Shown = { here: string; teller: Teller }
type Thing = { key: string; tone: 'danger' | 'warning' | 'info'; title: string; body: ReturnType<typeof Row> }

const PART = 140
const MANY = 20
const KINDS = ['undelivered', 'unsent', 'unsure']

function titleOf(t: Texts, { kind, from, subject, people, reason }: Trouble): string {
  const words = { subject: headline(subject, PART) || t('subject.none'), from: addressTitle(from, PART), people: headline(people.join(', '), PART), reason: headline(reason, PART) }
  return fill(t(kind === 'unsure' ? 'trouble.unsure' : kind === 'unsent' ? 'trouble.unsent' : 'trouble'), words)
}

function TroubleBody({ one, here, teller }: Shown & { one: Trouble }) {
  const t = useT()
  const [isOpen, setOpen] = useState(false)
  const isUnsure = one.kind === 'unsure'
  return (
    <>
      {isUnsure ? <Text tone="muted">{t('trouble.unsure.why')}</Text> : null}
      {isOpen ? <Text tone="muted" size="small">{one.details}</Text> : null}
      <Row gap={2} wrap>
        {one.kind === 'undelivered' ? null : <Button onPress={() => void teller.run('post', post(`/troubles/${one.id}/again`), {}, here)}>{t('trouble.again')}</Button>}
        <Button onPress={() => void teller.run('delete', remove(`/troubles/${one.id}`), {}, here)}>{t(isUnsure ? 'trouble.leave' : 'hide')}</Button>
        {one.details === '' ? null : <Button variant="text" expanded={isOpen} onPress={() => setOpen(!isOpen)}>{t('trouble.details')}</Button>}
      </Row>
    </>
  )
}

function StuckBody({ here, teller }: Shown) {
  const t = useT()
  return (
    <>
      <Text tone="muted">{t('stuck.why')}</Text>
      <Row gap={2} wrap>
        <Button onPress={() => void teller.run('post', post('/stuck'), {}, here)}>{t('stuck.again')}</Button>
        <Button onPress={() => void teller.run('delete', remove('/stuck'), {}, here)}>{t('stuck.back')}</Button>
      </Row>
    </>
  )
}

function Several({ things }: { things: Thing[] }) {
  const t = useT()
  const [isOpen, setOpen] = useState(false)
  const [first] = things
  return (
    <Callout tone={first?.tone} title={fill(t('things'), { n: String(things.length) })}>
      <Stack gap={isOpen ? 4 : 2}>
        {isOpen
          ? things.map(({ key, title, body }) => (
              <Stack key={key} gap={2}>
                <Text>{title}</Text>
                {body}
              </Stack>
            ))
          : <Text>{first?.title ?? ''}</Text>}
        <Row><Button variant={isOpen ? 'text' : undefined} expanded={isOpen} onPress={() => setOpen(!isOpen)}>{t(isOpen ? 'things.fewer' : 'things.show')}</Button></Row>
      </Stack>
    </Callout>
  )
}

function UnansweredBody({ message, talk, here, teller }: Shown & Pick<Unanswered, 'message' | 'talk'>) {
  const t = useT()
  const visit = useGoing()
  return (
    <Row gap={2} wrap>
      <Button onPress={() => void visit('get', mailPath({ place: 'inbox', query: '', unread: false }, { open: talk }))}>{t('unanswered.open')}</Button>
      <Button variant="text" onPress={() => void teller.run('post', post('/unanswered'), { message }, here)}>{t('unanswered.hide')}</Button>
    </Row>
  )
}

export function Notices({ frame, unanswered, here, teller }: Shown & { frame: Frame; unanswered: Unanswered[] }) {
  const t = useT()
  const visit = useGoing()
  const far = frame.mailboxes.find(({ id }) => id !== null && isFar(frame.person) && id === boxOf(frame.person))
  const address = addressTitle(far?.address ?? '')
  const going = (tab: string, label: string) => <Row gap={2}><Button onPress={() => void visit('get', setupPath(tab))}>{label}</Button></Row>
  const things: Thing[] = []
  if (far?.trouble === 'refused') things.push({ key: 'refused', tone: 'warning', title: fill(t('box.refused'), { address }), body: going('accounts', t('box.enter')) })
  for (const kind of KINDS) {
    for (const one of frame.troubles.filter((trouble) => trouble.kind === kind)) {
      things.push({ key: `trouble${one.id}`, tone: kind === 'unsure' ? 'warning' : 'danger', title: titleOf(t, one), body: <TroubleBody one={one} here={here} teller={teller} /> })
    }
  }
  if (far && frame.stuck > 0) things.push({ key: 'stuck', tone: 'warning', title: fill(many(t, 'stuck', frame.stuck), { address }), body: <StuckBody here={here} teller={teller} /> })
  if (!isFar(frame.person)) {
    if (frame.alarm.silent) things.push({ key: 'silent', tone: 'danger', title: t('silent'), body: <Text tone="muted">{t('silent.why')}</Text> })
    if (frame.alarm.waiting) things.push({ key: 'waiting', tone: 'danger', title: t('unsigned.waiting'), body: <Stack gap={2}><Text tone="muted">{t('unsigned.waiting.why')}</Text>{going('domains', t('unsigned.show'))}</Stack> })
    for (const domain of frame.alarm.unsigned) things.push({ key: `unsigned${domain}`, tone: 'warning', title: fill(t('unsigned'), { domain }), body: going('domains', t('unsigned.show')) })
  }
  if (frame.away) things.push({ key: 'away', tone: 'info', title: t('away.on'), body: going('writing', t('away.change')) })
  for (const { message, talk, subject, people } of unanswered) {
    const words = { people: headline(people.join(', '), PART), subject: headline(subject, PART) || t('subject.none') }
    things.push({ key: `unanswered${talk}`, tone: 'info', title: fill(t('unanswered'), words), body: <UnansweredBody message={message} talk={talk} here={here} teller={teller} /> })
  }
  const [only] = things
  return (
    <>
      {far && !far.copied && far.trouble === '' ? <Text tone="muted" size="small">{t('box.coming')}</Text> : null}
      {far?.trouble === '' && frame.on_the_way >= MANY ? <Text tone="muted" size="small">{fill(many(t, 'on.way', frame.on_the_way), { address })}</Text> : null}
      {things.length > 1 ? <Several things={things} /> : only ? <Callout tone={only.tone} title={only.title}>{only.body}</Callout> : null}
    </>
  )
}
