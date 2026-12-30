import { Button, Checkbox, Row, Section, Stack, Text, useFormat, useT } from '@a-cloud/ui'
import type { Preview } from '../shared/types.ts'

const MOST = 100
const brief = (text: string) => (text.length > MOST ? `${text.slice(0, MOST)}…` : text)

type Props = { doubles: Preview['doubles']; count: number; isBusy: boolean; onJoin: (line: number | null, joined: boolean) => void }

export function Doubles({ doubles, count, isBusy, onJoin }: Props) {
  const t = useT()
  const { fill, many } = useFormat()
  if (count === 0) return null
  const isAll = doubles.every((one) => one.joined)
  const addresses = (one: Preview['doubles'][number]) => [one.address && fill('double.list', { address: brief(one.address) }), one.held && fill('double.chart', { address: brief(one.held) })].filter(Boolean).join(' ')
  return (
    <Section title={many('doubles', count)} hint={t('doubles.hint')}>
      <Stack gap={2}>
        {doubles.map((one) => (
          <Stack key={one.line} gap={1}>
            <Checkbox label={fill(one.title === '' ? 'double.plain' : 'double', { n: one.line, name: brief(one.name), title: brief(one.title) })} checked={one.joined} disabled={isBusy} onChange={(joined) => onJoin(one.line, joined)} />
            {addresses(one) === '' ? null : <Text tone="muted">{addresses(one)}</Text>}
          </Stack>
        ))}
        {count > 1 ? (
          <Row>
            <Button disabled={isBusy} onPress={() => onJoin(null, !isAll)}>
              {t(isAll ? 'doubles.none' : 'doubles.all')}
            </Button>
          </Row>
        ) : null}
        {count > doubles.length ? <Text tone="muted">{many('changes.more', count - doubles.length)}</Text> : null}
      </Stack>
    </Section>
  )
}
