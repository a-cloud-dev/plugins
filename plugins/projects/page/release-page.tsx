import { Button, Callout, Crumbs, IconButton, Row, Section, Spacer, Stack, StatusChip, Text, useState } from '@a-cloud/ui'
import { useAct } from './act.ts'
import { listAddress } from './address.ts'
import type { IssueRequest } from './create-issue.tsx'
import { get, post } from './generated.ts'
import { ProjectHeader } from './header.tsx'
import { IssueLines } from './issue-lines.tsx'
import { dateOf, dayOf, ROLE, usePlural, useText } from './model.ts'
import { DropRelease, ReleaseDialog, type Save } from './release-dialog.tsx'
import { ReleaseNotes } from './release-notes.tsx'
import { PublishDialog } from './release-publish.tsx'
import { Shell } from './shell.tsx'
import type { Frame, IssueRow, Names, Person, ProjectView, ReleaseHub } from './types.ts'

const MOST = 500

type PageProps = { frame: Frame; project: ProjectView; hub: ReleaseHub; names: Names; others: { id: number; name: string }[]; people: Person[] }

function Warnings({ hub, project }: { hub: ReleaseHub; project: ProjectView }) {
  const t = useText()
  const plural = usePlural()
  const { release, openPulls, failedBuilds } = hub
  const isLate = !release.released && release.releaseDate !== null && release.releaseDate < dayOf(Date.now() / 1000)
  const to = (query: string) => listAddress(`/${project.key}/issues`, { q: `fixVersion = "${release.name.replaceAll('"', '')}" AND statusCategory = Done AND ${query}` })
  const found = (text: string, query: string) => (
    <Callout tone="warning">
      <Row gap={2}><Text>{text}</Text><Spacer /><Button variant="text" to={to(query)}>{t('prj.publish.show')}</Button></Row>
    </Callout>
  )
  return (
    <>
      {isLate ? <Callout tone="warning">{t('prj.publish.late', { date: dateOf(release.releaseDate ?? '', t) })}</Callout> : null}
      {openPulls === 0 ? null : found(plural('prj.publish.pulls', openPulls), 'pullRequest in (open, draft)')}
      {failedBuilds === 0 ? null : found(plural('prj.publish.failed', failedBuilds), 'build = failed')}
    </>
  )
}

function Lines({ title, hint, count, issues, names }: { title: string; hint?: string; count: number; issues: IssueRow[]; names: Names }) {
  if (issues.length === 0) return null
  return <Section title={`${title} (${count})`} {...(hint ? { hint } : {})}><IssueLines label={title} issues={issues} names={names} checked={[]} /></Section>
}

export function ProjectRelease({ frame, project, hub, names, others, people }: PageProps) {
  const t = useText()
  const { act, error } = useAct()
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const [asking, setAsking] = useState<'publish' | 'edit' | 'drop' | null>(null)
  const { release, issues, slipped } = hub
  const list = get(`/${project.key}/releases`)
  const back = get(`/${project.key}/releases/${release.id}`)
  const isAdmin = project.role >= ROLE.admin
  const saved = (to: string): Save => (change) => act('post', post(`/${project.key}/config`), { change, back: to })
  const facts = [
    release.total === 0 ? t('prj.release.noIssues') : t('prj.release.progress', { done: release.done, total: release.total }),
    release.releaseDate === null ? '' : `${t('prj.release.date')}: ${dateOf(release.releaseDate, t)}`,
    release.driver === null ? '' : `${t('prj.release.driver')}: ${release.driver}`,
    release.approvers.length === 0 ? '' : t('prj.release.approvals', { done: release.approvers.filter((entry) => entry.state === 'approved').length, total: release.approvers.length }),
  ].filter(Boolean).join(' · ')
  return (
    <Shell frame={frame} title={`${release.name} · ${project.name}`} active="releases" back={back} current={project} creating={creating} onCreating={setCreating}>
      <ProjectHeader project={project} active="releases" back={back} />
      <Row gap={2}>
        <Crumbs label={t('prj.issue.path')} items={[{ label: t('prj.tab.releases'), to: list }, { label: release.name }]} />
        {release.released ? <StatusChip label={t('prj.release.released')} signal="green" /> : null}
        {release.archived ? <StatusChip label={t('prj.release.archived')} signal="gray" /> : null}
        <Spacer />
        {isAdmin ? <IconButton icon="edit" label={t('prj.release.edit')} onPress={() => setAsking('edit')} /> : null}
        {isAdmin && release.released ? <Button variant="outlined" onPress={() => void saved(back)({ action: 'releaseVersion', id: release.id, released: false })}>{t('prj.version.unrelease')}</Button> : null}
        {isAdmin && !release.released && !release.archived ? <Button variant="filled" onPress={() => setAsking('publish')}>{t('prj.version.release')}</Button> : null}
      </Row>
      <Text tone="muted">{facts}</Text>
      {release.description === '' ? null : <Text>{release.description}</Text>}
      {error === '' || asking !== null ? null : <Callout tone="danger">{error}</Callout>}
      <Warnings hub={hub} project={project} />
      {issues.length < MOST ? null : <Callout>{t('prj.publish.cut')}</Callout>}
      <Stack gap={4}>
        <Lines title={t('prj.publish.undone')} count={release.total - release.done} issues={issues.filter((issue) => !issue.resolved)} names={names} />
        <Lines title={t('prj.publish.done')} count={release.done} issues={issues.filter((issue) => issue.resolved)} names={names} />
        <Lines title={t('prj.publish.slipped')} count={slipped.length} hint={t('prj.publish.slippedHint')} issues={slipped} names={names} />
        <ReleaseNotes name={release.name} issues={issues} names={names} />
      </Stack>
      {asking === 'publish' ? <PublishDialog release={release} others={others} error={error} onSave={saved(back)} onClose={() => setAsking(null)} /> : null}
      {asking === 'edit' ? <ReleaseDialog people={people} release={release} error={error} onSave={saved(back)} onDelete={() => setAsking('drop')} onClose={() => setAsking(null)} /> : null}
      {asking === 'drop' ? <DropRelease release={release} onSave={saved(list)} onClose={() => setAsking(null)} /> : null}
    </Shell>
  )
}
