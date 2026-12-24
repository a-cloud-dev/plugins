import { Button, Callout, Row, Section, Stack, Tabs, Text, useNarrow, useRemember, useState } from '@a-cloud/ui'
import { Key } from './key.tsx'
import { useAct } from './act.ts'
import { patch } from './generated.ts'
import { Stream, type Shown } from './issue-comments.tsx'
import { Links, Subtasks } from './issue-extras.tsx'
import { Files } from './issue-files.tsx'
import { Fields, PersonChoice, StatusChoice } from './issue-fields.tsx'
import { Head } from './issue-head.tsx'
import { IssueKeys } from './issue-keys.tsx'
import { Worklog } from './issue-worklog.tsx'
import type { Child } from './create-issue.tsx'
import { useText } from './model.ts'
import { useOffers } from './offers.ts'
import { Rich } from './rich.tsx'
import type { Doc, PanelData, ProjectView } from './types.ts'

export type IssueProps = { data: PanelData; projects: ProjectView[]; back: string; closed: string; onSubtask: (child: Child) => void; full?: boolean; packed?: boolean }

export type Part = 'files' | 'links' | 'worklog'

export type PartProps = IssueProps & { adding: boolean; onAdding: (open: boolean) => void }

function Add({ data, onSubtask, onAdd }: IssueProps & { onAdd: (part: Part) => void }) {
  const t = useText()
  const { detail, config } = data
  const level = (config.types.find((type) => type.id === detail.issue.typeId)?.level ?? 1) + 1
  const items = [
    { id: 'files', label: t('prj.add.file') },
    ...(config.types.some((type) => type.level === level) ? [{ id: 'subtask', label: t('prj.add.subtask') }] : []),
    { id: 'links', label: t('prj.add.link') },
    { id: 'worklog', label: t('prj.add.time') },
  ]
  const choose = (id: string) => (id === 'subtask' ? onSubtask({ parent: detail.issue.id, childLevel: level }) : onAdd(id as Part))
  useOffers('add', detail.mayEdit ? items.map(({ id, label }) => ({ id, label: `${detail.issue.key}: ${label}`, run: () => choose(id) })) : [])
  if (!detail.mayEdit) return null
  return (
    <Row gap={2} wrap>
      {items.map(({ id, label }) => <Button key={id} variant="outlined" onPress={() => choose(id)}>{label}</Button>)}
    </Row>
  )
}

function Description({ data, back }: IssueProps) {
  const t = useText()
  const { act, error } = useAct()
  const { detail, project } = data
  const save = (description: Doc | null) => void act('patch', patch(`/issues/${detail.issue.id}`), { patch: { description }, back })
  if (detail.description === null && !detail.mayEdit) return null
  return (
    <Stack gap={1}>
      <Text tone="muted">{t('prj.description')}</Text>
      {error === '' ? null : <Callout tone="danger">{error}</Callout>}
      <Rich label={t('prj.description')} placeholder={t('prj.description.empty')} value={detail.description} projectKey={project.key} onSave={detail.mayEdit ? save : undefined} />
    </Stack>
  )
}

function Details(props: IssueProps) {
  const t = useText()
  const isNarrow = useNarrow()
  const [open, setOpen] = useRemember(!isNarrow, 'details-open')
  return (
    <Section title={t('prj.details')} actions={[{ id: 'fold', label: t(open ? 'prj.details.hide' : 'prj.details.show') }]} onAction={() => setOpen(!open)}>
      {open ? <Fields {...props} /> : null}
    </Section>
  )
}

export function Issue(props: IssueProps) {
  const t = useText()
  const isNarrow = useNarrow()
  const isBeside = props.full === true && !isNarrow
  const [tab, setTab] = useRemember('comments', 'activity')
  const [oldest, setOldest] = useRemember(false, 'oldest-first')
  const [writing, setWriting] = useState(false)
  const [part, setPart] = useState<Part | null>(null)
  const { detail } = props.data
  const write = () => {
    if (tab === 'history') setTab('comments')
    setWriting(true)
    setTimeout(() => setWriting(false), 500)
  }
  const opened = (name: Part) => ({ adding: part === name, onAdding: (open: boolean) => setPart(open ? name : null) })
  const body = (
    <Stack gap={4}>
      <Row gap={2} wrap>
        <StatusChoice data={props.data} back={props.back} />
        {isBeside ? null : <PersonChoice data={props.data} back={props.back} />}
      </Row>
      <Add {...props} onAdd={setPart} />
      <Description {...props} />
      {isBeside ? null : <Details {...props} />}
      <Subtasks {...props} />
      <Links {...props} {...opened('links')} />
      <Files {...props} {...opened('files')} />
      <Worklog {...props} {...opened('worklog')} />
      <Row gap={2} align="between">
      <Tabs
        label={t('prj.activity')}
        active={tab}
        onChange={(id) => setTab(id)}
        items={[{ id: 'all', label: t('prj.activity.all') }, { id: 'comments', label: `${t('prj.comments')} (${detail.comments.length})` }, { id: 'history', label: t('prj.activity.history') }]}
      />
        <Button variant="text" onPress={() => setOldest(!oldest)}>{t(oldest ? 'prj.activity.oldest' : 'prj.activity.newest')}</Button>
      </Row>
      <Stream shown={tab as Shown} oldest={oldest} writing={writing} {...props} />
    </Stack>
  )
  return (
    <Stack gap={3}>
      <Head {...props} />
      <Key keys="m" label={t('prj.comment.add')} onPress={write} />
      <IssueKeys onWrite={write} data={props.data} back={props.back} full={props.full} />
      {isBeside ? (
        <Stack gap={6} aside>
          {body}
          <Fields {...props} />
        </Stack>
      ) : (
        body
      )}
    </Stack>
  )
}
