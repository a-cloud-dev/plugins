import { Button, Callout, Dialog, Empty, List, Row, Spacer, Switch, useState } from '@a-cloud/ui'
import { Buttons } from './ask.tsx'
import { useAct } from './act.ts'
import type { IssueRequest } from './create-issue.tsx'
import { get, post, put } from './generated.ts'
import { ProjectHeader } from './header.tsx'
import { ROLE, useText } from './model.ts'
import { Shell } from './shell.tsx'
import { ReleaseDialog, type Save } from './release-dialog.tsx'
import { ReleaseRow } from './release-row.tsx'
import type { Frame, Person, ProjectView, Release } from './types.ts'

export function ProjectReleases({ frame, project, releases, people }: { frame: Frame; project: ProjectView; releases: Release[]; people: Person[] }) {
  const t = useText()
  const { act, error } = useAct()
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const [editing, setEditing] = useState<{ release: Release | null } | null>(null)
  const [dropping, setDropping] = useState<Release | null>(null)
  const [archived, setArchived] = useState(false)
  const back = get(`/${project.key}/releases`)
  const isAdmin = project.role >= ROLE.admin
  const visible = releases.filter((release) => archived || !release.archived)
  const change: Save = (body) => act('post', post(`/${project.key}/config`), { change: body, back })
  const decide = (release: Release, state: string) => void act('put', put(`/${project.key}/releases/${release.id}/approval`), { state, back })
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
            <ReleaseRow
              key={release.id}
              release={release}
              project={project}
              me={frame.me}
              onEdit={isAdmin ? () => setEditing({ release }) : undefined}
              onRelease={isAdmin ? () => void change({ action: 'releaseVersion', id: release.id, released: !release.released }) : undefined}
              onDecide={(state) => decide(release, state)}
            />
          ))}
        </List>
      )}
      {editing ? <ReleaseDialog people={people} release={editing.release} error={error} onSave={change} onDelete={() => { setDropping(editing.release); setEditing(null) }} onClose={() => setEditing(null)} /> : null}
      <Dialog title={`${t('prj.delete')}: ${dropping?.name ?? ''}`} description={t('prj.release.deleteHint')} open={dropping !== null} onClose={() => setDropping(null)}>
        <Buttons label={t('prj.delete')} danger onYes={() => { if (dropping) void change({ action: 'deleteVersion', id: dropping.id }); setDropping(null) }} onClose={() => setDropping(null)} />
      </Dialog>
    </Shell>
  )
}
