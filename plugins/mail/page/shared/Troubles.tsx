import { Button, Callout, Row, Text, useState, useT } from '@a-cloud/ui'
import { post, remove } from '../generated.ts'
import type { Teller } from './act.ts'
import { addressTitle, fill, headline, many, type Texts } from './format.ts'
import type { Frame } from './types.ts'

type Trouble = Frame['troubles'][number]

const PART = 140
const KINDS = ['undelivered', 'unsent', 'unsure']

function titleOf(t: Texts, { kind, from, subject, people, reason }: Trouble): string {
  const words = { subject: headline(subject, PART) || t('subject.none'), from: addressTitle(from, PART), people: headline(people.join(', '), PART), reason: headline(reason, PART) }
  return fill(t(kind === 'unsure' ? 'trouble.unsure' : kind === 'unsent' ? 'trouble.unsent' : 'trouble'), words)
}

type Shown = { here: string; teller: Teller }

function Single({ one, here, teller }: Shown & { one: Trouble }) {
  const t = useT()
  const [isOpen, setOpen] = useState(false)
  const isUnsure = one.kind === 'unsure'
  return (
    <Callout tone={isUnsure ? 'warning' : 'danger'} title={titleOf(t, one)}>
      {isUnsure ? <Text>{t('trouble.unsure.why')}</Text> : null}
      {isOpen ? <Text tone="muted" size="small">{one.details}</Text> : null}
      <Row gap={2} wrap>
        {one.kind === 'undelivered' ? null : <Button onPress={() => void teller.run('post', post(`/troubles/${one.id}/again`), {}, here)}>{t('trouble.again')}</Button>}
        <Button onPress={() => void teller.run('delete', remove(`/troubles/${one.id}`), {}, here)}>{t(isUnsure ? 'trouble.leave' : 'hide')}</Button>
        {one.details === '' ? null : <Button variant="text" expanded={isOpen} onPress={() => setOpen(!isOpen)}>{t('trouble.details')}</Button>}
      </Row>
    </Callout>
  )
}

function Several({ kind, all, ...shown }: Shown & { kind: string; all: Trouble[] }) {
  const t = useT()
  const [isOpen, setOpen] = useState(false)
  return (
    <>
      <Callout tone={kind === 'unsure' ? 'warning' : 'danger'} title={many(t, `trouble.${kind}`, all.length)}>
        <Row><Button expanded={isOpen} onPress={() => setOpen(!isOpen)}>{t(isOpen ? 'trouble.fewer' : 'trouble.show')}</Button></Row>
      </Callout>
      {isOpen ? all.map((one) => <Single key={one.id} one={one} {...shown} />) : null}
    </>
  )
}

export function Troubles({ troubles, ...shown }: Shown & { troubles: Trouble[] }) {
  const kinds = KINDS.map((kind) => ({ kind, all: troubles.filter((one) => one.kind === kind) }))
  return <>{kinds.map(({ kind, all }) => (all.length > 1 ? <Several key={kind} kind={kind} all={all} {...shown} /> : all.map((one) => <Single key={one.id} one={one} {...shown} />)))}</>
}
