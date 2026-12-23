import { Hotkey, NavAction, NavItem, NavSection, Page, useState, type ComponentProps } from '@a-cloud/ui'
import { useTurn } from './act.ts'
import { listAddress } from './address.ts'
import { CommandMenu } from './command-menu.tsx'
import { CreateIssue, type IssueRequest } from './create-issue.tsx'
import { CreateProject } from './create-project.tsx'
import { get } from './generated.ts'
import { isTab } from './header.tsx'
import { useText } from './model.ts'
import { projectHome } from './nav.ts'
import type { Frame, ProjectView } from './types.ts'

const NAV_PROJECTS = 6
const NAV_FILTERS = 12

type ShellProps = {
  frame: Frame
  title: string
  active: string
  back: string
  current?: ProjectView
  creating: IssueRequest | null
  onCreating: (request: IssueRequest | null) => void
  children?: ComponentProps<'Page'>['children']
}

export function Shell({ frame, title, active, back, current, creating, onCreating, children }: ShellProps) {
  const t = useText()
  const visit = useTurn()
  const [adding, setAdding] = useState(false)
  const starred = frame.projects.filter((project) => project.starred)
  const tab = current && isTab(active) ? t(`prj.tab.${active}`) : ''
  const listed = starred.length > 0 ? starred : frame.projects.slice(0, NAV_PROJECTS)
  return (
    <Page title={title} tabTitle={tab === '' ? undefined : `${tab} · ${title}`}>
      <NavAction label={t('prj.issue.create')} icon="plus" onPress={() => onCreating({})} />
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
      {children}
      <CommandMenu frame={frame} onCreate={() => onCreating({})} />
      <Hotkey keys="g h" label={t('prj.nav.work')} onPress={() => void visit('get', get('/'))} />
      <Hotkey keys="g d" label={t('prj.nav.dashboard')} onPress={() => void visit('get', get('/dashboard'))} />
      <Hotkey keys="g r" label={t('prj.nav.plan')} onPress={() => void visit('get', get('/plan'))} />
      <Hotkey keys="g o" label={t('prj.nav.goals')} onPress={() => void visit('get', get('/goals'))} />
      <Hotkey keys="g t" label={t('prj.nav.time')} onPress={() => void visit('get', get('/timesheet'))} />
      <Hotkey keys="/" label={t('prj.nav.search')} onPress={() => void visit('get', get('/search'))} />
      <Hotkey keys="c" label={t('prj.issue.create')} onPress={() => onCreating({})} />
      <Hotkey keys="g p" label={t('prj.nav.allProjects')} onPress={() => void visit('get', get('/directory'))} />
      <CreateIssue request={creating} projects={frame.projects} current={current} back={back} onClose={() => onCreating(null)} />
      <CreateProject projects={frame.projects} open={adding} onClose={() => setAdding(false)} />
    </Page>
  )
}
