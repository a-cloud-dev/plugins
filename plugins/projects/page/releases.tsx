import { Button, Callout, DateField, Dialog, Empty, Form, List, ListItem, Menu, Row, Spacer, Switch, TextField, useState, type Mark } from '@a-cloud/ui'
import { Buttons } from './ask.tsx'
import { useAct, useTurn } from './act.ts'
import { listAddress } from './address.ts'
import type { IssueRequest } from './create-issue.tsx'
import { get, post } from './generated.ts'
import { ProjectHeader } from './header.tsx'
import { dateOf, ROLE, useText } from './model.ts'
import { Shell } from './shell.tsx'
import type { Frame, ProjectView, Release } from './types.ts'

type Save = (change: object) => Promise<boolean>

function ReleaseDialog({ release, error, onSave, onDelete, onClose }: { release: Release | null; error: string; onSave: Save; onDelete: () => void; onClose: () => void }) {
  const t = useText()
  const [draft, setDraft] = useState({ name: release?.name ?? '', startDate: release?.startDate ?? '', releaseDate: release?.releaseDate ?? '', description: release?.description ?? '' })
  const set = (changes: Partial<typeof draft>) => setDraft({ ...draft, ...changes })
  const submit = async () => {
    const dates = { startDate: draft.startDate || null, releaseDate: draft.releaseDate || null }
    const change = release ? { action: 'updateVersion', id: release.id, name: draft.name, description: draft.description, ...dates } : { action: 'addVersion', name: draft.name, ...dates, description: draft.description }
    if (await onSave(change)) onClose()
  }
  const more = async (id: string) => {
    if (id === 'delete') return onDelete()
    if (release && (await onSave({ action: 'archiveVersion', id: release.id, archived: !release.archived }))) onClose()
  }
  return (
    <Dialog title={t(release ? 'prj.release.edit' : 'prj.release.new')} open onClose={onClose}>
      <Form error={error} onSubmit={() => void submit()}>
        <TextField label={t('prj.release.name')} required autoFocus maxLength={60} value={draft.name} onChange={(name) => set({ name })} />
        <DateField label={t('prj.release.start')} value={draft.startDate} onChange={(startDate) => set({ startDate })} />
        <DateField label={t('prj.release.date')} value={draft.releaseDate} onChange={(releaseDate) => set({ releaseDate })} />
        <TextField label={t('prj.release.description')} multiline maxLength={1000} value={draft.description} onChange={(description) => set({ description })} />
        <Buttons label={t('prj.save')} disabled={draft.name.trim() === ''} onClose={onClose}>
          {release ? <Menu label={t('prj.more')} icon="more" items={[{ id: 'archive', icon: 'package', label: t(release.archived ? 'prj.release.unarchive' : 'prj.release.archive') }, { id: 'delete', icon: 'trash', label: t('prj.delete'), danger: true }]} onChoose={(id) => void more(id)} /> : null}
        </Buttons>
      </Form>
    </Dialog>
  )
}

export function ProjectReleases({ frame, project, releases }: { frame: Frame; project: ProjectView; releases: Release[] }) {
  const t = useText()
  const visit = useTurn()
  const { act, error } = useAct()
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const [editing, setEditing] = useState<{ release: Release | null } | null>(null)
  const [dropping, setDropping] = useState<Release | null>(null)
  const [archived, setArchived] = useState(false)
  const back = get(`/${project.key}/releases`)
  const isAdmin = project.role >= ROLE.admin
  const visible = releases.filter((release) => archived || !release.archived)
  const change: Save = (body) => act('post', post(`/${project.key}/config`), { change: body, back })
  const choose = (release: Release, id: string) => {
    if (id === 'edit') setEditing({ release })
    if (id === 'release') void change({ action: 'releaseVersion', id: release.id, released: !release.released })
  }
  const actions = (release: Release) => [
    { id: 'release', icon: 'rocket', label: `${t(release.released ? 'prj.version.unrelease' : 'prj.version.release')}: ${release.name}`, pressed: release.released } as const,
    { id: 'edit', icon: 'edit', label: `${t('prj.release.edit')}: ${release.name}` } as const,
  ]
  const progress = (release: Release) => t('prj.release.progress', { done: release.done, total: release.total })
  const trailing = (release: Release): Mark[] => [
    { kind: 'progress', value: release.total === 0 ? 0 : release.done / release.total, label: progress(release) },
    ...(release.archived || release.released ? [{ kind: 'chip', label: t(release.archived ? 'prj.release.archived' : 'prj.release.released'), signal: release.released ? 'green' : 'gray' } as const] : []),
  ]
  const create = isAdmin ? <Button variant="filled" onPress={() => setEditing({ release: null })}>{t('prj.release.new')}</Button> : null
  return (
    <Shell frame={frame} title={project.name} active="releases" back={back} current={project} creating={creating} onCreating={setCreating}>
      <ProjectHeader project={project} active="releases" back={back} />
      <Row gap={3}>
        <Spacer />
        <Switch label={t('prj.release.showArchived')} checked={archived} onChange={setArchived} />
        {create}
      </Row>
      {error === '' ? null : <Callout tone="danger">{error}</Callout>}
      {visible.length === 0 ? (
        <Empty icon="package" title={t('prj.release.empty')} body={t('prj.release.emptyBody')} />
      ) : (
        <List label={t('prj.tab.releases')}>
          {visible.map((release) => (
            <ListItem
              key={release.id}
              title={release.name}
              description={[progress(release), ...(release.releaseDate === null ? [] : [t('prj.release.due', { date: dateOf(release.releaseDate, t) })]), ...(release.description === '' ? [] : [release.description.slice(0, 300)])].join(' · ')}
              trailing={trailing(release)}
              onPress={() => void visit('get', listAddress(`/${project.key}/issues`, { q: `fixVersion = "${release.name.replaceAll('"', '')}"` }))}
              actions={isAdmin ? actions(release) : undefined}
              onAction={(id) => choose(release, id)}
            />
          ))}
        </List>
      )}
      {editing ? <ReleaseDialog release={editing.release} error={error} onSave={change} onDelete={() => { setDropping(editing.release); setEditing(null) }} onClose={() => setEditing(null)} /> : null}
      <Dialog title={`${t('prj.delete')}: ${dropping?.name ?? ''}`} description={t('prj.release.deleteHint')} open={dropping !== null} onClose={() => setDropping(null)}>
        <Buttons label={t('prj.delete')} danger onYes={() => { if (dropping) void change({ action: 'deleteVersion', id: dropping.id }); setDropping(null) }} onClose={() => setDropping(null)} />
      </Dialog>
    </Shell>
  )
}
