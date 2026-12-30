import { Button, Chart, List, ListItem, Row, Section, Stack, Text, useFormat, useLocale, useState, useT } from '@a-cloud/ui'
import { useWords } from '../shared/said.ts'
import type { Kind } from '../shared/types.ts'

export type Summed = { id: string; kind: Kind; title: string; answered: number; average: number | null; bars: { label: string; count: number }[]; lanes: { label: string; counts: number[] }[]; words: { label: string; count: number }[] }

const MOST_LANES = 8
const FIRST_WORDS = 5
const RING = new Set<Kind>(['one', 'drop'])

function Picture({ asked }: { asked: Summed }) {
  const t = useT()
  const { fill, many } = useFormat()
  const wordsOf = useWords()
  const { bars, lanes, kind, title, words, average } = asked
  const [isOpen, setOpen] = useState(false)
  const shown = isOpen ? words : words.slice(0, FIRST_WORDS)
  const labels = bars.map(({ label }) => label || t('ask.other'))
  const series = lanes.length > 0 ? lanes.slice(0, MOST_LANES).map(({ label, counts }, at) => ({ id: String(at), label, values: counts })) : [{ id: 'count', label: t('tab.answers'), values: bars.map(({ count }) => count) }]
  return (
    <Stack gap={3}>
      {average === null ? null : <Text>{fill('results.average', { n: new Intl.NumberFormat(useLocale(), { maximumFractionDigits: 2 }).format(average) })}</Text>}
      {bars.length === 0 ? null : <Chart label={title || t('ask.untitled')} kind={RING.has(kind) && bars.length <= 6 ? 'ring' : 'bar'} x={{ kind: 'words', label: t('options'), values: labels }} series={series} />}
      {words.length === 0 ? null : <List label={t('results.words')}>{shown.map(({ label, count }) => <ListItem key={label} title={wordsOf(kind, label)} wrap {...(count > 1 ? { meta: many('results.times', count) } : {})} />)}</List>}
      {shown.length === words.length ? null : <Row><Button variant="text" onPress={() => setOpen(true)}>{t('results.more')}</Button></Row>}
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
