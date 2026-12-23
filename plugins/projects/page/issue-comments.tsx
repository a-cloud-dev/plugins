import { Avatar, Callout, IconButton, Row, Select, Stack, StatusChip, Tag, Text, useState } from '@a-cloud/ui'
import { useAct } from './act.ts'
import { post, put, remove } from './generated.ts'
import { dateTime, may, priorityOf, ROLE, statusSignal, useText } from './model.ts'
import type { IssueProps } from './issue.tsx'
import { Rich } from './rich.tsx'
import type { Comment, Doc, PanelData, Status } from './types.ts'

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

export function told(entry: PanelData['detail']['activity'][number], t: Translate): string {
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

const TITLES: Record<string, string> = { description: 'prj.description', fixVersions: 'prj.field.versions', originalEstimate: 'prj.field.estimate', remainingEstimate: 'prj.field.remaining' }
const SENTENCES = new Set(['created', 'attachment', 'archive', 'flag', 'link'])

function Side({ entry, value, statuses }: { entry: Told; value: string | null; statuses: Status[] }) {
  const t = useText()
  if (!value) return <Text tone="subtle">{t('prj.activity.empty')}</Text>
  if (entry.field === 'priority') return <Text>{/^\d$/.test(value) ? t(priorityOf(Number(value)).key) : value}</Text>
  if (entry.field !== 'status') return <Text>{value}</Text>
  const status = statuses.find(({ name }) => name === value)
  return <StatusChip label={value} signal={status ? statusSignal(status, statuses) : 'gray'} />
}

function Change({ entry, statuses }: { entry: Told; statuses: Status[] }) {
  const t = useText()
  const { field, oldValue, newValue } = entry
  if (SENTENCES.has(field)) return <Text>{told(entry, t)}</Text>
  const key = TITLES[field] ?? `prj.field.${field}`
  const title = t(key)
  return (
    <Row gap={2} wrap>
      <Text tone="muted">{title === key ? field : title}</Text>
      {oldValue || newValue ? (
        <>
          <Side entry={entry} value={oldValue} statuses={statuses} />
          <Text tone="subtle">→</Text>
          <Side entry={entry} value={newValue} statuses={statuses} />
        </>
      ) : <Text>{t('prj.activity.reworked')}</Text>}
    </Row>
  )
}

function Changes({ group, statuses }: { group: Told[]; statuses: Status[] }) {
  const t = useText()
  const { actorName, at } = group[0]!
  return (
    <Stack gap={1}>
      <Row gap={2}>
        <Avatar name={actorName ?? t('prj.deletedUser')} showName />
        <Text tone="muted" size="small">{dateTime(at, t)}</Text>
      </Row>
      {group.toReversed().map((entry) => <Change key={entry.id} entry={entry} statuses={statuses} />)}
    </Stack>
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

export function Stream({ shown, oldest, ...props }: IssueProps & { shown: Shown; oldest: boolean }) {
  const t = useText()
  const { detail, project } = props.data
  const canWrite = shown !== 'history' && may(project, 'comment') && !detail.issue.archived && !project.archived
  const comments = shown === 'history' ? [] : detail.comments.map((comment) => ({ at: comment.createdAt, entry: <Entry key={`c${comment.id}`} comment={comment} {...props} /> }))
  const changes = shown === 'comments' ? [] : together(detail.activity).map((group) => {
    const { id, at } = group[0]!
    return { at, entry: <Changes key={`a${id}`} group={group} statuses={props.data.config.statuses} /> }
  })
  const entries = [...comments, ...changes].sort((a, b) => (oldest ? a.at - b.at : b.at - a.at))
  return (
    <Stack gap={3}>
      {canWrite ? <Write {...props} /> : null}
      {entries.length === 0 ? <Text tone="muted">{t(shown === 'history' ? 'prj.activity.nothing' : 'prj.comment.none')}</Text> : null}
      {entries.map(({ entry }) => entry)}
    </Stack>
  )
}
