import { AppHeader, NavAction, NavItem, NavSection, Page, Row, ToggleChip, useNarrow, useState, type ComponentProps } from '@a-cloud/ui'
import { Key, silence } from './key.tsx'
import { useTurn } from './act.ts'
import { listAddress } from './address.ts'
import { CommandMenu } from './command-menu.tsx'
import { useCommands } from './commands.ts'
import { useFinding, type Finding } from './finding.ts'
import { CreateIssue, type IssueRequest } from './create-issue.tsx'
import { CreateProject } from './create-project.tsx'
import { FirstProject } from './first-project.tsx'
import { get } from './generated.ts'
import { isTab } from './header.tsx'
import { isWritable, useText } from './model.ts'
import { projectHome } from './nav.ts'
import type { Frame, ProjectView } from './types.ts'
import { useIsUnsaved } from './unsaved.ts'

const NAV_PROJECTS = 6
const NAV_FILTERS = 12
const OVER_LISTS = ['work', 'plan', 'search', 'board', 'backlog', 'issues', 'calendar', 'roadmap']
const NEEDS_A_PROJECT = ['plan', 'time']

type ShellProps = {
  frame: Frame
  title: string
  active: string
  back: string
  current?: ProjectView
  finding?: Finding
  creating: IssueRequest | null
  onCreating: (request: IssueRequest | null) => void
  children?: ComponentProps<'Page'>['children']
}

export function Shell({ frame, title, active, back, current, finding, creating, onCreating, children }: ShellProps) {
  silence(!frame.keys)
  const t = useText()
  const visit = useTurn()
  const offers = useCommands(frame, () => onCreating({}))
  const search = useFinding(finding, offers, current?.key)
  const isNarrow = useNarrow()
  const isHidden = isNarrow && finding !== undefined && finding.value !== ''
  const [adding, setAdding] = useState(false)
  const isUnsaved = useIsUnsaved()
  const starred = frame.projects.filter((project) => project.starred)
  const tab = current && isTab(active) ? t(`prj.tab.${active}`) : ''
  const first = !frame.projects.some(isWritable)
  const canStart = !isNarrow || first || active.startsWith('filter') || OVER_LISTS.includes(active)
  const listed = starred.length > 0 ? starred : frame.projects.slice(0, NAV_PROJECTS)
  const isStart = frame.projects.length === 0 && NEEDS_A_PROJECT.includes(active)
  return (
    <Page title={title} tabTitle={tab === '' ? undefined : `${tab} · ${title}`} unsaved={isUnsaved} {...search}>
      {canStart ? <NavAction label={t(first ? 'prj.project.create' : 'prj.issue.create')} icon="plus" onPress={() => onCreating({})} /> : null}
      <NavSection>
        <NavItem label={t('prj.nav.work')} to={get('/')} icon="inbox" active={active === 'work'} />
        <NavItem label={t('prj.nav.plan')} to={get('/plan')} icon="calendar" active={active === 'plan'} />
        <NavItem label={t('prj.nav.goals')} to={get('/goals')} icon="flag" active={active === 'goals'} />
        <NavItem label={t('prj.nav.time')} to={get('/timesheet')} icon="clock" active={active === 'time'} />
        <NavItem label={t('prj.nav.dashboard')} to={get('/dashboard')} icon="chart" active={active === 'dashboard'} />
        <NavItem label={t('prj.nav.search')} to={get('/search')} icon="search" active={active === 'search'} />
      </NavSection>
      <NavSection title={t('prj.nav.projects')} action={t('prj.project.create')} onAction={() => setAdding(true)}>
        {listed.map((project) => (
          <NavItem key={project.id} label={project.name} to={projectHome(project)} colour={project.color} active={current?.id === project.id} />
        ))}
        <NavItem label={t('prj.nav.allProjects')} to={get('/directory')} icon="folder" active={active === 'directory'} />
      </NavSection>
      {frame.filters.length > 0 ? (
        <NavSection title={t('prj.nav.filters')}>
          {frame.filters.slice(0, NAV_FILTERS).map((filter) => (
            <NavItem key={filter.id} label={filter.name} to={listAddress('/search', { q: filter.query })} icon="filter" active={active === `filter${filter.id}`} />
          ))}
        </NavSection>
      ) : null}
      {isHidden ? <Row><ToggleChip label={`${t('prj.nav.searched')}: ${finding.value}`.slice(0, 60)} pressed onChange={() => finding.onEnter('')} /></Row> : null}
      {isStart ? <><AppHeader title={title} /><FirstProject onCreating={onCreating} /></> : children}
      <CommandMenu {...offers} />
      <Key keys="g w" label={t('prj.nav.work')} onPress={() => void visit('get', get('/'))} />
      <Key keys="g d" label={t('prj.nav.dashboard')} onPress={() => void visit('get', get('/dashboard'))} />
      <Key keys="g r" label={t('prj.nav.plan')} onPress={() => void visit('get', get('/plan'))} />
      <Key keys="g o" label={t('prj.nav.goals')} onPress={() => void visit('get', get('/goals'))} />
      <Key keys="g t" label={t('prj.nav.time')} onPress={() => void visit('get', get('/timesheet'))} />
      <Key keys="c" label={t('prj.issue.create')} onPress={() => onCreating({})} />
      <Key keys="g p" label={t('prj.nav.allProjects')} onPress={() => void visit('get', get('/directory'))} />
      <CreateIssue request={first ? null : creating} projects={frame.projects} current={current} back={back} onClose={() => onCreating(null)} />
      <CreateProject key={String(creating?.examples)} projects={frame.projects} examples={creating?.examples} open={adding || (first && creating !== null)} onClose={() => { setAdding(false); onCreating(null) }} />
    </Page>
  )
}
