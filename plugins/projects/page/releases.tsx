import { Button, Callout, DateField, Dialog, Empty, Form, List, ListItem, Row, Spacer, Switch, Text, TextField, useState, type Mark } from '@a-cloud/ui'
import { useAct, useTurn } from './act.ts'
import { listAddress } from './address.ts'
import type { IssueRequest } from './create-issue.tsx'
import { get, post } from './generated.ts'
import { ProjectHeader } from './header.tsx'
import { dateOf, ROLE, useText } from './model.ts'
import { Shell } from './shell.tsx'
import type { Frame, ProjectView, Release } from './types.ts'

type Save = (change: object) => Promise<boolean>

function ReleaseDialog({ release, error, onSave, onClose }: { release: Release | null; error: string; onSave: Save; onClose: () => void }) {
  const t = useText()
  const [draft, setDraft] = useState({ name: release?.name ?? '', startDate: release?.startDate ?? '', releaseDate: release?.releaseDate ?? '', description: release?.description ?? '' })
  const set = (changes: Partial<typeof draft>) => setDraft({ ...draft, ...changes })
  const submit = async () => {
    const dates = { startDate: draft.startDate || null, releaseDate: draft.releaseDate || null }
    const change = release ? { action: 'updateVersion', id: release.id, name: draft.name, description: draft.description, ...dates } : { action: 'addVersion', name: draft.name, ...dates, description: draft.description }
    if (await onSave(change)) onClose()
  }
  return (
    <Dialog title={t(release ? 'prj.release.edit' : 'prj.release.new')} open onClose={onClose}>
      <Form error={error} onSubmit={() => void submit()}>
        <TextField label={t('prj.release.name')} required autoFocus maxLength={60} value={draft.name} onChange={(name) => set({ name })} />
        <DateField label={t('prj.release.start')} value={draft.startDate} onChange={(startDate) => set({ startDate })} />
        <DateField label={t('prj.release.date')} value={draft.releaseDate} onChange={(releaseDate) => set({ releaseDate })} />
        <TextField label={t('prj.release.description')} multiline maxLength={1000} value={draft.description} onChange={(description) => set({ description })} />
        <Row gap={2} align="end">
          <Button variant="text" onPress={onClose}>{t('prj.cancel')}</Button>
          <Button type="submit" variant="filled" disabled={draft.name.trim() === ''}>{t('prj.save')}</Button>
        </Row>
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
    if (id === 'archive') void change({ action: 'archiveVersion', id: release.id, archived: !release.archived })
    if (id === 'delete') setDropping(release)
  }
  const actions = (release: Release) => [
    { id: 'release', icon: 'rocket', label: `${t(release.released ? 'prj.version.unrelease' : 'prj.version.release')}: ${release.name}`, pressed: release.released } as const,
    { id: 'edit', icon: 'edit', label: `${t('prj.release.edit')}: ${release.name}` } as const,
    { id: 'archive', icon: 'package', label: `${t(release.archived ? 'prj.release.unarchive' : 'prj.release.archive')}: ${release.name}`, pressed: release.archived } as const,
    { id: 'delete', icon: 'trash', label: `${t('prj.delete')}: ${release.name}`, danger: true } as const,
  ]
  const trailing = (release: Release): Mark[] => {
    const state = release.archived ? 'archived' : release.released ? 'released' : 'unreleased'
    const done = t('prj.release.progress', { done: release.done, total: release.total })
    return [{ kind: 'text', text: done, tone: 'muted' }, { kind: 'progress', value: release.total === 0 ? 0 : release.done / release.total, label: done }, { kind: 'chip', label: t(`prj.release.${state}`), signal: release.released ? 'green' : 'gray' }]
  }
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
              description={release.description.slice(0, 300) || undefined}
              meta={release.releaseDate === null ? undefined : t('prj.release.due', { date: dateOf(release.releaseDate, t) })}
              trailing={trailing(release)}
              onPress={() => void visit('get', listAddress(`/${project.key}/issues`, { q: `fixVersion = "${release.name.replaceAll('"', '')}"` }))}
              actions={isAdmin ? actions(release) : undefined}
              onAction={(id) => choose(release, id)}
            />
          ))}
        </List>
      )}
      {editing ? <ReleaseDialog release={editing.release} error={error} onSave={change} onClose={() => setEditing(null)} /> : null}
      <Dialog title={`${t('prj.delete')}: ${dropping?.name ?? ''}`} description={t('prj.release.deleteHint')} open={dropping !== null} onClose={() => setDropping(null)}>
        <Row gap={2} align="end">
          <Button variant="text" onPress={() => setDropping(null)}>{t('prj.cancel')}</Button>
          <Button variant="danger" onPress={() => { if (dropping) void change({ action: 'deleteVersion', id: dropping.id }); setDropping(null) }}>{t('prj.delete')}</Button>
        </Row>
      </Dialog>
    </Shell>
  )
}
