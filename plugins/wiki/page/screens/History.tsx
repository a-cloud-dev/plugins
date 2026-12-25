import { AppHeader, Button, Callout, Diff, Empty, List, ListItem, Row, Section, Spacer, Select, Stack, Text, useState, useT, useVisit, type Doc } from '@a-cloud/ui'
import { changes } from '../shared/changes.ts'
import { Reader } from '../page/Reader.tsx'
import { useAct } from '../shared/act.ts'
import { Confirm } from '../shared/Confirm.tsx'
import { fill, moment, when } from '../shared/format.ts'
import { Frame } from '../shared/Frame.tsx'
import { reaches, type DiffLine, type LookChange, type FrameData, type Picture, type Role, type Version } from '../shared/types.ts'

export type HistoryData = {
  frame: FrameData
  id: number
  title: string
  role: Role
  current: number
  versions: Version[]
  discarded: string | null
  shown: { number: number; title: string; doc: Doc; images: Picture[] } | null
  compared: { from: number; to: number; lines: DiffLine[] } | null
}

function Looks({ looks }: { looks: LookChange[] }) {
  const t = useT()
  if (looks.length === 0) return null
  const told = looks.map((look) => `${t(`history.look.${look.change}`)}: ${t(`history.what.${look.what}`)}${look.text === '' ? '' : ` ${fill(t('history.quoted'), { text: look.text })}`}`)
  return (
    <Text size="small" tone="muted">
      {told.join(' · ')}
    </Text>
  )
}

function Compared({ compared }: { compared: NonNullable<HistoryData['compared']> }) {
  const t = useT()
  const title = fill(t('history.compared'), { from: compared.from, to: compared.to })
  return (
    <Section title={title}>
      {compared.lines.length === 0 ? <Empty title={t('history.same')} /> : null}
      <Stack gap={2}>
        {changes(compared.lines).map((line, at) => {
          if (line.kind === 'changed')
            return (
              <Stack key={at} gap={1}>
                <Diff label={t('history.changed')} before={line.before} after={line.after} />
                <Looks looks={line.looks} />
              </Stack>
            )
          if (line.looks.length > 0)
            return (
              <Stack key={at} gap={1}>
                {line.after === '' ? null : <Text>{line.after}</Text>}
                <Looks looks={line.looks} />
              </Stack>
            )
          return (
            <Text key={at} size="small" tone="muted">
              {line.kind === 'skipped' ? fill(t('history.skipped'), { count: line.after }) : line.after}
            </Text>
          )
        })}
      </Stack>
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

const before = (versions: Version[], number: number): number | undefined => versions.find((one) => one.number < number)?.number

type VersionsProps = { id: number; role: Role; current: number; versions: Version[]; shown?: number; at: number | null; question: ReturnType<typeof Confirm> | undefined; onChoose: (number: number, action: string) => void }

function Versions({ id, role, current, versions, shown, at, question, onChoose }: VersionsProps) {
  const t = useT()
  const describe = (one: Version) => [moment(t, one.created_at), one.imported ? [t('history.imported'), one.origin, one.origin === null ? '' : one.summary].filter(Boolean).join(' · ') : one.restored === null ? one.summary : fill(t('history.restored'), { number: one.restored })].filter(Boolean).join(' · ')
  return (
    <Section title={t('history.versions')}>
      <List>
        {versions.map((one) => (
        <ListItem
          key={one.number}
          title={fill(t('history.version'), { number: one.number })}
          description={describe(one)}
          to={`/pages/${id}/history?show=${one.number}`}
          selected={shown === one.number}
          leading={(one.origin === null ? [one.author, ...one.with] : one.origin === '' ? [] : [{ name: one.origin }]).slice(0, 3).map(({ name }) => ({ kind: 'avatar' as const, name }))}
          trailing={one.number === current ? [{ kind: 'chip', label: t('history.current'), signal: 'green' }] : undefined}
          actions={[
            ...(before(versions, one.number) !== undefined ? [{ id: 'compare', icon: 'eye' as const, label: t('history.compare') }] : []),
            ...(one.number !== current && reaches(role, 'edit') ? [{ id: 'restore', icon: 'clock' as const, label: t('history.restore') }] : []),
            ...(one.number !== current && role === 'admin' ? [{ id: 'delete', icon: 'trash' as const, label: t('history.delete') }] : []),
          ]}
          onAction={(action) => onChoose(one.number, action)}
          below={at === one.number ? question : undefined}
        />
        ))}
      </List>
    </Section>
  )
}

export function History({ frame, id, title, role, current, versions, discarded, shown, compared }: HistoryData) {
  const t = useT()
  const act = useAct()
  const visit = useVisit()
  const [asked, setAsked] = useState<{ number: number; what: 'restore' | 'delete' } | null>(null)
  const go = (query: string) => void visit('get', `/pages/${id}/history?${query}`)
  const options = versions.map((one) => ({ value: String(one.number), label: fill(t('history.version'), { number: one.number }) }))
  const from = String(compared?.from ?? before(versions, current) ?? current)
  const to = String(compared?.to ?? current)
  const choose = (number: number, action: string) => {
    if (action === 'compare') go(`from=${before(versions, number) ?? number}&to=${number}`)
    else setAsked({ number, what: action === 'delete' ? 'delete' : 'restore' })
  }
  const agree = async ({ number, what }: NonNullable<typeof asked>) => {
    const path = `/pages/${id}/versions/${number}`
    if (what === 'restore') await act.run('post', `${path}/restore`)
    else if (await act.run('delete', path)) setAsked(null)
  }
  const question = asked ? <Confirm question={fill(t(`history.${asked.what}.sure`), { number: asked.number })} action={t(`history.${asked.what}`)} busy={act.busy} harmless={asked.what === 'restore'} onConfirm={() => void agree(asked)} onCancel={() => setAsked(null)} /> : undefined
  return (
    <Frame title={fill(t('history.title'), { title })} frame={frame} at="page" act={act}>
      <AppHeader title={fill(t('history.title'), { title })}>
        <Spacer />
        <Button onPress={() => void visit('get', `/pages/${id}`)}>{t('history.back')}</Button>
      </AppHeader>
      {discarded === null || !reaches(role, 'edit') ? null : (
        <Callout tone="info" title={fill(t('draft.discarded'), { when: when(t, discarded) })}>
          <Button disabled={act.busy} onPress={() => void act.run('post', `/pages/${id}/draft/back`)}>
            {t('draft.back')}
          </Button>
        </Callout>
      )}
      {versions.length === 0 ? <Empty icon="clock" title={t('history.empty')} /> : null}
      {versions.length > 1 ? (
        <Row gap={2} wrap>
          <Text tone="muted">{t('history.to')}</Text>
          <Select label={t('history.from')} compact value={from} options={options} onChange={(value) => go(`from=${value}&to=${to}`)} />
          <Text tone="muted">{t('history.against')}</Text>
          <Select label={t('history.with')} compact value={to} options={options} onChange={(value) => go(`from=${from}&to=${value}`)} />
        </Row>
      ) : null}
      <Stack gap={4} aside={compared !== null || shown !== null}>
        {compared ? <Compared compared={compared} /> : null}
        {shown ? <Shown shown={shown} /> : null}
        <Versions id={id} role={role} current={current} versions={versions} shown={shown?.number} at={asked?.number ?? null} question={question} onChoose={choose} />
      </Stack>
    </Frame>
  )
}
