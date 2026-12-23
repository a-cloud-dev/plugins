import { Button, Checkbox, Dialog, Form, Row, Select, TextField, Toast, useCall, useEffect, useRemember, useState } from '@a-cloud/ui'
import { useTurn } from './act.ts'
import { get, post } from './generated.ts'
import { PRIORITIES, ROLE, useText } from './model.ts'
import { Rich } from './rich.tsx'
import type { Doc, IssueType, Person, ProjectView } from './types.ts'

export type Child = { parent: number; childLevel: number }
export type IssueRequest = { parent?: number; childLevel?: number; status?: number; sprint?: number; project?: string }

type CreateIssueProps = {
  request: IssueRequest | null
  projects: ProjectView[]
  current?: ProjectView
  back: string
  onClose: () => void
}

const DEFAULT_PRIORITY = '3'
const EMPTY = { project: '', type: '', priority: DEFAULT_PRIORITY, summary: '', assignee: '', description: null as Doc | null }

type Options = { types: IssueType[]; people: Person[] }

const NOTHING: Options = { types: [], people: [] }
const known = new Map<string, Options>()

function useOptions(project: string, isOpen: boolean): Options {
  const call = useCall()
  const [, setLoads] = useState(0)
  useEffect(() => {
    if (project === '' || (!isOpen && known.has(project))) return
    void call('get', get(`/options/${project}`)).then(({ data }) => {
      if (data !== undefined) known.set(project, data as Options)
      setLoads((loads) => loads + 1)
    })
  }, [project, isOpen])
  return known.get(project) ?? NOTHING
}

export function CreateIssue({ request, projects, current, back, onClose }: CreateIssueProps) {
  const t = useText()
  const visit = useTurn()
  const call = useCall()
  const [made, setMade] = useState('')
  const [round, setRound] = useState(0)
  const [draft, setDraft] = useState(EMPTY)
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const [another, setAnother] = useRemember(false, 'create-another')
  const writable = projects.filter((project) => project.role >= ROLE.member && !project.archived)
  const wanted = draft.project || request?.project || current?.key || ''
  const project = writable.find((entry) => entry.key === wanted) ?? writable[0]
  const { types: all, people } = useOptions(project?.key ?? '', request !== null)
  const types = all.filter((type) => (request?.childLevel === undefined ? type.level < 2 : type.level === request.childLevel))
  const chosen = types.find((type) => String(type.id) === draft.type) ?? types.find((type) => type.name === 'Task') ?? types[0]
  const change = (changes: Partial<typeof EMPTY>) => setDraft({ ...draft, ...changes })
  const close = () => {
    setDraft(EMPTY)
    setError('')
    onClose()
  }
  const submit = async () => {
    if (!chosen || !project || busy) return
    setBusy(true)
    const issue = {
      typeId: chosen.id,
      summary: draft.summary.trim(),
      description: draft.description,
      assigneeId: draft.assignee || null,
      priority: Number(draft.priority),
      parentId: request?.parent,
      sprintId: request?.sprint,
      statusId: request?.status,
    }
    const { data, errors } = await call('post', post(`/${project.key}/issues`), { issue })
    setBusy(false)
    const first = Object.values(errors)[0]
    if (first !== undefined) return setError(first)
    setMade((data as { key: string }).key)
    if (another) {
      setError('')
      setDraft({ ...draft, summary: '', description: null })
      setRound(round + 1)
    } else close()
    void visit('get', get(back as `/${string}/board`))
  }
  const said = made === '' ? null : <Toast key={made} message={t('prj.issue.created', { key: made })} />
  if (!project) {
    return (
      <Dialog title={t('prj.issue.noProject.title')} description={t('prj.issue.noProject.body')} open={request !== null} onClose={close}>
        <Row gap={2} align="end">
          <Button variant="filled" onPress={() => { close(); void visit('get', get('/directory')) }}>{t('prj.nav.allProjects')}</Button>
        </Row>
      </Dialog>
    )
  }
  return (
    <>
      {said}
      <Dialog title={t('prj.issue.create')} open={request !== null} onClose={close}>
        <Form error={error} onSubmit={() => void submit()}>
          <TextField key={`summary${round}`} label={t('prj.field.summary')} required autoFocus maxLength={255} value={draft.summary} onChange={(summary) => change({ summary })} />
          <Rich key={`text${round}`} label={t('prj.description')} placeholder={t('prj.rich.placeholder')} value={draft.description} projectKey={project.key} onChange={(description) => change({ description })} />
          <Select label={t('prj.field.project')} value={project.key} options={writable.map((entry) => ({ value: entry.key, label: `${entry.name} (${entry.key})` }))} onChange={(value) => change({ project: value, type: '', assignee: '' })} />
          <Select label={t('prj.field.type')} value={String(chosen?.id ?? '')} options={types.map((type) => ({ value: String(type.id), label: type.name }))} onChange={(value) => change({ type: value })} />
          <Select label={t('prj.field.priority')} value={draft.priority} options={PRIORITIES.map((entry) => ({ value: String(entry.value), label: t(entry.key) }))} onChange={(value) => change({ priority: value })} />
          <Select label={t('prj.field.assignee')} search value={draft.assignee} options={[{ value: '', label: t('prj.unassigned') }, ...people.map((person) => ({ value: person.id, label: person.name, mark: { kind: 'avatar', name: person.name } as const }))]} onChange={(assignee) => change({ assignee })} />
          <Row gap={2} align="end">
            <Checkbox label={t('prj.issue.another')} checked={another} onChange={setAnother} />
            <Button variant="text" onPress={close}>{t('prj.cancel')}</Button>
            <Button type="submit" variant="filled" disabled={busy || !chosen}>{t('prj.create')}</Button>
          </Row>
        </Form>
      </Dialog>
    </>
  )
}
