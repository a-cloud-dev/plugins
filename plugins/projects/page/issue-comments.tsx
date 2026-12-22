import { Avatar, IconButton, Row, Stack, Text, useState } from '@a-cloud/ui'
import { useAct } from './act.ts'
import { post, put, remove } from './generated.ts'
import { dateTime, ROLE, useText } from './model.ts'
import type { IssueProps } from './issue.tsx'
import { Rich } from './rich.tsx'
import type { Comment, Doc } from './types.ts'

function Entry({ comment, data, back }: IssueProps & { comment: Comment }) {
  const t = useText()
  const { act, error } = useAct()
  const own = comment.authorId === data.me
  const name = comment.authorName ?? t('prj.deletedUser')
  const save = (body: Doc | null) => void act('put', put(`/comments/${comment.id}`), { body, back })
  return (
    <Stack gap={1}>
      <Row gap={2} align="between">
        <Row gap={2}>
          <Avatar name={name} showName />
          <Text tone="muted" size="small">{dateTime(comment.createdAt, t)}</Text>
          {comment.editedAt ? <Text tone="subtle" size="small">{t('prj.comment.edited')}</Text> : null}
        </Row>
        {own || data.project.role >= ROLE.admin ? <IconButton icon="trash" label={`${t('prj.delete')}: ${name}`} onPress={() => void act('delete', remove(`/comments/${comment.id}`), { back })} /> : null}
      </Row>
      {error ? <Text tone="danger">{error}</Text> : null}
      <Rich label={own ? t('prj.comment.edit') : t('prj.comment.field')} value={comment.body} projectKey={data.project.key} onSave={own ? save : undefined} />
    </Stack>
  )
}

export function Comments(props: IssueProps) {
  const t = useText()
  const { act, error } = useAct()
  const [written, setWritten] = useState(0)
  const { detail, project } = props.data
  const add = async (body: Doc | null) => {
    if (body && (await act('post', post(`/issues/${detail.issue.id}/comments`), { body, back: props.back }))) setWritten(written + 1)
  }
  return (
    <Stack gap={3}>
      {error ? <Text tone="danger">{error}</Text> : null}
      {project.role >= ROLE.member ? <Rich key={written} label={t('prj.comment.add')} placeholder={t('prj.comment.add')} value={null} projectKey={project.key} onSave={(body) => void add(body)} /> : null}
      {detail.comments.length === 0 ? <Text tone="muted">{t('prj.comment.none')}</Text> : null}
      {[...detail.comments].reverse().map((comment) => <Entry key={comment.id} comment={comment} {...props} />)}
    </Stack>
  )
}

function fieldName(field: string, t: (key: string) => string): string {
  const name = t(`prj.activity.field.${field}`)
  return name.startsWith('prj.') ? field : name
}

export function Activity({ data }: IssueProps) {
  const t = useText()
  return (
    <Stack gap={1}>
      {data.detail.activity.map((entry) => {
        const what = entry.field === 'created' ? t('prj.activity.created') : t('prj.activity.changed', { field: fieldName(entry.field, t), from: entry.oldValue ?? '—', to: entry.newValue ?? '—' })
        return <Text key={entry.id} size="small">{`${entry.actorName ?? t('prj.deletedUser')} ${what} · ${dateTime(entry.at, t)}`}</Text>
      })}
    </Stack>
  )
}
