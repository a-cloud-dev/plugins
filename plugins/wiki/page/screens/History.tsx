import { AppHeader, Button, Empty, List, ListItem, RichText, Row, Section, Select, Stack, Text, useState, useT, useVisit, type Doc, type Mark } from '@a-cloud/ui'
import { Image } from '@a-cloud/ui'
import { Crumbs } from '../page/Header.tsx'
import { useAct } from '../shared/act.ts'
import { Confirm } from '../shared/Confirm.tsx'
import { parts } from '../shared/doc.ts'
import { fill, moment } from '../shared/format.ts'
import { Frame } from '../shared/Frame.tsx'
import { reaches, type DiffLine, type FrameData, type Picture, type Role, type Version } from '../shared/types.ts'

export type HistoryData = {
  frame: FrameData
  id: number
  title: string
  role: Role
  current: number
  versions: Version[]
  shown: { number: number; title: string; doc: Doc; images: Picture[] } | null
  compared: { from: number; to: number; lines: DiffLine[] } | null
}

const SIGNS: Record<DiffLine['kind'], Mark> = {
  same: { kind: 'text', text: '\u2003', tone: 'subtle' },
  added: { kind: 'tag', label: '+', signal: 'green' },
  removed: { kind: 'tag', label: '−', signal: 'red' },
}

function Compared({ compared }: { compared: NonNullable<HistoryData['compared']> }) {
  const t = useT()
  const changed = compared.lines.some((line) => line.kind !== 'same')
  return (
    <Section title={fill(t('history.compared'), { from: compared.from, to: compared.to })}>
      {changed ? (
        <List>
          {compared.lines.map((line, at) => (
            <ListItem key={at} title={line.text.slice(0, 500) || ' '} leading={[SIGNS[line.kind]]} struck={line.kind === 'removed'} />
          ))}
        </List>
      ) : (
        <Empty title={t('history.same')} />
      )}
    </Section>
  )
}

function Shown({ shown }: { shown: NonNullable<HistoryData['shown']> }) {
  const t = useT()
  return (
    <Section title={fill(t('history.version'), { number: shown.number })}>
      <Text size="large">{shown.title}</Text>
      {parts(shown.doc, shown.images).map((part, at) => {
        if (part.kind === 'picture') return <Image key={at} file={part.file} alt={part.alt || t('page.picture')} />
        if (part.kind === 'children') return <Text key={at} tone="muted">{t('children')}</Text>
        return <RichText key={at} label={shown.title} value={part.doc} readOnly />
      })}
    </Section>
  )
}

export function History({ frame, id, title, role, current, versions, shown, compared }: HistoryData) {
  const t = useT()
  const act = useAct()
  const visit = useVisit()
  const [restoring, setRestoring] = useState<number | null>(null)
  const go = (query: string) => void visit('get', `/pages/${id}/history?${query}`)
  const options = versions.map((one) => ({ value: String(one.number), label: fill(t('history.version'), { number: one.number }) }))
  const from = String(compared?.from ?? Math.max(current - 1, 1))
  const to = String(compared?.to ?? current)
  const choose = (number: number, action: string) => {
    if (action === 'compare') go(`from=${number - 1}&to=${number}`)
    else setRestoring(number)
  }
  const describe = (one: Version) => (one.restored === null ? one.summary : fill(t('history.restored'), { number: one.restored }))
  return (
    <Frame title={fill(t('history.title'), { title })} frame={frame} at="page" act={act}>
      <AppHeader title={fill(t('history.title'), { title })}>
        <Button onPress={() => void visit('get', `/pages/${id}`)}>{t('history.back')}</Button>
      </AppHeader>
      <Crumbs crumbs={frame.crumbs} />
      {versions.length === 0 ? <Empty icon="clock" title={t('history.empty')} /> : null}
      {versions.length > 1 ? (
        <Row gap={2} wrap>
          <Text tone="muted">{t('history.to')}</Text>
          <Select label={t('history.from')} compact value={from} options={options} onChange={(value) => go(`from=${value}&to=${to}`)} />
          <Text tone="muted">{t('history.against')}</Text>
          <Select label={t('history.with')} compact value={to} options={options} onChange={(value) => go(`from=${from}&to=${value}`)} />
        </Row>
      ) : null}
      {restoring === null ? null : (
        <Confirm question={fill(t('history.restore.sure'), { number: restoring })} action={t('history.restore')} busy={act.busy} onConfirm={() => void act.run('post', `/pages/${id}/versions/${restoring}/restore`)} onCancel={() => setRestoring(null)} />
      )}
      {compared ? <Compared compared={compared} /> : null}
      {shown ? <Shown shown={shown} /> : null}
      <Stack gap={2}>
        <List label={t('history.versions')}>
          {versions.map((one) => (
            <ListItem
              key={one.number}
              title={fill(t('history.version'), { number: one.number })}
              description={describe(one) || undefined}
              meta={moment(t, one.created_at)}
              to={`/pages/${id}/history?show=${one.number}`}
              selected={shown?.number === one.number}
              leading={[{ kind: 'avatar', name: one.author.name }]}
              trailing={one.number === current ? [{ kind: 'chip', label: t('history.current'), signal: 'green' }] : undefined}
              actions={[
                ...(one.number > 1 ? [{ id: 'compare', icon: 'eye' as const, label: t('history.compare') }] : []),
                ...(one.number !== current && reaches(role, 'edit') ? [{ id: 'restore', icon: 'upload' as const, label: t('history.restore') }] : []),
              ]}
              onAction={(action) => choose(one.number, action)}
            />
          ))}
        </List>
      </Stack>
    </Frame>
  )
}
