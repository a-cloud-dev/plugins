import { Hotkey, NavAction, NavItem, NavSection, Page, useState, useVisit, type ComponentProps } from '@a-cloud/ui'
import { CreateIssue, type IssueRequest } from './create-issue.tsx'
import { CreateProject } from './create-project.tsx'
import { get } from './generated.ts'
import { useText } from './model.ts'
import type { Frame, ProjectView } from './types.ts'

const NAV_PROJECTS = 6

export function projectHome(project: ProjectView): `/${string}/board` | `/${string}/backlog` {
  return project.kind === 'scrum' ? `/${project.key}/backlog` : `/${project.key}/board`
}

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
  const visit = useVisit()
  const [adding, setAdding] = useState(false)
  const starred = frame.projects.filter((project) => project.starred)
  const listed = starred.length > 0 ? starred : frame.projects.slice(0, NAV_PROJECTS)
  return (
    <Page title={title}>
      <NavAction label={t('prj.issue.create')} icon="plus" onPress={() => onCreating({})} />
      <NavSection title={t('prj.nav.projects')} action={t('prj.project.create')} onAction={() => setAdding(true)}>
        {listed.map((project) => (
          <NavItem key={project.id} label={project.name} to={projectHome(project)} colour={project.color} active={current?.id === project.id} />
        ))}
        <NavItem label={t('prj.nav.allProjects')} to={get('/directory')} icon="folder" active={active === 'directory'} />
      </NavSection>
      {children}
      <Hotkey keys="c" label={t('prj.issue.create')} onPress={() => onCreating({})} />
      <Hotkey keys="g p" label={t('prj.nav.allProjects')} onPress={() => void visit('get', get('/directory'))} />
      <CreateIssue request={creating} projects={frame.projects} current={current} back={back} onClose={() => onCreating(null)} />
      <CreateProject open={adding} onClose={() => setAdding(false)} />
    </Page>
  )
}
