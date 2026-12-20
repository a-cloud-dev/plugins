import type { ReactNode } from 'react'
import SuiteLayout from '@/layouts/SuiteLayout'
import type { IssueFilterView, ProjectConfigView, ProjectView, ReleaseView } from '@/types/api'
import { ProjectPage, ReleasesView, useProjectsT } from '@/features/projects'

type Props = { project: ProjectView; config: ProjectConfigView; releases: ReleaseView[]; projects: ProjectView[]; filters: IssueFilterView[] }

export default function Releases({ project, config, releases, projects, filters }: Props) {
  const t = useProjectsT()
  return (
    <ProjectPage title={t('prj.tab.releases')} projects={projects} filters={filters} project={project} config={config}>
      <ReleasesView releases={releases} />
    </ProjectPage>
  )
}

Releases.layout = (page: ReactNode) => <SuiteLayout>{page}</SuiteLayout>
