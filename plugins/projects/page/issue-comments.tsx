import { Avatar, Button, Form, IconButton, Row, Stack, Text, TextField, useState } from '@a-cloud/ui'
import { useAct } from './act.ts'
import { docLines, docText, isPlain, textToDoc } from './doc.ts'
import { post, put, remove } from './generated.ts'
import { dateTime, ROLE, useText } from './model.ts'
import type { IssueProps } from './issue.tsx'
import type { Comment } from './types.ts'

function Entry({ comment, data, back }: IssueProps & { comment: Comment }) {
  const t = useText()
  const { act, error } = useAct()
  const [editing, setEditing] = useState(false)
  const [text, setText] = useState('')
  const own = comment.authorId === data.me
  const name = comment.authorName ?? t('prj.deletedUser')
  const save = async () => {
    const body = textToDoc(text)
    if (body && (await act('put', put(`/comments/${comment.id}`), { body, back }))) setEditing(false)
  }
  return (
    <Stack gap={1}>
      <Row gap={2} align="between">
        <Row gap={2}>
          <Avatar name={name} showName />
          <Text tone="muted" size="small">{dateTime(comment.createdAt)}</Text>
          {comment.editedAt ? <Text tone="subtle" size="small">{t('prj.comment.edited')}</Text> : null}
        </Row>
        <Row gap={1}>
          {own && isPlain(comment.body) ? <IconButton icon="edit" label={`${t('prj.comment.edit')}: ${name}`} onPress={() => { setText(docText(comment.body)); setEditing(true) }} /> : null}
          {own || data.project.role >= ROLE.admin ? <IconButton icon="trash" label={`${t('prj.delete')}: ${name}`} onPress={() => void act('delete', remove(`/comments/${comment.id}`), { back })} /> : null}
        </Row>
      </Row>
      {error ? <Text tone="danger">{error}</Text> : null}
      {editing ? (
        <Form onSubmit={() => void save()}>
          <TextField label={t('prj.comment.field')} multiline value={text} onChange={setText} />
          <Button type="submit" variant="filled">{t('prj.save')}</Button>
        </Form>
      ) : (
        docLines(comment.body).map((line, index) => <Text key={index}>{line}</Text>)
      )}
    </Stack>
  )
}

export function Comments(props: IssueProps) {
  const t = useText()
  const { act, error } = useAct()
  const { detail, project } = props.data
  const [text, setText] = useState('')
  const add = async () => {
    const body = textToDoc(text)
    if (body && (await act('post', post(`/issues/${detail.issue.id}/comments`), { body, back: props.back }))) setText('')
  }
  return (
    <Stack gap={3}>
      {project.role >= ROLE.member ? (
        <Form error={error} onSubmit={() => void add()}>
          <TextField label={t('prj.comment.add')} multiline value={text} onChange={setText} />
          <Button type="submit" variant="filled" disabled={text.trim() === ''}>{t('prj.comment.add')}</Button>
        </Form>
      ) : null}
      {detail.comments.length === 0 ? <Text tone="muted">{t('prj.comment.none')}</Text> : null}
      {[...detail.comments].reverse().map((comment) => <Entry key={comment.id} comment={comment} {...props} />)}
    </Stack>
  )
}

export function Activity({ data }: IssueProps) {
  const t = useText()
  return (
    <Stack gap={1}>
      {data.detail.activity.map((entry) => {
        const what = entry.field === 'created' ? t('prj.activity.created') : t('prj.activity.changed', { field: entry.field, from: entry.oldValue ?? '—', to: entry.newValue ?? '—' })
        return <Text key={entry.id} size="small">{`${entry.actorName ?? t('prj.deletedUser')} ${what} · ${dateTime(entry.at)}`}</Text>
      })}
    </Stack>
  )
}
