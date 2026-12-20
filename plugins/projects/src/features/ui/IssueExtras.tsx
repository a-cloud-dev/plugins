import { useState } from 'react'
import type { IssueDetailView } from '@/types/api'
import { Button, IconButton } from '@/ui/Button'
import { Dialog, DialogActions } from '@/ui/Dialog'
import { TextField } from '@/ui/Fields'
import { RowButton, Select } from '@/ui/kit'
import { cn } from '@/ui/cn'
import { projectsApi } from '../data/projectsApi'
import { act } from '../model/act'
import { LINK_KINDS } from '../model/meta'
import { goTo, issueUrl } from '../model/nav'
import { useScope } from '../state/context'
import { openCreate } from '../state/create'
import { FileNodePicker } from '@/ui/FileNodePicker'
import { httpApi } from '@/http/client'
import { IssueKey, TypeIcon } from './Glyphs'
import { Icon } from '@/ui/Icon'
import { LockIcon, PaperclipIcon, PlusIcon, XIcon } from 'lucide-react'

function Section({ title, action, children }: { title: string; action?: React.ReactNode; children: React.ReactNode }) {
  return (
    <section className="grid grid-cols-1 gap-0.5">
      <div className="flex min-h-control items-center">
        <h3 className="flex-1 text-xs font-medium text-subtle">{title}</h3>
        {action}
      </div>
      {children}
    </section>
  )
}

async function searchFiles(query: string) {
  return (await httpApi.suggest(query)).entries.filter((entry) => !entry.isDir)
}

function LinkDialog({ issueId, onClose }: { issueId: number; onClose: () => void }) {
  const { t } = useScope()
  const [kind, setKind] = useState<string>('relates')
  const [key, setKey] = useState('')
  const submit = async () => {
    if (await act(() => projectsApi.link(issueId, { issue: key.trim().toUpperCase(), kind }))) onClose()
  }
  return (
    <Dialog open onOpenChange={(next) => (next ? undefined : onClose())} title={t('prj.link.add')} width={420}>
      <div className="grid gap-4">
        <Select field label={t('prj.link.kind')} value={kind} options={LINK_KINDS.map((k) => ({ value: k, label: t.by(`prj.link.${k}`), text: k }))} onChange={setKind} />
        <TextField label={t('prj.link.issue')} value={key} autoFocus onChange={(event) => setKey(event.target.value)} />
      </div>
      <DialogActions>
        <Button variant="text" onClick={onClose}>{t('prj.cancel')}</Button>
        <Button variant="filled" disabled={key.trim() === ''} onClick={() => void submit()}>{t('prj.add')}</Button>
      </DialogActions>
    </Dialog>
  )
}

export function IssueExtras({ detail }: { detail: IssueDetailView }) {
  const { t, project, lookup, canEdit } = useScope()
  const [linking, setLinking] = useState(false)
  const [attaching, setAttaching] = useState(false)
  const id = detail.issue.id
  const editable = canEdit && detail.mayEdit
  return (
    <div className="grid gap-4">
      {detail.subtasks.length > 0 || editable ? (
        <Section title={t('prj.subtasks')} action={editable ? <IconButton small icon={PlusIcon} label={t('prj.subtask.add')} onClick={() => openCreate({ project: project.id, parent: id })} /> : null}>
          {detail.subtasks.length > 0 ? (
            <div className="flex items-center gap-2 pb-1">
              <span className="h-1.5 flex-1 rounded-sm bg-muted"><span className="block h-1.5 rounded-sm bg-signal-green" style={{ width: `${(detail.subtasks.filter((task) => task.resolved).length / detail.subtasks.length) * 100}%` }} /></span>
              <span className="text-xs text-muted-foreground">{t('prj.release.progress', { done: detail.subtasks.filter((task) => task.resolved).length, total: detail.subtasks.length })}</span>
            </div>
          ) : null}
          {detail.subtasks.map((task) => (
            <RowButton key={task.id} onClick={() => goTo(issueUrl(project.key, task.key))}>
              <TypeIcon type={lookup.type(task.typeId)} size={14} />
              <IssueKey value={task.key} />
              <span className={cn('min-w-0 flex-1 truncate', task.resolved && 'text-muted-foreground line-through')}>{task.summary}</span>
              <span className="text-xs text-subtle">{lookup.status(task.statusId)?.name}</span>
            </RowButton>
          ))}
        </Section>
      ) : null}
      <Section title={t('prj.links')} action={editable ? <IconButton small icon={PlusIcon} label={t('prj.link.add')} onClick={() => setLinking(true)} /> : null}>
        {detail.links.length === 0 ? <p className="text-sm text-muted-foreground">{t('prj.link.none')}</p> : null}
        {detail.links.map((link) => (
          <div key={link.id} className="flex min-h-control items-center gap-2">
            <span className="w-28 shrink-0 text-sm text-muted-foreground">{t.by(`prj.link.${link.kind}${link.outward ? '' : '.in'}`)}</span>
            <RowButton className="flex-1" onClick={() => goTo(issueUrl(link.other.split('-')[0] ?? project.key, link.other))}>
              <IssueKey value={link.other} />
              <span className={cn('truncate', link.otherResolved && 'text-muted-foreground line-through')}>{link.otherSummary}</span>
            </RowButton>
            {editable ? <IconButton small icon={XIcon} label={t('prj.link.remove')} onClick={() => void act(() => projectsApi.unlink(link.id))} /> : null}
          </div>
        ))}
      </Section>
      <Section title={t('prj.attachments')} action={editable ? <IconButton small icon={PlusIcon} label={t('prj.attachment.add')} onClick={() => setAttaching(true)} /> : null}>
        {detail.attachments.length === 0 ? <p className="text-sm text-muted-foreground">{t('prj.attachment.none')}</p> : null}
        {detail.attachments.map((file) => (
          <div key={file.id} className="flex min-h-control items-center gap-2">
            <Icon icon={file.accessible ? PaperclipIcon : LockIcon} size={16} className="text-muted-foreground" />
            <span className={cn('min-w-0 flex-1 truncate text-sm', file.accessible ? 'text-foreground' : 'text-muted-foreground')}>{file.accessible ? file.name : t('prj.attachment.hidden')}</span>
            {file.accessible ? <Button variant="text" href={`/files/search?q=${encodeURIComponent(file.name ?? '')}&open=${file.nodeId}`}>{t('prj.attachment.open')}</Button> : null}
            {editable ? <IconButton small icon={XIcon} label={t('prj.attachment.remove')} onClick={() => void act(() => projectsApi.detach(file.id))} /> : null}
          </div>
        ))}
      </Section>
      {linking ? <LinkDialog issueId={id} onClose={() => setLinking(false)} /> : null}
      {attaching ? <FileNodePicker search={searchFiles} title={t('prj.attachment.add')} placeholder={t('prj.attachment.search')} emptyText={t('prj.attachment.noMatch')} onClose={() => setAttaching(false)} onPick={(entry) => { setAttaching(false); void act(() => projectsApi.attach(id, entry.id)) }} /> : null}
    </div>
  )
}
