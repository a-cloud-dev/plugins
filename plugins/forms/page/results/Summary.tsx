import { Chart, List, ListItem, Section, Stack, Text, useFormat, useT } from '@a-cloud/ui'
import type { Kind } from '../shared/types.ts'

export type Summed = { id: string; kind: Kind; title: string; answered: number; average: number | null; bars: { label: string; count: number }[]; lanes: { label: string; counts: number[] }[]; words: string[] }

const MOST_LANES = 8
const RING = new Set<Kind>(['one', 'drop'])

function Picture({ asked }: { asked: Summed }) {
  const t = useT()
  const { fill } = useFormat()
  const { bars, lanes, kind, title, words, average } = asked
  const labels = bars.map(({ label }) => label || t('ask.other'))
  const series = lanes.length > 0 ? lanes.slice(0, MOST_LANES).map(({ label, counts }, at) => ({ id: String(at), label, values: counts })) : [{ id: 'count', label: t('tab.answers'), values: bars.map(({ count }) => count) }]
  return (
    <Stack gap={3}>
      {average === null ? null : <Text>{fill('results.average', { n: Math.round(average * 100) / 100 })}</Text>}
      {bars.length === 0 ? null : <Chart label={title || t('ask.untitled')} kind={RING.has(kind) && bars.length <= 6 ? 'ring' : 'bar'} x={{ kind: 'words', label: t('options'), values: labels }} series={series} />}
      {words.length === 0 ? null : <List label={t('results.words')}>{words.map((text, at) => <ListItem key={at} title={text.slice(0, 500)} wrap />)}</List>}
    </Stack>
  )
}

export function Summary({ summary }: { summary: Summed[] }) {
  const t = useT()
  const { many } = useFormat()
  return (
    <>
      {summary.map((asked) => (
        <Section key={asked.id} title={asked.title || t('ask.untitled')} facts={[{ kind: 'text', text: many('results.count', asked.answered), tone: 'muted' }]}>
          {asked.answered === 0 ? <Text tone="muted">{t('results.none')}</Text> : <Picture asked={asked} />}
        </Section>
      ))}
    </>
  )
}
