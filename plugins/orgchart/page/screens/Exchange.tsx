import { Button, Callout, FileField, Form, List, ListItem, Row, Section, Stack, Text, useAct, useForm, useFormat, useT, useVisit } from '@a-cloud/ui'
import { Doubles } from '../parts/Doubles.tsx'
import { useDifferences } from '../parts/Differences.tsx'
import { DeedsTold, useDeeds } from '../shared/deeds.tsx'
import { Frame } from '../shared/Frame.tsx'
import type { Exchange as ExchangeData, ImportLine, Preview, Problem } from '../shared/types.ts'

const COLUMNS = ['name', 'address', 'title', 'department', 'place', 'phone', 'lead', 'second', 'deputy', 'since', 'roles']

function Choose({ chart }: { chart: number }) {
  const t = useT()
  const form = useForm({})
  return (
    <Stack gap={4}>
      <Section title={t('import')} hint={t('import.hint')}>
        <Form label={t('import')} error={form.error} onSubmit={() => form.post(`/c/${chart}/import`)}>
          <FileField label={t('import.file')} accept=".csv,.xlsx" {...form.files} />
          <Row>
            <Button type="submit" variant="filled" disabled={form.processing}>
              {t(form.processing ? 'import.reading' : 'import.look')}
            </Button>
          </Row>
        </Form>
      </Section>
      <Section title={t('import.columns')} hint={t('import.columns.hint')}>
        <List label={t('import.columns')}>
          {COLUMNS.map((column) => (
            <ListItem key={column} title={t(`heads.${column}`)} description={t(`heads.${column}.is`)} wrap />
          ))}
        </List>
      </Section>
    </Stack>
  )
}

function Lines({ title, lines, count }: { title: string; lines: ImportLine[]; count: number }) {
  const { fill, many } = useFormat()
  const differences = useDifferences()
  if (count === 0) return null
  return (
    <Section title={title} open={count <= 20}>
      <List label={title}>
        {lines.map((line) => (
          <ListItem key={line.line} title={line.label} description={line.differences.length === 0 ? line.title : differences(line.differences)} wrap meta={fill('import.line', { n: line.line })} />
        ))}
      </List>
      {count > lines.length ? <Text tone="muted">{many('changes.more', count - lines.length)}</Text> : null}
    </Section>
  )
}

function Problems({ problems, count }: { problems: Problem[]; count: number }) {
  const { fill, many } = useFormat()
  if (count === 0) return null
  return (
    <Section title={many('import.problems', count)}>
      <List label={many('import.problems', count)}>
        {problems.map((one) => (
          <ListItem key={`${one.line} ${one.kind} ${one.value}`} title={fill(`problem.${one.kind}`, { value: one.value })} wrap leading={[{ kind: 'icon', icon: 'warning', label: fill('import.line', { n: one.line }), signal: 'amber' }]} meta={fill('import.line', { n: one.line })} />
        ))}
      </List>
      {count > problems.length ? <Text tone="muted">{many('changes.more', count - problems.length)}</Text> : null}
    </Section>
  )
}

function Look({ chart, preview }: { chart: number; preview: Preview }) {
  const t = useT()
  const { many, count } = useFormat()
  const visit = useVisit()
  const act = useAct()
  const here = `/c/${chart}/import/${preview.id}`
  const deeds = useDeeds(chart, here)
  const total = preview.added_count + preview.changed_count
  const back = async () => {
    if (await act.run('post', `/c/${chart}/undo`, { step: preview.step }, { done: 'undo.done' })) void visit('get', `/c/${chart}/import`)
  }
  if (preview.step !== '')
    return (
      <Callout tone="success" title={many('import.done', preview.taken)}>
        <Row gap={2} wrap>
          <Button variant="filled" onPress={() => void visit('get', `/c/${chart}`)}>
            {t('import.show')}
          </Button>
          <Button onPress={() => void back()}>{t('undo')}</Button>
        </Row>
      </Callout>
    )
  return (
    <Stack gap={4}>
      <Section title={preview.name} hint={many('import.rows', preview.rows)}>
        <Text>{total === 0 ? t('import.same') : [preview.added_count > 0 ? many('import.adds', preview.added_count) : '', preview.changed_count > 0 ? many('import.changes', preview.changed_count) : '', preview.same_count > 0 ? many('import.stays', preview.same_count) : ''].filter(Boolean).join(' · ')}</Text>
        <Text tone="muted">{t('import.keeps')}</Text>
        <Row gap={2} wrap>
          <Button variant="filled" disabled={total === 0 || act.busy} onPress={() => void act.run('post', here)}>
            {act.busy ? t('import.taking') : many('import.take', total, { n: count(total) })}
          </Button>
          <Button onPress={() => void act.run('delete', here)}>{t('import.other')}</Button>
        </Row>
      </Section>
      <Doubles doubles={preview.doubles} count={preview.double_count} isBusy={act.busy} onJoin={(line, joined) => void act.run('put', `${here}/same`, { line, joined })} />
      <Problems problems={preview.problems} count={preview.problem_count} />
      <Lines title={many('import.changes', preview.changed_count)} lines={preview.changed} count={preview.changed_count} />
      <Lines title={many('import.adds', preview.added_count)} lines={preview.added} count={preview.added_count} />
      <DeedsTold deeds={{ ...deeds, act }} />
    </Stack>
  )
}

export function Exchange({ frame, preview }: ExchangeData) {
  return (
    <Frame frame={frame} at="exchange" readable>
      {preview ? <Look key={preview.id} chart={frame.id} preview={preview} /> : <Choose chart={frame.id} />}
    </Frame>
  )
}
