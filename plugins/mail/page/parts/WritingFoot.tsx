import { IconButton, Row, Spacer, useT } from '@a-cloud/ui'
import type { Teller } from '../shared/act.ts'
import type { Frame } from '../shared/types.ts'
import type { Compose } from '../state/useCompose.ts'
import type { Writing } from '../state/writing.ts'
import { Extras } from './Extras.tsx'
import { Later, SendButton, type Go } from './Sending.tsx'
import { Attach } from './WritingFields.tsx'

type Props = { frame: Frame; compose: Compose; teller: Teller; writing: Writing; sending: Go; isWindow?: boolean; onDiscard: () => void }

export function WritingFoot({ frame, compose, teller, writing, sending, isWindow = false, onDiscard }: Props) {
  const t = useT()
  return (
    <Row gap={2}>
      <SendButton sending={sending} />
      <Later sending={sending} />
      <Attach compose={compose} isClip={isWindow} />
      <Extras frame={frame} compose={compose} teller={teller} writing={writing} />
      <Spacer />
      <IconButton icon="trash" label={t('draft.discard')} onPress={onDiscard} />
    </Row>
  )
}
