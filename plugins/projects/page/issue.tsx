import { Stack, Tabs, Text, TextField, useState } from '@a-cloud/ui'
import { useAct } from './act.ts'
import { patch } from './generated.ts'
import { Activity, Comments } from './issue-comments.tsx'
import { Extras } from './issue-extras.tsx'
import { Fields } from './issue-fields.tsx'
import { Head } from './issue-head.tsx'
import { Worklog } from './issue-worklog.tsx'
import type { Child } from './create-issue.tsx'
import { useText } from './model.ts'
import { Rich } from './rich.tsx'
import type { Doc, PanelData, ProjectView } from './types.ts'

export type IssueProps = { data: PanelData; projects: ProjectView[]; back: string; closed: string; onSubtask: (child: Child) => void; full?: boolean }

function Title({ data, back }: IssueProps) {
  const t = useText()
  const { act, error } = useAct()
  const current = data.detail.issue.summary
  if (!data.detail.mayEdit) return <Text size="large">{current}</Text>
  const save = (summary: string) => {
    if (summary.trim() !== '') void act('patch', patch(`/issues/${data.detail.issue.id}`), { patch: { summary }, back })
  }
  return <TextField label={t('prj.field.summary')} maxLength={255} value={current} error={error} onCommit={save} />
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
  const { detail } = props.data
  const body = (
    <Stack gap={4}>
      <Title {...props} />
      {props.full ? null : <Fields {...props} />}
      <Description {...props} />
      <Extras {...props} />
      <Worklog {...props} />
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
