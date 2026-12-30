import { Button, Chart, Dialog, Empty, FileLink, List, ListItem, Menu, Properties, Property, Row, Section, Select, Stack, Text, useAct, useFormat, useState, useT, useVisit } from '@a-cloud/ui'
import { get, remove } from '../generated.ts'
import { FormHeader } from '../shared/FormHeader.tsx'
import { Frame } from '../shared/Frame.tsx'
import type { FrameData, Kind } from '../shared/types.ts'

type Summed = { id: string; kind: Kind; title: string; answered: number; average: number | null; bars: { label: string; count: number }[]; lanes: { label: string; counts: number[] }[]; words: string[] }
type Said = { item: string; title: string; words: string; files: [string, string][] }
type AnswerRow = { code: string; name: string | null; sent_at: string | null; said: Said[] }
export type AnswersData = { frame: FrameData; part: string; names: boolean; total: number; from: number; summary: Summed[]; rows: AnswerRow[] }

const AT_ONCE = 50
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

function Summary({ summary }: { summary: Summed[] }) {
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

export function Answers({ frame, part, names, total, from, summary, rows }: AnswersData) {
  const t = useT()
  const { many, when, fill } = useFormat()
  const act = useAct()
  const visit = useVisit()
  const [open, setOpen] = useState<string | null>(null)
  const [doomed, setDoomed] = useState<string | null>(null)
  const path = get(`/forms/${frame.id}/answers`)
  const isList = part === 'list'
  const show = (next: string, start = 0) => void visit('get', path, { part: next, from: start })
  const save = (kind: string) => void visit('get', get(`/forms/${frame.id}/export`), { kind }, { download: 'export' })
  const titleOf = ({ name, code }: AnswerRow) => (names ? name || t('people.gone') : fill('results.nameless', { code: code.slice(0, 4) }))
  const take = async (code: string) => {
    setDoomed(null)
    await act.run('delete', remove(`/forms/${frame.id}/answers/${code}`))
  }
  const said = rows.find(({ code }) => code === open)
  return (
    <Frame title={frame.title || t('form.untitled')} at="form" act={act}>
      <FormHeader frame={frame} tab="answers" />
      {total === 0 ? (
        <Empty title={t('results.empty')} body={t(frame.state === 'open' ? 'results.empty.open' : 'results.empty.draft')}>
          {frame.edit ? <Button variant="outlined" to={`/forms/${frame.id}/settings`}>{t('tab.settings')}</Button> : null}
        </Empty>
      ) : (
        <Stack gap={6}>
          <Row gap={3} wrap>
            <Text size="large">{many('results.count', total)}</Text>
            <Select label={t('tab.answers')} value={isList ? 'list' : ''} options={[{ value: '', label: t('results.summary') }, { value: 'list', label: t('results.list') }]} onChange={(next) => show(next)} />
            <Menu label={t('results.save')} items={[{ id: 'xlsx', label: 'Excel' }, { id: 'csv', label: 'CSV' }]} onChoose={save} />
          </Row>
          {isList ? (
            <List label={t('tab.answers')}>
              {rows.map((row) => (
                <ListItem key={row.code} title={titleOf(row)} description={row.said.map(({ words }) => words).filter((words) => words !== '').join(' · ').slice(0, 300)} meta={row.sent_at === null ? undefined : when(row.sent_at)} onPress={() => setOpen(row.code)} actions={frame.edit ? [{ id: 'delete', icon: 'trash', label: t('delete'), danger: true }] : []} onAction={() => setDoomed(row.code)} />
              ))}
            </List>
          ) : <Summary summary={summary} />}
          {isList && total > AT_ONCE ? (
            <Row gap={2}>
              <Button variant="outlined" disabled={from === 0} onPress={() => show('list', Math.max(0, from - AT_ONCE))}>{t('ask.back')}</Button>
              <Button variant="outlined" disabled={from + AT_ONCE >= total} onPress={() => show('list', from + AT_ONCE)}>{t('ask.next')}</Button>
            </Row>
          ) : null}
        </Stack>
      )}
      {said ? (
        <Dialog title={titleOf(said)} open onClose={() => setOpen(null)}>
          <Properties>
            {said.said.map(({ item, title, words, files }) => (
              <Property key={item} label={title || t('ask.untitled')}>
                {files.length === 0 ? words || '—' : <Stack gap={1}>{files.map(([key, name]) => <FileLink key={key} file={key} label={name} name={name} variant="text" />)}</Stack>}
              </Property>
            ))}
          </Properties>
        </Dialog>
      ) : null}
      {doomed === null ? null : (
        <Dialog title={t('results.erase')} open onClose={() => setDoomed(null)}>
          <Stack gap={4}>
            <Text>{t('results.erase.body')}</Text>
            <Row gap={2}>
              <Button variant="filled" onPress={() => void take(doomed)}>{t('form.erase')}</Button>
              <Button variant="outlined" onPress={() => setDoomed(null)}>{t('cancel')}</Button>
            </Row>
          </Stack>
        </Dialog>
      )}
    </Frame>
  )
}
