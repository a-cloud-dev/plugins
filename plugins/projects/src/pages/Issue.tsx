import type { ReactNode } from 'react'
import SuiteLayout from '@/layouts/SuiteLayout'
import type { IssueDetailView, IssueFilterView, ProjectConfigView, ProjectView } from '@/types/api'
import { IssuePanel, ProjectPage } from '@/features/projects'

type Props = { project: ProjectView; config: ProjectConfigView; issue: IssueDetailView; projects: ProjectView[]; filters: IssueFilterView[] }

export default function Issue({ project, config, issue, projects, filters }: Props) {
  return (
    <ProjectPage title={issue.issue.key} projects={projects} filters={filters} project={project} config={config}>
      <IssuePanel key={issue.issue.id} detail={issue} panel={false} />
    </ProjectPage>
  )
}

Issue.layout = (page: ReactNode) => <SuiteLayout>{page}</SuiteLayout>
