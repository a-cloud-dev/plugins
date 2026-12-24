import { Button, Callout, Empty, List, Row, Spacer, Switch, useState } from '@a-cloud/ui'
import { useAct } from './act.ts'
import type { IssueRequest } from './create-issue.tsx'
import { get, post, put } from './generated.ts'
import { ProjectHeader } from './header.tsx'
import { ROLE, useText } from './model.ts'
import { Shell } from './shell.tsx'
import { DropRelease, ReleaseDialog, type Save } from './release-dialog.tsx'
import { PublishDialog } from './release-publish.tsx'
import { ReleaseRow } from './release-row.tsx'
import type { Frame, Person, ProjectView, Release } from './types.ts'
import { WebLinkDialog } from './web-links.tsx'

export function ProjectReleases({ frame, project, releases, people }: { frame: Frame; project: ProjectView; releases: Release[]; people: Person[] }) {
  const t = useText()
  const { act, error } = useAct()
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const [editing, setEditing] = useState<{ release: Release | null } | null>(null)
  const [linking, setLinking] = useState<number | null>(null)
  const [publishing, setPublishing] = useState<Release | null>(null)
  const [dropping, setDropping] = useState<Release | null>(null)
  const [archived, setArchived] = useState(false)
  const back = get(`/${project.key}/releases`)
  const isAdmin = project.role >= ROLE.admin
  const visible = releases.filter((release) => archived || !release.archived)
  const change: Save = (body) => act('post', post(`/${project.key}/config`), { change: body, back })
  const decide = (release: Release, state: string) => void act('put', put(`/${project.key}/releases/${release.id}/approval`), { state, back })
  const create = isAdmin ? <Button variant="filled" onPress={() => setEditing({ release: null })}>{t('prj.release.new')}</Button> : null
  const linked = releases.find((release) => release.id === linking)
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
              onRelease={isAdmin ? () => (release.released ? void change({ action: 'releaseVersion', id: release.id, released: false }) : setPublishing(release)) : undefined}
              onLinks={isAdmin || release.links.length > 0 ? () => setLinking(release.id) : undefined}
              onDecide={(state) => decide(release, state)}
            />
          ))}
        </List>
      )}
      {linked ? <WebLinkDialog title={`${t('prj.web.links')}: ${linked.name}`} place={{ version: linked.id }} links={linked.links} mayEdit={isAdmin} back={back} onClose={() => setLinking(null)} /> : null}
      {editing ? <ReleaseDialog people={people} release={editing.release} error={error} onSave={change} onDelete={() => { setDropping(editing.release); setEditing(null) }} onClose={() => setEditing(null)} /> : null}
      {publishing ? <PublishDialog release={publishing} others={releases.filter(({ id, released, archived }) => id !== publishing.id && !released && !archived)} error={error} onSave={change} onClose={() => setPublishing(null)} /> : null}
      {dropping ? <DropRelease release={dropping} onSave={change} onClose={() => setDropping(null)} /> : null}
    </Shell>
  )
}
