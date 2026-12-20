import type { ReactNode } from 'react'
import SuiteLayout from '@/layouts/SuiteLayout'
import type { IssueDetailView, IssueFilterView, EpicProgress, IssueRowView, ProjectConfigView, ProjectView } from '@/types/api'
import { ProjectPage, Roadmap as RoadmapScreen, useProjectsT } from '@/features/projects'

type Props = { project: ProjectView; config: ProjectConfigView; epics: IssueRowView[]; progress: EpicProgress[]; issue: IssueDetailView | null; projects: ProjectView[]; filters: IssueFilterView[] }

export default function Roadmap({ project, config, epics, progress, issue, projects, filters }: Props) {
  const t = useProjectsT()
  return (
    <ProjectPage title={t('prj.tab.roadmap')} projects={projects} filters={filters} project={project} config={config} issue={issue}>
      <RoadmapScreen epics={epics} progress={progress} />
    </ProjectPage>
  )
}

Roadmap.layout = (page: ReactNode) => <SuiteLayout>{page}</SuiteLayout>
