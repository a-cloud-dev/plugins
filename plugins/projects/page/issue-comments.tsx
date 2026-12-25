import { Button, Callout, IconButton, Menu, Row, Select, Stack, StatusChip, Tag, Text, ToggleChip, useState } from '@a-cloud/ui'
import { useAct } from './act.ts'
import { Avatar } from './fitting.tsx'
import { post, put, remove } from './generated.ts'
import { dateTime, may, priorityOf, resolutionName, ROLE, statusSignal, useText } from './model.ts'
import type { IssueProps } from './issue.tsx'
import { Rich } from './rich.tsx'
import { useSure } from './sure.tsx'
import type { Comment, Doc, PanelData, Status } from './types.ts'

const EVERYONE = '0'
const TOGETHER_SECONDS = 60

const SIGNS = [['👍', 'agree'], ['❤️', 'love'], ['🎉', 'party'], ['😄', 'laugh'], ['👀', 'look'], ['✅', 'done']] as const
const MOST_NAMES = 3
const INDENT = '\u2003'

function Below({ comment, data, back }: IssueProps & { comment: Comment }) {
  const t = useText()
  const { act, error } = useAct()
  const [answering, setAnswering] = useState(false)
  if (!may(data.project, 'comment') || data.detail.issue.archived || data.project.archived) return comment.reactions.length === 0 ? null : <Text tone="muted" size="small">{comment.reactions.map(({ sign, count }) => `${sign} ${count}`).join('  ')}</Text>
  const given = (sign: string) => comment.reactions.some((reaction) => reaction.sign === sign && reaction.mine)
  const named = (sign: string, name: string) => {
    const people = comment.reactions.find((reaction) => reaction.sign === sign)?.people ?? []
    return people.length === 0 ? `${sign} ${name}` : `${sign} ${people.slice(0, MOST_NAMES).join(', ')}`
  }
  const react = (sign: string) => void act('put', put(`/comments/${comment.id}/reaction`), { sign, given: !given(sign), back })
  const answer = async (body: Doc | null) => {
    if (!body) return true
    const isSaved = await act('post', post(`/comments/${comment.id}/answers`), { body, audience: 0, back })
    if (isSaved) setAnswering(false)
    return isSaved
  }
  return (
    <Stack gap={1}>
      <Row gap={1} wrap>
        {comment.reactions.map(({ sign, count, mine }) => <ToggleChip key={sign} label={`${sign} ${count}`} pressed={mine} onChange={() => react(sign)} />)}
        <Menu label={t('prj.comment.react')} items={SIGNS.map(([sign, name]) => ({ id: sign, label: named(sign, t(`prj.reaction.${name}`)), checked: given(sign) }))} onChoose={react} />
        <Button variant="outlined" onPress={() => setAnswering(!answering)}>{t('prj.comment.answer')}</Button>
      </Row>
      {error ? <Callout tone="danger">{error}</Callout> : null}
      {answering ? <Rich label={t('prj.comment.answer')} placeholder={t('prj.comment.answer')} autoFocus value={null} projectKey={data.project.key} onSave={answer} /> : null}
    </Stack>
  )
}

function Thread({ comment, answers, ...props }: IssueProps & { comment: Comment; answers: Comment[] }) {
  return (
    <Stack gap={2}>
      <Entry comment={comment} {...props} />
      {answers.map((answer) => (
        <Row key={answer.id} gap={2}>
          <Text>{INDENT}</Text>
          <Entry comment={answer} {...props} />
        </Row>
      ))}
    </Stack>
  )
}

function Entry(props: IssueProps & { comment: Comment }) {
  const { comment, data, back } = props
  const t = useText()
  const { act, error } = useAct()
  const { ask, question } = useSure()
  const own = comment.authorId === data.me
  const name = comment.authorName ?? t('prj.deletedUser')
  const save = (body: Doc | null) => act('put', put(`/comments/${comment.id}`), { body, back })
  return (
    <Stack gap={1}>
      <Row gap={2} align="between">
        <Row gap={2}>
          <Avatar name={name} showName />
          <Text tone="muted" size="small">{dateTime(comment.createdAt, t)}</Text>
          {comment.audience ? <Tag label={t(`prj.comment.only.${comment.audience}`)} icon="lock" /> : null}
          {comment.editedAt ? <Text tone="subtle" size="small">{t('prj.comment.edited')}</Text> : null}
        </Row>
        {own || data.project.role >= ROLE.admin ? <IconButton icon="trash" label={`${t('prj.delete')}: ${name}`} onPress={() => ask({ title: t('prj.sure.comment', { name }), run: () => void act('delete', remove(`/comments/${comment.id}`), { back }) })} /> : null}
      </Row>
      {question}
      {error ? <Callout tone="danger">{error}</Callout> : null}
      <Rich label={own ? t('prj.comment.edit') : t('prj.comment.field')} value={comment.body} projectKey={data.project.key} onSave={own ? save : undefined} />
      <Below {...props} />
    </Stack>
  )
}

function Write(props: IssueProps & { writing: boolean }) {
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
    if (!body) return true
    const isSaved = await act('post', post(`/issues/${detail.issue.id}/comments`), { body, audience: Number(audience), back: props.back })
    if (isSaved) setWritten(written + 1)
    return isSaved
  }
  return (
    <Stack gap={1}>
      {error ? <Callout tone="danger">{error}</Callout> : null}
      <Row gap={2}>
        <Avatar {...(name ? { name } : {})} label={name || t('prj.comment.add')} />
        <Stack gap={0}>
          <Rich key={written} label={t('prj.comment.add')} placeholder={t('prj.comment.add')} autoFocus={props.writing} value={null} projectKey={project.key} onSave={add} />
        </Stack>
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

const OWN = 'own:'
const MOMENT = /^\d{4}-\d\d-\d\dT\d\d:\d\d$/

function fieldName(field: string, t: (key: string) => string): string {
  if (field.startsWith(OWN)) return field.slice(OWN.length)
  const name = t(`prj.activity.field.${field}`)
  return name.startsWith('prj.') ? field : name
}

type Translate = ReturnType<typeof useText>

function linkText(value: string, t: Translate): string {
  const [kind = '', key = ''] = value.split(' ')
  if (kind === 'web') return value.slice(kind.length + 1)
  return `${t(`prj.link.${kind}`)} ${key}`
}

const spoken = (field: string, value: string | null, t: Translate): string | null => {
  if (value === null) return null
  if (field.startsWith(OWN) && MOMENT.test(value)) return dateTime(Date.parse(`${value}:00Z`) / 1000, t)
  if (field === 'resolution') return resolutionName(value, t)
  return field === 'priority' && /^\d$/.test(value) ? t(priorityOf(Number(value)).key) : value
}

export function told(entry: PanelData['detail']['activity'][number], t: Translate): string {
  const { field } = entry
  const from = spoken(field, entry.oldValue, t)
  const to = spoken(field, entry.newValue, t)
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
  if (entry.field === 'priority' || entry.field === 'resolution' || entry.field.startsWith(OWN)) return <Text>{spoken(entry.field, value, t) ?? value}</Text>
  if (entry.field !== 'status') return <Text>{value}</Text>
  const status = statuses.find(({ name }) => name === value)
  return <StatusChip tinted label={value} signal={status ? statusSignal(status, statuses) : 'gray'} />
}

function Change({ entry, statuses }: { entry: Told; statuses: Status[] }) {
  const t = useText()
  const { field, oldValue, newValue } = entry
  if (SENTENCES.has(field)) return <Text>{told(entry, t)}</Text>
  const key = TITLES[field] ?? `prj.field.${field}`
  const title = t(key)
  return (
    <Row gap={2} wrap>
      <Text tone="muted">{title === key ? fieldName(field, t) : title}</Text>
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

function threads(comments: Comment[]): { comment: Comment; answers: Comment[] }[] {
  const shown = new Set(comments.map(({ id }) => id))
  const first = comments.filter(({ answersId }) => answersId === null || !shown.has(answersId))
  return first.map((comment) => ({ comment, answers: comments.filter(({ answersId }) => answersId === comment.id) }))
}

export type Shown = 'all' | 'comments' | 'history'

export function Stream({ shown, oldest, writing, ...props }: IssueProps & { shown: Shown; oldest: boolean; writing: boolean }) {
  const t = useText()
  const { detail, project } = props.data
  const canWrite = shown !== 'history' && may(project, 'comment') && !detail.issue.archived && !project.archived
  const comments = shown === 'history' ? [] : threads(detail.comments).map(({ comment, answers }) => ({ at: comment.createdAt, entry: <Thread key={`c${comment.id}`} comment={comment} answers={answers} {...props} /> }))
  const changes = shown === 'comments' ? [] : together(detail.activity).map((group) => {
    const { id, at } = group[0]!
    return { at, entry: <Changes key={`a${id}`} group={group} statuses={props.data.config.statuses} /> }
  })
  const entries = [...comments, ...changes].sort((a, b) => (oldest ? a.at - b.at : b.at - a.at))
  return (
    <Stack gap={3}>
      {canWrite ? <Write writing={writing} {...props} /> : null}
      {entries.length === 0 ? <Text tone="muted">{t(shown === 'history' ? 'prj.activity.nothing' : 'prj.comment.none')}</Text> : null}
      {entries.map(({ entry }) => entry)}
    </Stack>
  )
}
