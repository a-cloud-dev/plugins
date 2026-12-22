import { AppHeader, Button, Empty, List, ListItem, RichText, Row, Section, Select, Stack, Text, useState, useT, useVisit, type Doc } from '@a-cloud/ui'
import { Crumbs } from '../page/Header.tsx'
import { changes } from '../shared/changes.ts'
import { Reader } from '../page/Reader.tsx'
import { useAct } from '../shared/act.ts'
import { Confirm } from '../shared/Confirm.tsx'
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

function Compared({ compared }: { compared: NonNullable<HistoryData['compared']> }) {
  const t = useT()
  const title = fill(t('history.compared'), { from: compared.from, to: compared.to })
  return (
    <Section title={title}>
      {compared.lines.length > 0 ? <RichText label={title} value={changes(compared.lines, (count) => fill(t('history.skipped'), { count }))} readOnly /> : <Empty title={t('history.same')} />}
    </Section>
  )
}

function Shown({ shown }: { shown: NonNullable<HistoryData['shown']> }) {
  const t = useT()
  return (
    <Section title={fill(t('history.version'), { number: shown.number })}>
      <Text size="large">{shown.title}</Text>
      <Reader label={shown.title} doc={shown.doc} images={shown.images} />
    </Section>
  )
}

type VersionsProps = { id: number; role: Role; current: number; versions: Version[]; shown?: number; onChoose: (number: number, action: string) => void }

function Versions({ id, role, current, versions, shown, onChoose }: VersionsProps) {
  const t = useT()
  const describe = (one: Version) => [moment(t, one.created_at), one.restored === null ? one.summary : fill(t('history.restored'), { number: one.restored })].filter(Boolean).join(' · ')
  return (
    <Section title={t('history.versions')}>
      <List label={t('history.versions')}>
      {versions.map((one) => (
        <ListItem
          key={one.number}
          title={fill(t('history.version'), { number: one.number })}
          description={describe(one)}
          to={`/pages/${id}/history?show=${one.number}`}
          selected={shown === one.number}
          leading={[{ kind: 'avatar', name: one.author.name }]}
          trailing={one.number === current ? [{ kind: 'chip', label: t('history.current'), signal: 'green' }] : undefined}
          actions={[
            ...(one.number > 1 ? [{ id: 'compare', icon: 'eye' as const, label: t('history.compare') }] : []),
            ...(one.number !== current && reaches(role, 'edit') ? [{ id: 'restore', icon: 'upload' as const, label: t('history.restore') }] : []),
          ]}
          onAction={(action) => onChoose(one.number, action)}
        />
      ))}
      </List>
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
      <Stack gap={4} aside={compared !== null || shown !== null}>
        {compared ? <Compared compared={compared} /> : null}
        {shown ? <Shown shown={shown} /> : null}
        <Versions id={id} role={role} current={current} versions={versions} shown={shown?.number} onChoose={choose} />
      </Stack>
    </Frame>
  )
}
