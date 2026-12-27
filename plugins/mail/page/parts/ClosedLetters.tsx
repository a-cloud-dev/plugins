import { Button, Row, Stack, useState, useT } from '@a-cloud/ui'
import { fill } from '../shared/format.ts'
import type { Message } from '../shared/types.ts'
import { Letters, type LettersEvents } from './Letters.tsx'
import { closedOf } from './MessageCard.tsx'

type Props = LettersEvents & { run: Message[]; below: boolean; marked: string[] }

const MOST = 12
const ENDS = 3
const AT_ONCE = 50

function portions(run: Message[]): Message[][] {
  const count = Math.max(1, Math.ceil(run.length / AT_ONCE))
  return Array.from({ length: count }, (_, at) => run.slice(at * AT_ONCE, (at + 1) * AT_ONCE))
}

export function ClosedLetters({ run, below, marked, ...heard }: Props) {
  const t = useT()
  const [asked, setAsked] = useState(0)
  const start = ENDS + asked
  const left = run.length > MOST ? Math.max(0, run.length - ENDS - start) : 0
  const early = portions(left > 0 ? run.slice(0, start) : run)
  const late = left > 0 ? run.slice(-ENDS) : []
  const drawn = (some: Message[], isLast: boolean) => (
    <Letters key={some[0]?.id ?? ''} data={{ closed: some.map((message) => closedOf(t, message)), head: null, line: below || !isLast ? 'below' : '', marked }} {...heard} />
  )
  return (
    <Stack gap={2}>
      {early.map((some, at) => drawn(some, late.length === 0 && at === early.length - 1))}
      {left > 0 ? <Row><Button variant="text" onPress={() => setAsked(asked + AT_ONCE)}>{fill(t('talk.further'), { count: left })}</Button></Row> : null}
      {late.length > 0 ? drawn(late, true) : null}
    </Stack>
  )
}
