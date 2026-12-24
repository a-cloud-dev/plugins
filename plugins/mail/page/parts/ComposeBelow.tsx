import { Button, IconButton, Row, Spacer, Stack, Text, useState, useT } from '@a-cloud/ui'
import type { Teller } from '../shared/act.ts'
import { nameOf } from '../shared/people.ts'
import type { Frame } from '../shared/types.ts'
import type { Compose } from '../state/useCompose.ts'
import { Extras } from './Extras.tsx'
import { Later, Questions, SendButton, SendKey, useGo } from './Sending.tsx'
import { Attach, Heads, Words } from './WritingFields.tsx'

type Props = { frame: Frame; compose: Compose; teller: Teller; onLeave: () => void }

const NAMED = 3

export function ComposeBelow({ frame, compose, teller, onLeave }: Props) {
  const t = useT()
  const { writing, state, close, discard } = compose
  const [whole, setWhole] = useState(false)
  const sending = useGo(compose, writing)
  if (!writing) return null
  const people = [...writing.to, ...writing.cc, ...writing.bcc].map(nameOf)
  const isFolded = !whole && !writing.renamed && people.length > 0 && !sending.isRefused
  return (
    <Stack gap={3}>
      <Row gap={2}>
        <Text>{isFolded ? `${t(`compose.${writing.title}`)} · ${t('to')} ${people.slice(0, NAMED).join(', ')}${people.length > NAMED ? ` +${people.length - NAMED}` : ''}` : t(`compose.${writing.title}`)}</Text>
        {isFolded ? <Button variant="text" onPress={() => setWhole(true)}>{t('change')}</Button> : null}
        <Text tone="muted" size="small">{state === 'clean' ? '' : t(`draft.${state}`)}</Text>
        <Spacer />
        <IconButton icon="open" label={t('compose.window')} onPress={onLeave} />
        <IconButton icon="close" label={t('close')} onPress={() => void close()} />
      </Row>
      {isFolded ? null : <Heads frame={frame} compose={compose} writing={writing} isRefused={sending.isRefused} />}
      <Words compose={compose} writing={writing} />
      <Row gap={2}>
        <SendButton sending={sending} />
        <Later sending={sending} />
        <Attach compose={compose} />
        <Extras frame={frame} compose={compose} teller={teller} writing={writing} />
        <Spacer />
        <IconButton icon="trash" label={t('draft.discard')} onPress={() => void discard()} />
      </Row>
      <SendKey sending={sending} teller={teller} />
      <Questions sending={sending} />
    </Stack>
  )
}
