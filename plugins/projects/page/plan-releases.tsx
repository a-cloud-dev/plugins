import { Callout, Empty, List, Row, Section, Stack, Text, ToggleChip, useRemember, useState } from '@a-cloud/ui'
import { useAct } from './act.ts'
import type { IssueRequest } from './create-issue.tsx'
import { put } from './generated.ts'
import { dateOf, useText } from './model.ts'
import { planAddress, PlanHead } from './plan-head.tsx'
import { ReleaseRow } from './release-row.tsx'
import { Shell } from './shell.tsx'
import type { Frame, Release, SavedPlan } from './types.ts'

type Group = { name: string; releases: Release[] }

export function together(releases: Release[]): { shared: Group[]; single: Release[] } {
  const named = new Map<string, Release[]>()
  for (const release of releases) named.set(release.name.toLowerCase(), [...(named.get(release.name.toLowerCase()) ?? []), release])
  const groups = [...named.values()]
  return {
    shared: groups.filter((group) => group.length > 1).map((group) => ({ name: group[0]!.name, releases: group })),
    single: groups.filter((group) => group.length === 1).flat(),
  }
}

type PlanReleasesProps = { frame: Frame; projects: number[]; asked: string; plans: SavedPlan[]; releases: Release[] }

export function PlanReleases({ frame, projects, asked, plans, releases }: PlanReleasesProps) {
  const t = useText()
  const { act, error } = useAct()
  const [creating, setCreating] = useState<IssueRequest | null>(null)
  const [open, setOpen] = useRemember(true, 'plan.releases.open')
  const back = planAddress('releases', asked)
  const { shared, single } = together(releases.filter((release) => !release.archived && !(open && release.released)))
  const row = (release: Release, grouped: boolean) => {
    const project = frame.projects.find((entry) => entry.id === release.projectId)
    if (project === undefined) return null
    return <ReleaseRow key={release.id} release={release} project={project} within={project.name} grouped={grouped} me={frame.me} onDecide={(state) => void act('put', put(`/${project.key}/releases/${release.id}/approval`), { state, back })} />
  }
  const told = ({ releases: group }: Group) => {
    const sum = (of: 'done' | 'total') => group.reduce((all, release) => all + release[of], 0)
    const last = group.map((release) => release.releaseDate ?? '').sort().at(-1) ?? ''
    return [sum('total') === 0 ? t('prj.release.noIssues') : t('prj.release.progress', { done: sum('done'), total: sum('total') }), last === '' ? '' : t('prj.plan.lastDate', { date: dateOf(last, t) })].filter(Boolean).join(' · ')
  }
  return (
    <Shell frame={frame} title={t('prj.nav.plan')} active="plan" back={back} creating={creating} onCreating={setCreating}>
      <PlanHead active="releases" asked={asked} plans={plans} projects={frame.projects.filter((project) => projects.includes(project.id))} all={frame.projects} />
      <Stack gap={4}>
        <Row gap={2}>
          <ToggleChip label={t('prj.plan.unreleased')} pressed={open} onChange={setOpen} />
          {shared.length === 0 ? null : <Text tone="muted">{t('prj.plan.sharedHint')}</Text>}
        </Row>
        {error === '' ? null : <Callout tone="danger">{error}</Callout>}
        {shared.length + single.length === 0 ? <Empty icon="package" title={t('prj.plan.noReleases')} body={t('prj.release.emptyBody')} /> : null}
        {shared.map((group) => <Section key={group.name} title={group.name} hint={told(group)}><List label={group.name}>{group.releases.map((release) => row(release, true))}</List></Section>)}
        {single.length === 0 ? null : <Section title={t(shared.length === 0 ? 'prj.tab.releases' : 'prj.plan.oneProject')}><List label={t('prj.tab.releases')}>{single.map((release) => row(release, false))}</List></Section>}
      </Stack>
    </Shell>
  )
}
