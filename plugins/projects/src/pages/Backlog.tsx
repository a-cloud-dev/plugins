import type { ReactNode } from 'react'
import SuiteLayout from '@/layouts/SuiteLayout'
import type { BacklogView, IssueDetailView, IssueFilterView, ProjectConfigView, ProjectView } from '@/types/api'
import { Backlog as BacklogScreen, ProjectPage, useProjectsT } from '@/features/projects'

type Props = { project: ProjectView; config: ProjectConfigView; backlog: BacklogView; issue: IssueDetailView | null; projects: ProjectView[]; filters: IssueFilterView[] }

export default function Backlog({ project, config, backlog, issue, projects, filters }: Props) {
  const t = useProjectsT()
  return (
    <ProjectPage title={t('prj.tab.backlog')} projects={projects} filters={filters} project={project} config={config} issue={issue}>
      <BacklogScreen backlog={backlog} selected={issue?.issue.key ?? null} />
    </ProjectPage>
  )
}

Backlog.layout = (page: ReactNode) => <SuiteLayout>{page}</SuiteLayout>
