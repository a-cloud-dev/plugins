import { IconButton, Menu, Row, Stack, Tabs, Text, TextField, useState } from '@a-cloud/ui'
import { useAct } from './act.ts'
import { patch } from './generated.ts'
import { Activity, Comments } from './issue-comments.tsx'
import { Files, Links, Subtasks } from './issue-extras.tsx'
import { Fields } from './issue-fields.tsx'
import { Head } from './issue-head.tsx'
import { Worklog } from './issue-worklog.tsx'
import type { Child } from './create-issue.tsx'
import { useText } from './model.ts'
import { Rich } from './rich.tsx'
import type { Doc, PanelData, ProjectView } from './types.ts'

export type IssueProps = { data: PanelData; projects: ProjectView[]; back: string; closed: string; onSubtask: (child: Child) => void; full?: boolean }

export type Part = 'files' | 'links' | 'worklog'

export type PartProps = IssueProps & { adding: boolean; onAdding: (open: boolean) => void }

function Title({ data, back }: IssueProps) {
  const t = useText()
  const { act, error } = useAct()
  const [editing, setEditing] = useState(false)
  const { issue, mayEdit } = data.detail
  const save = (summary: string) => {
    setEditing(false)
    if (summary.trim() !== '') void act('patch', patch(`/issues/${issue.id}`), { patch: { summary }, back })
  }
  return (
    <Stack gap={1}>
      <Row gap={2} align="between">
        {editing ? <TextField label={t('prj.field.summary')} autoFocus maxLength={255} value={issue.summary} onCommit={save} /> : <Text size="large">{issue.summary}</Text>}
        {mayEdit ? <IconButton icon="edit" label={t('prj.issue.rename')} pressed={editing} onPress={() => setEditing(!editing)} /> : null}
      </Row>
      {error === '' ? null : <Text tone="danger">{error}</Text>}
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
  return <Row gap={2}><Menu label={t('prj.add')} items={items} onChoose={choose} /></Row>
}

function Description({ data, back }: IssueProps) {
  const t = useText()
  const { act, error } = useAct()
  const { detail, project } = data
  const save = (description: Doc | null) => void act('patch', patch(`/issues/${detail.issue.id}`), { patch: { description }, back })
  return (
    <Stack gap={1}>
      <Text tone="muted">{t('prj.description')}</Text>
      {error === '' ? null : <Text tone="danger">{error}</Text>}
      <Rich label={t('prj.description')} placeholder={t('prj.rich.placeholder')} value={detail.description} projectKey={project.key} onSave={detail.mayEdit ? save : undefined} />
    </Stack>
  )
}

export function Issue(props: IssueProps) {
  const t = useText()
  const [tab, setTab] = useState('comments')
  const [part, setPart] = useState<Part | null>(null)
  const { detail } = props.data
  const opened = (name: Part) => ({ adding: part === name, onAdding: (open: boolean) => setPart(open ? name : null) })
  const body = (
    <Stack gap={4}>
      <Title {...props} />
      {props.full ? null : <Fields {...props} />}
      <Description {...props} />
      <Add {...props} onAdd={setPart} />
      <Subtasks {...props} />
      <Links {...props} {...opened('links')} />
      <Files {...props} {...opened('files')} />
      <Worklog {...props} {...opened('worklog')} />
      <Tabs
        label={t('prj.activity')}
        active={tab}
        onChange={setTab}
        items={[{ id: 'comments', label: `${t('prj.comments')} (${detail.comments.length})` }, { id: 'activity', label: t('prj.activity') }]}
      />
      {tab === 'comments' ? <Comments {...props} /> : <Activity {...props} />}
    </Stack>
  )
  return (
    <Stack gap={3}>
      <Head {...props} />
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
