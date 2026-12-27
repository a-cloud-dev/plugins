import { Button, Row, Text, useState, useT } from '@a-cloud/ui'
import { fill } from '../shared/format.ts'

const AT_ONCE = 50

export function usePart(total: number) {
  const [from, setFrom] = useState(0)
  const [known, setKnown] = useState(total)
  const start = Math.min(from, Math.max(0, Math.ceil(total / AT_ONCE) - 1) * AT_ONCE)
  if (total !== known) {
    setKnown(total)
    if (total > known) setFrom(Math.floor((total - 1) / AT_ONCE) * AT_ONCE)
  }
  return { start, holds: (at: number) => at >= start && at < start + AT_ONCE, go: (way: number) => setFrom(start + way * AT_ONCE) }
}

export function useBorn(total: number, isNew: boolean) {
  const [born, setBorn] = useState(isNew ? 0 : -1)
  return { isBorn: (at: number) => at === born, bear: () => setBorn(total) }
}

type Props = { label: string; total: number; part: ReturnType<typeof usePart> }

export function PartRow({ label, total, part }: Props) {
  const t = useT()
  if (total <= AT_ONCE) return null
  const { start, go } = part
  const end = Math.min(start + AT_ONCE, total)
  return (
    <Row gap={2} wrap>
      <Text tone="muted">{fill(t('part'), { label, from: start + 1, to: end, n: total })}</Text>
      <Button variant="text" disabled={start === 0} onPress={() => go(-1)}>
        {t('previous')}
      </Button>
      <Button variant="text" disabled={end === total} onPress={() => go(1)}>
        {t('next')}
      </Button>
    </Row>
  )
}
