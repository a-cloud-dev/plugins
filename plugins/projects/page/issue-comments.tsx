import { Avatar, Callout, IconButton, Row, Select, Stack, Tag, Text, useState } from '@a-cloud/ui'
import { useAct } from './act.ts'
import { post, put, remove } from './generated.ts'
import { dateTime, may, ROLE, useText } from './model.ts'
import type { IssueProps } from './issue.tsx'
import { Rich } from './rich.tsx'
import type { Comment, Doc, PanelData } from './types.ts'

const EVERYONE = '0'
const TOGETHER_SECONDS = 60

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

function Write(props: IssueProps) {
  const t = useText()
  const { act, error } = useAct()
  const [written, setWritten] = useState(0)
  const [audience, setAudience] = useState(EVERYONE)
  const [limiting, setLimiting] = useState(false)
  const { detail, project, me, people } = props.data
  const name = [...people, ...detail.watchers].find((person) => person.id === me)?.name
  const limit = (next: boolean) => {
    setLimiting(next)
    setAudience(next ? '2' : EVERYONE)
  }
  const audiences = [EVERYONE, ...(project.role >= ROLE.member ? ['2'] : []), ...(project.role >= ROLE.admin ? ['3'] : [])]
  const add = async (body: Doc | null) => {
    if (body && (await act('post', post(`/issues/${detail.issue.id}/comments`), { body, audience: Number(audience), back: props.back }))) setWritten(written + 1)
  }
  return (
    <Stack gap={1}>
      {error ? <Callout tone="danger">{error}</Callout> : null}
      <Row gap={2}>
        <Avatar {...(name ? { name } : {})} label={name || t('prj.comment.add')} />
        <Rich key={written} label={t('prj.comment.add')} placeholder={t('prj.comment.add')} value={null} projectKey={project.key} onSave={(body) => void add(body)} />
        {audiences.length > 1 ? <IconButton icon="lock" label={t('prj.comment.audience')} pressed={limiting} onPress={() => limit(!limiting)} /> : null}
      </Row>
      {limiting ? (
        <Row gap={2}>
          <Select compact label={t('prj.comment.audience')} value={audience} options={audiences.filter((value) => value !== EVERYONE).map((value) => ({ value, label: t(`prj.comment.only.${value}`) }))} onChange={setAudience} />
        </Row>
      ) : null}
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

function Changes({ who, at, lines }: { who: string; at: number; lines: string[] }) {
  const t = useText()
  return (
    <Row gap={2} wrap>
      <Avatar name={who} />
      <Text size="small">{`${who} ${lines.join(', ')}`}</Text>
      <Text tone="subtle" size="small">{dateTime(at, t)}</Text>
    </Row>
  )
}

type Told = PanelData['detail']['activity'][number]

export function together(activity: Told[]): Told[][] {
  return activity.reduce<Told[][]>((groups, entry) => {
    const last = groups.at(-1)
    const first = last?.[0]
    if (last && first && first.actorId === entry.actorId && first.at - entry.at < TOGETHER_SECONDS) last.push(entry)
    else groups.push([entry])
    return groups
  }, [])
}

export type Shown = 'all' | 'comments' | 'history'

export function Stream({ shown, ...props }: IssueProps & { shown: Shown }) {
  const t = useText()
  const { detail, project } = props.data
  const canWrite = shown !== 'history' && may(project, 'comment') && !detail.issue.archived && !project.archived
  const comments = shown === 'history' ? [] : detail.comments.map((comment) => ({ at: comment.createdAt, entry: <Entry key={`c${comment.id}`} comment={comment} {...props} /> }))
  const changes = shown === 'comments' ? [] : together(detail.activity).map((group) => {
    const { id, at, actorName } = group[0]!
    return { at, entry: <Changes key={`a${id}`} who={actorName ?? t('prj.deletedUser')} at={at} lines={group.map((entry) => told(entry, t))} /> }
  })
  const entries = [...comments, ...changes].sort((a, b) => b.at - a.at)
  return (
    <Stack gap={3}>
      {canWrite ? <Write {...props} /> : null}
      {entries.length === 0 ? <Text tone="muted">{t('prj.comment.none')}</Text> : null}
      {entries.map(({ entry }) => entry)}
    </Stack>
  )
}
