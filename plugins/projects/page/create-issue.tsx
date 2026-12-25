import { Button, Checkbox, Dialog, Form, Hotkey, Row, Select, TextField, Toast, useCall, useEffect, useRemember, useState } from '@a-cloud/ui'
import { Buttons } from './ask.tsx'
import { useRefusal, useTurn } from './act.ts'
import { issueAddress } from './address.ts'
import { securityOptions } from './issue-people.tsx'
import { get, post } from './generated.ts'
import { isWritable, numberOf, PRIORITIES, useText, usualType } from './model.ts'
import { Rich } from './rich.tsx'
import { CreateMore, NO_MORE } from './create-more.tsx'
import type { Epic } from './picks.ts'
import { firstFields, furtherFields, missingIn, Needed, NO_EXTRA, sentWith, startedWith, type Catalogue, type Extra } from './needed-fields.tsx'
import type { Config, Doc, IssueType, Person, ProjectView, SecurityLevel } from './types.ts'
import { useUnsaved } from './unsaved.ts'

export type Child = { parent: number; childLevel: number }
export type IssueRequest = { parent?: number; childLevel?: number; status?: number; sprint?: number; project?: string; examples?: boolean }

type CreateIssueProps = {
  request: IssueRequest | null
  projects: ProjectView[]
  current?: ProjectView
  back: string
  onClose: () => void
}

const DEFAULT_PRIORITY = 3
const EMPTY = { project: '', type: '', priority: '', summary: '', assignee: null as string | null, description: null as Doc | null, security: null as string | null, extra: NO_EXTRA as Extra, more: NO_MORE }

type Options = Catalogue & { epics: Epic[]; labels: string[]; sprints: Config['sprints']; me: string; types: IssueType[]; people: Person[]; security: SecurityLevel[] }

const NOTHING: Options = { epics: [], labels: [], sprints: [], me: '', types: [], people: [], security: [], fields: [], components: [], versions: [] }
const known = new Map<string, Options>()

function useOptions(project: string, isOpen: boolean): Options {
  const call = useCall()
  const [, setLoads] = useState(0)
  useEffect(() => {
    if (project === '' || (!isOpen && known.has(project))) return
    void call('get', get(`/options/${project}`)).then(({ data }) => {
      if (data !== undefined) known.set(project, { ...NOTHING, ...(data as Partial<Options>) })
      setLoads((loads) => loads + 1)
    })
  }, [project, isOpen])
  return known.get(project) ?? NOTHING
}

export function CreateIssue({ request, projects, current, back, onClose }: CreateIssueProps) {
  const t = useText()
  const visit = useTurn()
  const call = useCall()
  const refusal = useRefusal()
  const [made, setMade] = useState<{ key: string; project: string } | null>(null)
  const [writing, setWriting] = useState(false)
  const [lost, setLost] = useState('')
  const [round, setRound] = useState(0)
  const [draft, setDraft] = useState(EMPTY)
  const [held, setHeld] = useState('')
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const [another, setAnother] = useRemember(false, 'create-another')
  const asked = JSON.stringify(request)
  useEffect(() => {
    if (request !== null && held !== '' && held !== asked) setDraft(EMPTY)
  }, [asked])
  const writable = projects.filter(isWritable)
  const wanted = draft.project || request?.project || current?.key || ''
  const project = writable.find((entry) => entry.key === wanted) ?? writable[0]
  const options = useOptions(project?.key ?? '', request !== null)
  const { types: all, people } = options
  const types = all.filter((type) => (request?.childLevel === undefined ? type.level < 2 : type.level === request.childLevel))
  const chosen = types.find((type) => String(type.id) === draft.type) ?? usualType(types)
  const standard = String(options.security.find((level) => level.standard)?.id ?? '')
  const start = chosen?.layout?.start
  const extra = startedWith(draft.extra, start, options.fields)
  const keeper = options.components.filter((entry) => draft.extra.componentIds.includes(entry.id)).find((entry) => entry.assigns)?.leadId
  const starter = keeper ? keeper : start?.assignee === 'lead' ? project?.leadId : start?.assignee === 'me' ? options.me : null
  const assignee = draft.assignee ?? people.find((person) => person.id === starter)?.id ?? ''
  const priority = draft.priority || String(start?.priority ?? DEFAULT_PRIORITY)
  const isIssue = (chosen?.level ?? 1) === 1
  const sprint = draft.more.sprint ?? String(request?.sprint ?? '')
  const needs = chosen?.layout?.needs ?? []
  const needsLabels = needs.includes('labels')
  const template = chosen?.layout?.template ?? null
  const description = draft.description ?? template
  const isWriting = writing || description !== null || needs.includes('description')
  useUnsaved('create', request !== null && (draft.summary.trim() !== '' || draft.description !== null))
  const change = (changes: Partial<typeof EMPTY>) => setDraft({ ...draft, ...changes })
  const own = { catalogue: options, people, extra, onChange: (next: Extra) => change({ extra: next }) }
  const close = () => {
    setDraft(EMPTY)
    setError('')
    setWriting(false)
    onClose()
  }
  const leave = () => {
    setHeld(JSON.stringify(request))
    onClose()
  }
  const submit = async () => {
    if (!chosen || !project || busy) return
    const given = sentWith(extra, options.fields)
    const issue = {
      typeId: chosen.id,
      summary: draft.summary.trim(),
      ...given,
      dueDate: given.dueDate ?? (draft.more.dueDate || null),
      points: given.points ?? numberOf(draft.more.points),
      ...(needsLabels ? {} : { labels: draft.more.labels }),
      description,
      assigneeId: assignee || null,
      priority: Number(priority),
      parentId: request?.parent ?? (isIssue && draft.more.epic !== '' ? Number(draft.more.epic) : undefined),
      sprintId: isIssue && sprint !== '' ? Number(sprint) : undefined,
      statusId: request?.status,
      ...(draft.security === null ? {} : { securityId: draft.security === '' ? null : Number(draft.security) }),
    }
    const missing = missingIn(needs, { ...issue, labels: [...issue.labels, ...(start?.labels ?? [])] })
    if (missing.length > 0) {
      const names = missing.map((need) => options.fields.find((field) => `field:${field.id}` === need)?.name ?? t(`prj.layout.${need}`))
      return setError(t('prj.layout.first', { list: names.join(', ') }))
    }
    setBusy(true)
    setLost('')
    const { data, errors } = await call('post', post(`/${project.key}/issues`), { issue })
    setBusy(false)
    const first = refusal(errors)
    if (first !== undefined) return setError(first)
    const { id, key } = data as { id: number; key: string }
    const { files } = draft.more
    setMade({ key, project: project.key })
    if (another) {
      setError('')
      setDraft({ ...draft, summary: '', description: null, extra: NO_EXTRA, more: { ...draft.more, files: [] } })
      setRound(round + 1)
    } else close()
    if (files.length === 0) return void visit('get', get(back as `/${string}/board`))
    const [refused = ''] = Object.values(await visit('post', post(`/issues/${id}/attachments`), { back }, { files }))
    setLost(refused)
    if (refused !== '') void visit('get', get(back as `/${string}/board`))
  }
  const said = made === null ? null : <Toast key={made.key} message={[t('prj.issue.created', { key: made.key }), lost].filter(Boolean).join('. ')} action={t('prj.issue.view')} onAction={() => void visit('get', issueAddress(made.project, made.key))} />
  if (!project) return null
  return (
    <>
      {said}
      <Dialog title={t('prj.issue.create')} open={request !== null} onClose={leave}>
        <Hotkey keys="mod+enter" label={t('prj.create')} onPress={() => { if (draft.summary.trim() !== '') void submit() }} />
        <Form error={error} onSubmit={() => void submit()}>
          <TextField key={`summary${round}`} label={t('prj.field.summary')} required autoFocus={round > 0} maxLength={255} value={draft.summary} onChange={(summary) => change({ summary })} />
          {isWriting ? <Rich key={`text${round}-${template === null ? 0 : chosen?.id}`} label={t('prj.description')} placeholder={t('prj.rich.placeholder')} value={description} projectKey={project.key} onChange={(description) => change({ description })} /> : <Row gap={2}><Button variant="text" onPress={() => setWriting(true)}>{t('prj.description.empty')}</Button></Row>}
          <Select label={t('prj.field.project')} value={project.key} options={writable.map((entry) => ({ value: entry.key, label: `${entry.name} (${entry.key})` }))} onChange={(value) => change({ project: value, type: '', assignee: null, security: null, extra: NO_EXTRA, more: NO_MORE })} />
          <Select label={t('prj.field.type')} value={String(chosen?.id ?? '')} options={types.map((type) => ({ value: String(type.id), label: type.name }))} onChange={(value) => change({ type: value, extra: NO_EXTRA })} />
          <Select label={t('prj.field.priority')} value={priority} options={PRIORITIES.map((entry) => ({ value: String(entry.value), label: t(entry.key) }))} onChange={(value) => change({ priority: value })} />
          <Select label={t('prj.field.assignee')} search value={assignee} options={[{ value: '', label: t('prj.unassigned') }, ...people.map((person) => ({ value: person.id, label: person.name, mark: { kind: 'avatar', name: person.name } as const }))]} onChange={(assignee) => change({ assignee })} />
          {options.security.length > 0 && (chosen?.level ?? 1) < 2 ? <Select label={t('prj.field.security')} value={draft.security ?? standard} options={securityOptions(options.security, t)} onChange={(security) => change({ security })} /> : null}
          <Needed fields={firstFields(chosen?.layout)} needs={needs} {...own} />
          <CreateMore key={round} more={draft.more} sprint={sprint} sprints={isIssue && project.kind === 'scrum' ? options.sprints : null} epics={isIssue && request?.parent === undefined ? options.epics : null} labels={needsLabels ? null : options.labels} needs={needs} onChange={(more) => change({ more })}><Needed fields={furtherFields(chosen?.layout, options)} {...own} /></CreateMore>
          <Buttons label={t('prj.create')} disabled={busy || !chosen} onClose={close}><Checkbox label={t('prj.issue.another')} checked={another} onChange={setAnother} /></Buttons>
        </Form>
      </Dialog>
    </>
  )
}
