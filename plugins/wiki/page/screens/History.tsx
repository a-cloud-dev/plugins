import { AppHeader, Button, Callout, Dialog, Empty, List, ListItem, Row, Section, Select, Spacer, Stack, Switch, Text, useFormat, useNarrow, useState, useT, useVisit, type Doc } from '@a-cloud/ui'
import { Compared } from '../page/Compared.tsx'
import { Reader } from '../page/Reader.tsx'
import { useAct } from '../shared/act.ts'
import { Frame } from '../shared/Frame.tsx'
import { reaches, type DiffLine, type FrameData, type Picture, type Role, type Version } from '../shared/types.ts'
import { before, toVersion } from '../shared/versions.ts'

export type HistoryData = {
  frame: FrameData
  id: number
  title: string
  role: Role
  current: number
  versions: Version[]
  discarded: string | null
  chosen: boolean
  shown: { number: number; title: string; doc: Doc; images: Picture[] } | null
  compared: { from: number; to: number; lines: DiffLine[] } | null
}

function Opened({ data, opened, heading }: { data: HistoryData; opened: number; heading: string }) {
  const t = useT()
  const { fill, when } = useFormat()
  const visit = useVisit()
  const { id, versions, shown, compared } = data
  const older = versions.filter((one) => one.number < opened).map((one) => ({ value: String(one.number), label: `${t('history.since')} ${fill('history.version', { number: one.number })} · ${when(one.created_at, 'datetime')}` }))
  return (
    <Section title={heading}>
      <Stack gap={3}>
        {older.length === 0 ? null : (
          <Row gap={2} wrap>
            <Switch label={t('history.changes')} checked={compared !== null} onChange={(on) => void visit('get', toVersion(id, versions, opened, on))} />
            {compared && older.length > 1 ? <Select label={t('history.since')} compact value={String(compared.from)} options={older} onChange={(from) => void visit('get', `/pages/${id}/history?from=${from}&to=${opened}`)} /> : null}
          </Row>
        )}
        {compared ? <Compared lines={compared.lines} /> : null}
        {shown ? <Text size="large">{shown.title}</Text> : null}
        {shown ? <Reader label={shown.title} doc={shown.doc} images={shown.images} /> : null}
      </Stack>
    </Section>
  )
}

function Versions({ data, opened, onDelete }: { data: HistoryData; opened: number | undefined; onDelete: (number: number) => void }) {
  const t = useT()
  const { fill, when } = useFormat()
  const { id, versions, current, role, compared } = data
  const note = (one: Version) => {
    if (one.imported) return [t('history.imported'), one.origin, one.origin === null ? '' : one.summary]
    return [one.restored === null ? one.summary : fill('history.restored', { number: one.restored })]
  }
  const people = (one: Version) => (one.origin === null ? [one.author, ...one.with].map((person) => person.name) : [one.origin].filter(Boolean))
  return (
    <Section title={t('history.versions')}>
      <List label={t('history.versions')}>
        {versions.map((one) => (
          <ListItem
            key={one.number}
            title={when(one.created_at, 'datetime')}
            description={[fill('history.version', { number: one.number }), one.origin === null ? people(one).join(', ') : '', ...note(one)].filter(Boolean).join(' · ')}
            to={toVersion(id, versions, one.number, compared !== null)}
            selected={opened === one.number}
            leading={people(one)
              .slice(0, 3)
              .map((name) => ({ kind: 'avatar' as const, name }))}
            trailing={one.number === current ? [{ kind: 'chip', label: t('history.current'), signal: 'green' }] : undefined}
            actions={one.number !== current && role === 'admin' ? [{ id: 'delete', icon: 'trash', label: t('history.delete'), danger: true }] : undefined}
            onAction={() => onDelete(one.number)}
          />
        ))}
      </List>
    </Section>
  )
}

export function History(data: HistoryData) {
  const { frame, id, title, role, current, versions, discarded, chosen, shown, compared } = data
  const t = useT()
  const { fill, when } = useFormat()
  const act = useAct()
  const visit = useVisit()
  const isNarrow = useNarrow()
  const [leaving, setLeaving] = useState<number | null>(null)
  const mayWrite = reaches(role, 'edit')
  const opened = compared?.to ?? shown?.number
  const isAlone = isNarrow && chosen
  const heading = fill('history.title', { title })
  const toList = () => void visit('get', `/pages/${id}/history`)
  const toPage = () => void visit('get', `/pages/${id}`)
  const bring = (number: number, expected: number) => act.run('post', `/pages/${id}/versions/${number}/restore`, { expected })
  const restore = async (number: number) => {
    if (await bring(number, current)) act.offer(fill('history.back.done', { number }), () => bring(current, current + 1))
  }
  const remove = async (number: number) => {
    setLeaving(null)
    await act.run('delete', `/pages/${id}/versions/${number}`)
  }
  return (
    <Frame title={heading} frame={frame} at="page" act={act}>
      <AppHeader title={heading} back={isAlone ? t('history.versions') : t('page')} onBack={isAlone ? toList : toPage}>
        <Spacer />
        {isNarrow ? null : <Button onPress={toPage}>{t('history.back')}</Button>}
        {opened === undefined || opened === current || !mayWrite || (isNarrow && !chosen) ? null : (
          <Button variant="filled" disabled={act.busy} onPress={() => void restore(opened)}>
            {t(isNarrow ? 'history.restore.short' : 'history.restore')}
          </Button>
        )}
      </AppHeader>
      {leaving === null ? null : (
        <Dialog title={t('history.delete')} description={fill('history.delete.sure', { number: leaving })} open confirm={{ label: t('history.delete'), danger: true, disabled: act.busy }} onConfirm={() => void remove(leaving)} onClose={() => setLeaving(null)} />
      )}
      {discarded === null || !mayWrite ? null : (
        <Callout tone="info" title={fill('draft.discarded', { when: when(discarded) })}>
          <Button disabled={act.busy} onPress={() => void act.run('post', `/pages/${id}/draft/back`)}>
            {t('draft.back')}
          </Button>
        </Callout>
      )}
      {versions.length === 0 ? (
        <Empty icon="clock" title={t('history.empty')} />
      ) : (
        <Stack gap={4} aside={!isNarrow && opened !== undefined}>
          {opened === undefined || (isNarrow && !chosen) ? null : <Opened data={data} opened={opened} heading={fill('history.version', { number: opened })} />}
          {isAlone ? null : <Versions data={data} opened={isNarrow && !chosen ? undefined : opened} onDelete={setLeaving} />}
        </Stack>
      )}
    </Frame>
  )
}
