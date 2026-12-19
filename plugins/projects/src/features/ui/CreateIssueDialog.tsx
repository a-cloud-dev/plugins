import { useState } from 'react'
import type { DocNode, ProjectConfigView, ProjectView } from '@/types/api'
import { Button } from '@/ui/Button'
import { Dialog, DialogActions } from '@/ui/Dialog'
import { Empty } from '@/ui/Empty'
import { TextareaField, TextField } from '@/ui/Fields'
import { Select } from '@/ui/kit'
import { notify } from '@/ui/hooks/snackbar'
import { useLoadOnChange } from '@/ui/hooks/useLoadOnChange'
import { projectsApi } from '../data/projectsApi'
import { useProjectsT } from '../messages'
import { act, attempt } from '../model/act'
import { PRIORITIES, mayEdit } from '../model/meta'
import { closeCreate, type CreateRequest } from '../state/create'

type Draft = { project?: number; type?: number; priority: string; summary?: string; description?: string; busy: boolean; loaded: ProjectConfigView | null }

type Props = { request: NonNullable<CreateRequest>; projects: ProjectView[]; current: ProjectView | null; config: ProjectConfigView | null }

const URL_PART = /(https?:\/\/[^\s]+)/g

function textToDoc(text: string): DocNode | undefined {
  const lines = text.trim().split(/\n+/).map((line) => line.trim()).filter(Boolean)
  if (lines.length === 0) return undefined
  return {
    type: 'doc',
    content: lines.map((line) => ({
      type: 'paragraph',
      content: line
        .split(URL_PART)
        .filter(Boolean)
        .map((part) => (part.startsWith('http://') || part.startsWith('https://') ? { type: 'text', text: part, marks: [{ type: 'link', attrs: { href: part } }] } : { type: 'text', text: part })),
    })),
  }
}

export function CreateIssueDialog({ request, projects, current, config }: Props) {
  const t = useProjectsT()
  const writable = projects.filter((project) => mayEdit(project.role) && !project.archived)
  const [draft, setDraft] = useState<Draft>({ priority: '3', busy: false, loaded: null })
  const summary = draft.summary ?? request.summary ?? ''
  const description = draft.description ?? request.description ?? ''
  const { priority, busy } = draft
  const projectId = draft.project ?? request.project ?? current?.id ?? writable[0]?.id ?? 0
  const typeId = draft.type ?? null
  const ready = projectId === current?.id && config ? config : draft.loaded
  useLoadOnChange(String(projectId), () => {
    if (projectId === 0 || (projectId === current?.id && config)) return
    void attempt(() => projectsApi.config(projectId)).then((next) => setDraft((state) => ({ ...state, loaded: next })))
  })
  const types = (ready?.types ?? []).filter((type) => type.level > 0 || request.parent === null)
  const chosen = types.find((type) => type.id === typeId) ?? types.find((type) => type.name === 'Task') ?? types[0]
  const project = writable.find((entry) => entry.id === projectId)
  const submit = async () => {
    if (!chosen || summary.trim() === '') return
    setDraft({ ...draft, busy: true })
    const created = await act(() =>
      projectsApi.createIssue(projectId, {
        typeId: chosen.id,
        summary: summary.trim(),
        description: textToDoc(description),
        priority: Number(priority),
        parentId: request.parent ?? undefined,
        sprintId: request.sprint ?? undefined,
        statusId: request.status ?? undefined,
        labels: [],
        componentIds: [],
        versionIds: [],
      }),
    )
    setDraft((state) => ({ ...state, busy: false }))
    if (created) {
      closeCreate()
      notify(t('prj.issue.created', { key: created.key }))
    }
  }
  if (writable.length === 0) {
    return (
      <Dialog open onOpenChange={(next) => (next ? undefined : closeCreate())} title={t('prj.issue.create')} width={460}>
        <Empty layout="note" title={t('prj.issue.noProject.title')} body={t('prj.issue.noProject.body')} action={<Button variant="filled" href="/projects/directory" onClick={closeCreate}>{t('prj.project.create')}</Button>} />
      </Dialog>
    )
  }
  return (
    <Dialog open onOpenChange={(next) => (next ? undefined : closeCreate())} title={t('prj.issue.create')} width={560}>
      <form
        onSubmit={(event) => {
          event.preventDefault()
          void submit()
        }}
      >
        <div className="grid gap-4 pt-1">
          <Select field width={512} label={t('prj.field.project')} value={String(projectId)} options={writable.map((entry) => ({ value: String(entry.id), label: `${entry.name} (${entry.key})`, text: entry.name }))} onChange={(value) => setDraft({ ...draft, project: Number(value), type: undefined, loaded: null })} />
          <div className="grid grid-cols-2 gap-4">
            <Select field width={248} label={t('prj.field.type')} value={String(chosen?.id ?? '')} options={types.map((type) => ({ value: String(type.id), label: type.name, text: type.name }))} onChange={(value) => setDraft({ ...draft, type: Number(value) })} />
            <Select field width={248} label={t('prj.field.priority')} value={priority} options={PRIORITIES.map((p) => ({ value: String(p.value), label: t(p.key), text: t(p.key) }))} onChange={(value) => setDraft({ ...draft, priority: value })} />
          </div>
          <TextField label={t('prj.field.summary')} value={summary} autoFocus onChange={(event) => setDraft({ ...draft, summary: event.target.value })} />
          <TextareaField label={t('prj.description')} rows={3} value={description} onChange={(event) => setDraft({ ...draft, description: event.target.value })} />
        </div>
        <DialogActions>
          <Button variant="quiet" onClick={closeCreate}>{t('prj.cancel')}</Button>
          <Button variant="filled" type="submit" disabled={busy || summary.trim() === '' || !chosen || !project}>{t('prj.create')}</Button>
        </DialogActions>
      </form>
    </Dialog>
  )
}
