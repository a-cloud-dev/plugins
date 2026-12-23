import { Avatar, Callout, IconButton, Row, Select, Stack, Tag, Text, useState } from '@a-cloud/ui'
import { useAct } from './act.ts'
import { post, put, remove } from './generated.ts'
import { dateTime, may, ROLE, useText } from './model.ts'
import type { IssueProps } from './issue.tsx'
import { Rich } from './rich.tsx'
import type { Comment, Doc, PanelData } from './types.ts'

const EVERYONE = '0'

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
          {comment.audience ? <Tag label={t(`prj.comment.only.${comment.audience}`)} icon="lock" /> : null}
          {comment.editedAt ? <Text tone="subtle" size="small">{t('prj.comment.edited')}</Text> : null}
        </Row>
        {own || data.project.role >= ROLE.admin ? <IconButton icon="trash" label={`${t('prj.delete')}: ${name}`} onPress={() => void act('delete', remove(`/comments/${comment.id}`), { back })} /> : null}
      </Row>
      {error ? <Callout tone="danger">{error}</Callout> : null}
      <Rich label={own ? t('prj.comment.edit') : t('prj.comment.field')} value={comment.body} projectKey={data.project.key} onSave={own ? save : undefined} />
    </Stack>
  )
}

export function Comments(props: IssueProps) {
  const t = useText()
  const { act, error } = useAct()
  const [written, setWritten] = useState(0)
  const [audience, setAudience] = useState(EVERYONE)
  const { detail, project } = props.data
  const canWrite = may(project, 'comment') && !detail.issue.archived && !project.archived
  const audiences = [EVERYONE, ...(project.role >= ROLE.member ? ['2'] : []), ...(project.role >= ROLE.admin ? ['3'] : [])]
  const add = async (body: Doc | null) => {
    if (body && (await act('post', post(`/issues/${detail.issue.id}/comments`), { body, audience: Number(audience), back: props.back }))) setWritten(written + 1)
  }
  return (
    <Stack gap={3}>
      {error ? <Callout tone="danger">{error}</Callout> : null}
      {canWrite ? <Rich key={written} label={t('prj.comment.add')} placeholder={t('prj.comment.add')} value={null} projectKey={project.key} onSave={(body) => void add(body)} /> : null}
      {canWrite && audiences.length > 1 ? (
        <Row gap={2}>
          <Select compact label={t('prj.comment.audience')} value={audience} options={audiences.map((value) => ({ value, label: t(`prj.comment.only.${value}`) }))} onChange={setAudience} />
        </Row>
      ) : null}
      {detail.comments.length === 0 ? <Text tone="muted">{t('prj.comment.none')}</Text> : null}
      {[...detail.comments].reverse().map((comment) => <Entry key={comment.id} comment={comment} {...props} />)}
    </Stack>
  )
}

function fieldName(field: string, t: (key: string) => string): string {
  const name = t(`prj.activity.field.${field}`)
  return name.startsWith('prj.') ? field : name
}

type Translate = ReturnType<typeof useText>

function linkText(value: string, t: Translate): string {
  const [kind = '', key = ''] = value.split(' ')
  return `${t(`prj.link.${kind}`)} ${key}`
}

function told(entry: PanelData['detail']['activity'][number], t: Translate): string {
  const { field, oldValue: from, newValue: to } = entry
  if (field === 'created') return t('prj.activity.created')
  if (field === 'attachment') return to ? t('prj.activity.attached', { file: to }) : t('prj.activity.detached', { file: from ?? '' })
  if (field === 'archive') return t(to ? 'prj.activity.archived' : 'prj.activity.restored')
  if (field === 'flag') return t(to ? 'prj.activity.flagged' : 'prj.activity.unflagged')
  if (field === 'link') return t(to ? 'prj.activity.linked' : 'prj.activity.unlinked', { link: linkText(to ?? from ?? '', t) })
  const name = fieldName(field, t)
  if (from && to) return t('prj.activity.changed', { field: name, from, to })
  if (to) return t('prj.activity.set', { field: name, to })
  if (from) return t('prj.activity.cleared', { field: name, from })
  return t('prj.activity.edited', { field: name })
}

export function Activity({ data }: IssueProps) {
  const t = useText()
  return (
    <Stack gap={1}>
      {data.detail.activity.map((entry) => {
        const what = told(entry, t)
        return <Text key={entry.id} size="small">{`${entry.actorName ?? t('prj.deletedUser')} ${what} · ${dateTime(entry.at, t)}`}</Text>
      })}
    </Stack>
  )
}
