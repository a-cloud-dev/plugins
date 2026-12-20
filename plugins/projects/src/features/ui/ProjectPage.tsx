import type { ReactNode } from 'react'
import { Head } from '@inertiajs/react'
import type { IssueDetailView, IssueFilterView, ProjectConfigView, ProjectView } from '@/types/api'
import { Frame } from './Frame'
import { Header } from './Header'

type Props = {
  title: string
  projects: ProjectView[]
  filters: IssueFilterView[]
  project: ProjectView
  config: ProjectConfigView
  issue?: IssueDetailView | null
  actions?: ReactNode
  children: ReactNode
}

export function ProjectPage({ title, projects, filters, project, config, issue, actions, children }: Props) {
  return (
    <>
      <Head title={`${title} · ${project.name}`} />
      <Frame projects={projects} filters={filters} project={project} config={config} issue={issue}>
        <Header actions={actions} />
        {children}
      </Frame>
    </>
  )
}
