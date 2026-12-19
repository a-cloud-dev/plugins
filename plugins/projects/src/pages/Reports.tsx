import type { ReactNode } from 'react'
import { usePage } from '@inertiajs/react'
import SuiteLayout from '@/layouts/SuiteLayout'
import type { IssueFilterView, ProjectConfigView, ProjectReportView, ProjectView } from '@/types/api'
import { ProjectPage, Reports as ReportsScreen, useProjectsT } from '@/features/projects'

type Props = { project: ProjectView; config: ProjectConfigView; report: ProjectReportView; projects: ProjectView[]; filters: IssueFilterView[] }

export default function Reports({ project, config, report, projects, filters }: Props) {
  const t = useProjectsT()
  const { url } = usePage()
  return (
    <ProjectPage title={t('prj.tab.reports')} projects={projects} filters={filters} project={project} config={config}>
      <ReportsScreen report={report} url={url} />
    </ProjectPage>
  )
}

Reports.layout = (page: ReactNode) => <SuiteLayout>{page}</SuiteLayout>
