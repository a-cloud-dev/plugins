import { Button, Callout, Menu, Row, Section, Stack, Tabs, Text, TitleField, useRemember, useState } from '@a-cloud/ui'
import { useAct } from './act.ts'
import { patch } from './generated.ts'
import { Stream, type Shown } from './issue-comments.tsx'
import { Files, Links, Subtasks } from './issue-extras.tsx'
import { Fields, PersonChoice, StatusChoice } from './issue-fields.tsx'
import { Head } from './issue-head.tsx'
import { IssueKeys } from './issue-keys.tsx'
import { Worklog } from './issue-worklog.tsx'
import type { Child } from './create-issue.tsx'
import { useText } from './model.ts'
import { Rich } from './rich.tsx'
import { isPhone } from './screen.ts'
import type { Doc, PanelData, ProjectView } from './types.ts'

export type IssueProps = { data: PanelData; projects: ProjectView[]; back: string; closed: string; onSubtask: (child: Child) => void; full?: boolean }

export type Part = 'files' | 'links' | 'worklog'

export type PartProps = IssueProps & { adding: boolean; onAdding: (open: boolean) => void }

function Title({ data, back }: IssueProps) {
  const t = useText()
  const { act, error } = useAct()
  const { issue, mayEdit } = data.detail
  const save = (summary: string) => {
    if (summary.trim() !== '') void act('patch', patch(`/issues/${issue.id}`), { patch: { summary }, back })
  }
  return (
    <Stack gap={1}>
      <TitleField label={t('prj.field.summary')} value={issue.summary} readOnly={!mayEdit} onCommit={save} />
      {error === '' ? null : <Callout tone="danger">{error}</Callout>}
    </Stack>
  )
}

function Add({ data, onSubtask, onAdd }: IssueProps & { onAdd: (part: Part) => void }) {
  const t = useText()
  const { detail, config } = data
  const level = (config.types.find((type) => type.id === detail.issue.typeId)?.level ?? 1) + 1
  if (!detail.mayEdit) return null
  const items = [
    { id: 'files', label: t('prj.attachment.add'), icon: 'paperclip' as const },
    ...(config.types.some((type) => type.level === level) ? [{ id: 'subtask', label: t('prj.subtask.add'), icon: 'subtask' as const }] : []),
    { id: 'links', label: t('prj.link.add'), icon: 'link' as const },
    { id: 'worklog', label: t('prj.worklog.add'), icon: 'clock' as const },
  ]
  const choose = (id: string) => (id === 'subtask' ? onSubtask({ parent: detail.issue.id, childLevel: level }) : onAdd(id as Part))
  return <Menu label={t('prj.add.more')} items={items} onChoose={choose} />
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
  const [open, setOpen] = useRemember(!isPhone(), 'details-open')
  return (
    <Section title={t('prj.details')} actions={[{ id: 'fold', label: t(open ? 'prj.details.hide' : 'prj.details.show') }]} onAction={() => setOpen(!open)}>
      {open ? <Fields {...props} /> : null}
    </Section>
  )
}

export function Issue(props: IssueProps) {
  const t = useText()
  const [tab, setTab] = useRemember('all', 'activity')
  const [oldest, setOldest] = useRemember(false, 'oldest-first')
  const [part, setPart] = useState<Part | null>(null)
  const { detail } = props.data
  const opened = (name: Part) => ({ adding: part === name, onAdding: (open: boolean) => setPart(open ? name : null) })
  const body = (
    <Stack gap={4}>
      <Title {...props} />
      <Row gap={2} wrap>
        <StatusChoice data={props.data} back={props.back} />
        {props.full ? null : <PersonChoice data={props.data} back={props.back} />}
        <Add {...props} onAdd={setPart} />
      </Row>
      <Description {...props} />
      {props.full ? null : <Details {...props} />}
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
      <Stream shown={tab as Shown} oldest={oldest} {...props} />
    </Stack>
  )
  return (
    <Stack gap={3}>
      <Head {...props} />
      <IssueKeys data={props.data} back={props.back} full={props.full} />
      {props.full ? (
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
