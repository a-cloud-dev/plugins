import { Button, Dialog, Form, Row, Select, Text, TextField, Toast, useCall, useEffect, useState, useVisit } from '@a-cloud/ui'
import { textToDoc } from './doc.ts'
import { get, post } from './generated.ts'
import { PRIORITIES, ROLE, useText } from './model.ts'
import type { IssueType, ProjectView } from './types.ts'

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
const EMPTY = { project: '', type: '', priority: DEFAULT_PRIORITY, summary: '', description: '' }

function useTypes(project: string): IssueType[] {
  const call = useCall()
  const [loaded, setLoaded] = useState<{ project: string; types: IssueType[] }>({ project: '', types: [] })
  useEffect(() => {
    if (project === '') return
    void call('get', get(`/options/${project}`)).then(({ data }) => setLoaded({ project, types: (data as IssueType[] | undefined) ?? [] }))
  }, [project])
  return loaded.project === project ? loaded.types : []
}

export function CreateIssue({ request, projects, current, back, onClose }: CreateIssueProps) {
  const t = useText()
  const visit = useVisit()
  const call = useCall()
  const [made, setMade] = useState('')
  const [draft, setDraft] = useState(EMPTY)
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const writable = projects.filter((project) => project.role >= ROLE.member && !project.archived)
  const wanted = draft.project || request?.project || current?.key || ''
  const project = writable.find((entry) => entry.key === wanted) ?? writable[0]
  const all = useTypes(request === null ? '' : (project?.key ?? ''))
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
      description: textToDoc(draft.description),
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
    close()
    void visit('get', get(back as `/${string}/board`))
  }
  const said = made === '' ? null : <Toast message={t('prj.issue.created', { key: made })} />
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
          <Select label={t('prj.field.project')} value={project.key} options={writable.map((entry) => ({ value: entry.key, label: `${entry.name} (${entry.key})` }))} onChange={(value) => change({ project: value, type: '' })} />
          <Select label={t('prj.field.type')} value={String(chosen?.id ?? '')} options={types.map((type) => ({ value: String(type.id), label: type.name }))} onChange={(value) => change({ type: value })} />
          <Select label={t('prj.field.priority')} value={draft.priority} options={PRIORITIES.map((entry) => ({ value: String(entry.value), label: t(entry.key) }))} onChange={(value) => change({ priority: value })} />
          <TextField label={t('prj.field.summary')} required autoFocus maxLength={255} value={draft.summary} onChange={(summary) => change({ summary })} />
          <TextField label={t('prj.description')} multiline value={draft.description} onChange={(description) => change({ description })} />
          {types.length === 0 ? <Text tone="muted">…</Text> : null}
          <Row gap={2} align="end">
            <Button variant="text" onPress={close}>{t('prj.cancel')}</Button>
            <Button type="submit" variant="filled" disabled={busy || !chosen}>{t('prj.create')}</Button>
          </Row>
        </Form>
      </Dialog>
    </>
  )
}
