import { useState } from 'react'
import { usePage } from '@inertiajs/react'
import type { IssueFilterView, ProjectView } from '@/types/api'
import { IconButton } from '@/ui/Button'
import { NavItem } from '@/ui/NavItem'
import { NavSection } from '@/ui/kit'
import { useProjectsT } from '../messages'
import { ProjectAvatar } from './ProjectAvatar'
import { ProjectDialog } from './ProjectDialog'
import { BellIcon, LayoutDashboardIcon, CircleCheckBigIcon, FolderOpenIcon, FunnelIcon, PlusIcon, SearchIcon } from 'lucide-react'

export function projectHome(project: ProjectView): string {
  return `/projects/${project.key}/${project.kind === 'scrum' ? 'backlog' : 'board'}`
}

export function Nav({ projects, filters }: { projects: ProjectView[]; filters: IssueFilterView[] }) {
  const t = useProjectsT()
  const { url } = usePage()
  const [creating, setCreating] = useState(false)
  const path = new URL(url, 'http://local').pathname
  const starred = projects.filter((project) => project.starred)
  const row = (project: ProjectView) => (
    <NavItem key={project.id} icon={<ProjectAvatar name={project.name} color={project.color} size={16} />} label={project.name} href={projectHome(project)} active={path.startsWith(`/projects/${project.key}/`)} />
  )
  return (
    <nav aria-label={t('prj.nav.label')} className="flex flex-col">
      <NavSection>
        <NavItem icon={CircleCheckBigIcon} label={t('prj.nav.work')} href="/projects" active={path === '/projects'} />
        <NavItem icon={LayoutDashboardIcon} label={t('prj.nav.dashboard')} href="/projects/dashboard" active={path === '/projects/dashboard'} />
        <NavItem icon={BellIcon} label={t('prj.nav.notifications')} href="/projects/notifications" active={path === '/projects/notifications'} />
      </NavSection>
      <NavSection title={t('prj.nav.projects')} action={<IconButton small icon={PlusIcon} label={t('prj.project.create')} onClick={() => setCreating(true)} />}>
        {starred.length > 0 ? starred.map(row) : projects.slice(0, 6).map(row)}
        <NavItem icon={FolderOpenIcon} label={t('prj.nav.allProjects')} href="/projects/directory" active={path === '/projects/directory'} />
      </NavSection>
      <NavSection title={t('prj.nav.filters')}>
        <NavItem icon={SearchIcon} label={t('prj.nav.search')} href="/projects/search" active={path === '/projects/search' && !url.includes('q=')} />
        {filters.map((filter) => (
          <NavItem key={filter.id} icon={FunnelIcon} label={filter.name} href={`/projects/search?q=${encodeURIComponent(filter.query)}`} active={url.includes(`q=${encodeURIComponent(filter.query)}`)} />
        ))}
      </NavSection>
      {creating ? <ProjectDialog onClose={() => setCreating(false)} /> : null}
    </nav>
  )
}
