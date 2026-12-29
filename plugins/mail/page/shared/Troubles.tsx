import { Button, Callout, Row, Text, useT } from '@a-cloud/ui'
import { post, remove } from '../generated.ts'
import type { Teller } from './act.ts'
import { addressTitle, fill, headline, type Texts } from './format.ts'
import type { Frame } from './types.ts'

type Trouble = Frame['troubles'][number]

const PART = 140

function titleOf(t: Texts, { kind, from, subject, people, reason }: Trouble): string {
  const words = { subject: headline(subject, PART) || t('subject.none'), from: addressTitle(from, PART), people: headline(people.join(', '), PART), reason: headline(reason, PART) }
  return fill(t(kind === 'unsure' ? 'trouble.unsure' : kind === 'unsent' ? 'trouble.unsent' : 'trouble'), words)
}

export function Troubles({ troubles, here, teller }: { troubles: Trouble[]; here: string; teller: Teller }) {
  const t = useT()
  const show = (one: Trouble) => {
    const isUnsure = one.kind === 'unsure'
    return (
      <Callout key={one.id} tone={isUnsure ? 'warning' : 'danger'} title={titleOf(t, one)}>
        {isUnsure ? <Text>{t('trouble.unsure.why')}</Text> : null}
        <Row gap={2} wrap>
          {one.kind === 'undelivered' ? null : <Button onPress={() => void teller.run('post', post(`/troubles/${one.id}/again`), {}, here)}>{t('trouble.again')}</Button>}
          <Button onPress={() => void teller.run('delete', remove(`/troubles/${one.id}`), {}, here)}>{t(isUnsure ? 'trouble.leave' : 'hide')}</Button>
        </Row>
      </Callout>
    )
  }
  return <>{troubles.map(show)}</>
}
