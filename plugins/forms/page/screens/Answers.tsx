import { Button, Dialog, Empty, FileLink, List, ListItem, Properties, Property, Row, Select, Stack, Text, useAct, useFormat, useState, useT, useVisit } from '@a-cloud/ui'
import { get, remove } from '../generated.ts'
import { KeptNote, LinkedTable, SaveMenu, Telling, useKeeping, type Linked } from '../results/Keeping.tsx'
import { Summary, type Summed } from '../results/Summary.tsx'
import { OTHER } from '../ask/value.ts'
import { FormHeader } from '../shared/FormHeader.tsx'
import { Frame } from '../shared/Frame.tsx'
import { hasOptions, type FrameData, type Item } from '../shared/types.ts'

type Said = { item: string; title: string; words: string; files: [string, string][] }
type AnswerRow = { code: string; name: string | null; sent_at: string | null; said: Said[] }
export type AnswersData = { frame: FrameData; part: string; names: boolean; total: number; from: number; item: string; is: string; items: Item[]; linked: Linked | null; tell: string; summary: Summed[]; rows: AnswerRow[] }

const AT_ONCE = 50

const picksOf = ({ kind, options, low, high, other }: Item, otherWords: string) => {
  if (kind === 'scale' || kind === 'stars') {
    const first = kind === 'stars' ? 1 : low
    return Array.from({ length: high - first + 1 }, (_, at) => ({ value: String(first + at), label: String(first + at) }))
  }
  return [...options.map(({ id, text }) => ({ value: id, label: text })), ...(other ? [{ value: OTHER, label: otherWords }] : [])]
}

export function Answers({ frame, part, names, total, from, item, is, items, linked, tell, summary, rows }: AnswersData) {
  const t = useT()
  const { many, when, fill } = useFormat()
  const act = useAct()
  const visit = useVisit()
  const [open, setOpen] = useState<string | null>(null)
  const [doomed, setDoomed] = useState<string | null>(null)
  const path = get(`/forms/${frame.id}/answers`)
  const isList = part === 'list'
  const show = (next: string, start = 0, filter = { item, is }) => void visit('get', path, { part: next, from: start, ...filter })
  const keeping = useKeeping(frame.id, act, linked)
  const sorts = items.filter(({ kind }) => hasOptions(kind) || kind === 'scale' || kind === 'stars')
  const sorted = sorts.find(({ id }) => id === item)
  const picks = sorted ? picksOf(sorted, t('ask.other')) : []
  const isPicked = sorted !== undefined && is !== ''
  const titleOf = ({ name, code }: AnswerRow) => (names ? name || t('people.gone') : fill('results.nameless', { code: code.slice(0, 4) }))
  const take = async (code: string) => {
    setDoomed(null)
    await act.run('delete', remove(`/forms/${frame.id}/answers/${code}`))
  }
  const said = rows.find(({ code }) => code === open)
  return (
    <Frame title={frame.title || t('form.untitled')} at="form" act={act}>
      <FormHeader frame={frame} tab="answers" />
      {total === 0 && !isPicked ? (
        <Empty title={t('results.empty')} body={t(frame.state === 'open' ? 'results.empty.open' : 'results.empty.draft')}>
          {frame.edit ? <Button variant="outlined" to={`/forms/${frame.id}/settings`}>{t('tab.settings')}</Button> : null}
        </Empty>
      ) : (
        <Stack gap={6}>
          <Row gap={3} wrap>
            <Text size="large">{many('results.count', total)}</Text>
            <Select label={t('tab.answers')} value={isList ? 'list' : ''} options={[{ value: '', label: t('results.summary') }, { value: 'list', label: t('results.list') }]} onChange={(next) => show(next)} />
            <SaveMenu form={frame.id} keeping={keeping} hasFiles={items.some(({ kind }) => kind === 'file')} isLinked={linked !== null} />
          </Row>
          <KeptNote keeping={keeping} />
          {linked === null ? null : <LinkedTable form={frame.id} linked={linked} act={act} />}
          {sorts.length === 0 ? null : (
            <Row gap={3} wrap>
              <Select label={t('filter')} value={sorted?.id ?? ''} options={[{ value: '', label: t('filter.all') }, ...sorts.map(({ id, title }) => ({ value: id, label: title || t('ask.untitled') }))]} onChange={(next) => show(part, 0, { item: next, is: '' })} />
              {sorted ? <Select label={t('filter.is')} value={is} options={[{ value: '', label: t('filter.any') }, ...picks]} onChange={(next) => show(part, 0, { item, is: next })} /> : null}
            </Row>
          )}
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
          <Telling form={frame.id} names={names} tell={tell} act={act} />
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
