import { Button, Menu, Row, Stack, Tabs, Text, useNarrow, useRemember, useState } from '@a-cloud/ui'
import { Key } from './key.tsx'
import { Description } from './description.tsx'
import { Code } from './issue-code.tsx'
import { mayWrite, Stream, Write, type Shown } from './issue-comments.tsx'
import { Links, Subtasks } from './issue-extras.tsx'
import { AddFiles, Files } from './issue-files.tsx'
import { Fields, MainFields, StatusChoice } from './issue-fields.tsx'
import { Head } from './issue-head.tsx'
import { IssueKeys } from './issue-keys.tsx'
import { Worklog } from './issue-worklog.tsx'
import type { Child } from './create-issue.tsx'
import { useText } from './model.ts'
import { useOffers } from './offers.ts'
import type { PanelData, ProjectView } from './types.ts'

export type IssueProps = { data: PanelData; projects: ProjectView[]; back: string; closed: string; onSubtask: (child: Child) => void; full?: boolean; packed?: boolean }

export type Part = 'files' | 'links' | 'worklog'

export type PartProps = IssueProps & { adding: boolean; onAdding: (open: boolean) => void }

function Add({ data, onSubtask, onAdd }: IssueProps & { onAdd: (part: Part) => void }) {
  const t = useText()
  const isNarrow = useNarrow()
  const { detail, config } = data
  const level = (config.types.find((type) => type.id === detail.issue.typeId)?.level ?? 1) + 1
  const items = [
    { id: 'files', label: t('prj.attachment.drive') },
    ...(config.types.some((type) => type.level === level) ? [{ id: 'subtask', label: t('prj.add.subtask') }] : []),
    { id: 'links', label: t('prj.add.link') },
    { id: 'worklog', label: t('prj.add.time') },
  ]
  const choose = (id: string) => (id === 'subtask' ? onSubtask({ parent: detail.issue.id, childLevel: level }) : onAdd(id as Part))
  useOffers('add', detail.mayEdit ? items.map(({ id, label }) => ({ id, label: `${detail.issue.key}: ${label}`, run: () => choose(id) })) : [])
  if (!detail.mayEdit) return null
  return <Menu label={t('prj.add.menu')} {...(isNarrow && { icon: 'plus' as const })} items={items} onChoose={choose} />
}

function Details(props: IssueProps) {
  const t = useText()
  const [open, setOpen] = useRemember(false, 'details-open')
  const { issue, sprintName } = props.data.detail
  const short = [sprintName, issue.parentSummary].filter(Boolean).join(' · ')
  return (
    <Stack gap={2}>
      <Row gap={2}>
        <Button variant="text" expanded={open} onPress={() => setOpen(!open)}>{t('prj.details')}</Button>
        {open || short === '' ? null : <Text tone="muted" size="small">{short.slice(0, 500)}</Text>}
      </Row>
      {open ? <Fields {...props} rest /> : null}
    </Stack>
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
  const [hasField, setHasField] = useState(false)
  const write = () => {
    setHasField(true)
    if (tab === 'history') setTab('comments')
    setWriting(true)
    setTimeout(() => setWriting(false), 500)
  }
  const opened = (name: Part) => ({ adding: part === name, onAdding: (open: boolean) => setPart(open ? name : null) })
  const body = (
    <Stack gap={4}>
      <Row gap={2} wrap>
        <StatusChoice data={props.data} back={props.back} />
        {mayWrite(props.data) ? <Button variant="filled" onPress={write}>{t('prj.comment.write')}</Button> : null}
        <Add {...props} onAdd={setPart} />
        <AddFiles data={props.data} back={props.back} />
      </Row>
      {hasField && !isBeside && mayWrite(props.data) ? <Write {...props} writing={writing} onSent={() => setHasField(false)} /> : null}
      {isBeside ? null : <Stack gap={2}><MainFields {...props} /><Details {...props} /></Stack>}
      <Description key={detail.issue.id} data={props.data} back={props.back} />
      <Subtasks {...props} />
      <Files {...props} {...opened('files')} />
      <Links {...props} {...opened('links')} />
      <Code detail={detail} back={props.back} />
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
      <Stream shown={tab as Shown} oldest={oldest} field={isBeside} writing={writing} {...props} />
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
