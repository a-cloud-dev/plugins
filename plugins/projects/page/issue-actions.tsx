import { Checkbox, Dialog, Form, Select, Text, TextField, useCall, useState } from '@a-cloud/ui'
import { Buttons } from './ask.tsx'
import { useAct, useRefusal, useTurn } from './act.ts'
import { issueAddress } from './address.ts'
import { patch, post } from './generated.ts'
import { IssueSearch, type Hit } from './issue-search.tsx'
import { ROLE, useText } from './model.ts'
import type { PanelData, ProjectView } from './types.ts'

export type Doing = 'clone' | 'relocate' | 'convert'

type ActionProps = { data: PanelData; projects: ProjectView[]; back: string; onClose: () => void }

const TITLE_LENGTH = 255
const MANY = 12

function useMade(onClose: () => void) {
  const call = useCall()
  const refusal = useRefusal()
  const visit = useTurn()
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const send = async (path: `/${string}`, body: object) => {
    setBusy(true)
    const { data, errors } = await call('post', path, body)
    setBusy(false)
    const first = refusal(errors)
    if (first !== undefined) return setError(first)
    const { key } = data as { key: string }
    onClose()
    void visit('get', issueAddress(key.replace(/-\d+$/, ''), key))
  }
  return { send, error, busy }
}

function Clone({ data, onClose }: ActionProps) {
  const t = useText()
  const { issue, subtasks, links, attachments, comments } = data.detail
  const { send, error, busy } = useMade(onClose)
  const [input, setInput] = useState({ summary: t('prj.issue.clone.prefix', { summary: issue.summary }).slice(0, TITLE_LENGTH), subtasks: subtasks.length > 0, links: links.length > 0, sprint: issue.sprintId !== null, files: attachments.length > 0, comments: false })
  return (
    <Form error={error} onSubmit={() => void send(post(`/issues/${issue.id}/copy`), input)}>
      <TextField label={t('prj.field.summary')} required autoFocus maxLength={TITLE_LENGTH} value={input.summary} onChange={(summary) => setInput({ ...input, summary })} />
      {subtasks.length > 0 ? <Checkbox label={t('prj.issue.clone.subtasks')} checked={input.subtasks} onChange={(on) => setInput({ ...input, subtasks: on })} /> : null}
      {links.length > 0 ? <Checkbox label={t('prj.issue.clone.links')} checked={input.links} onChange={(on) => setInput({ ...input, links: on })} /> : null}
      {attachments.length > 0 ? <Checkbox label={t('prj.issue.clone.files')} checked={input.files} onChange={(on) => setInput({ ...input, files: on })} /> : null}
      {comments.length > 0 ? <Checkbox label={t('prj.issue.clone.comments')} checked={input.comments} onChange={(on) => setInput({ ...input, comments: on })} /> : null}
      {issue.sprintId === null ? null : <Checkbox label={t('prj.issue.clone.sprint')} checked={input.sprint} onChange={(on) => setInput({ ...input, sprint: on })} />}
      <Buttons label={t('prj.issue.clone')} disabled={busy || input.summary.trim() === ''} onClose={onClose} />
    </Form>
  )
}

function Relocate({ data, projects, onClose }: ActionProps) {
  const t = useText()
  const { send, error, busy } = useMade(onClose)
  const others = projects.filter((entry) => entry.id !== data.project.id && entry.role >= ROLE.member)
  const [project, setProject] = useState(others[0]?.key ?? '')
  if (others.length === 0) return <Text tone="muted">{t('prj.issue.relocate.none')}</Text>
  return (
    <Form error={error} onSubmit={() => void send(post(`/issues/${data.detail.issue.id}/project`), { project })}>
      <Select label={t('prj.field.project')} search={others.length > MANY} value={project} options={others.map((entry) => ({ value: entry.key, label: `${entry.name} (${entry.key})` }))} onChange={setProject} />
      <Text tone="muted" size="small">{t('prj.issue.relocate.body')}</Text>
      <Buttons label={t('prj.issue.relocate.go')} disabled={busy} onClose={onClose} />
    </Form>
  )
}

function Convert({ data, back, onClose }: ActionProps) {
  const t = useText()
  const { act, error } = useAct()
  const { issue } = data.detail
  const { types } = data.config
  const isSubtask = types.find((type) => type.id === issue.typeId)?.level === 2
  const offered = types.filter((type) => type.level === (isSubtask ? 1 : 2))
  const [type, setType] = useState(String(offered[0]?.id ?? ''))
  const [parent, setParent] = useState<Hit | null>(null)
  const submit = async () => {
    if (await act('patch', patch(`/issues/${issue.id}`), { patch: { typeId: Number(type), parentId: parent?.id ?? null }, back })) onClose()
  }
  return (
    <Form error={error} onSubmit={() => void submit()}>
      <Select label={t('prj.field.type')} value={type} options={offered.map((entry) => ({ value: String(entry.id), label: entry.name }))} onChange={setType} />
      {isSubtask ? null : <IssueSearch label={t('prj.issue.convert.parent')} value="" without={issue.key} onChange={(_, hit) => setParent(hit ?? null)} />}
      <Buttons label={t('prj.issue.convert.go')} disabled={type === '' || (!isSubtask && parent === null)} onClose={onClose} />
    </Form>
  )
}

export function IssueActions({ doing, ...props }: ActionProps & { doing: Doing | null }) {
  const t = useText()
  const { key, typeId } = props.data.detail.issue
  const isSubtask = props.data.config.types.find((type) => type.id === typeId)?.level === 2
  const titles: Record<Doing, string> = {
    clone: t('prj.issue.clone.title', { key }),
    relocate: t('prj.issue.relocate.title', { key }),
    convert: t(isSubtask ? 'prj.issue.toIssue' : 'prj.issue.toSubtask'),
  }
  if (doing === null) return null
  return (
    <Dialog title={titles[doing]} open onClose={props.onClose}>
      {doing === 'clone' ? <Clone {...props} /> : null}
      {doing === 'relocate' ? <Relocate {...props} /> : null}
      {doing === 'convert' ? <Convert {...props} /> : null}
    </Dialog>
  )
}
