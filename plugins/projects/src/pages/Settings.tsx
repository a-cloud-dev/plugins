import type { ReactNode } from 'react'
import SuiteLayout from '@/layouts/SuiteLayout'
import type { IssueFilterView, ProjectConfigView, ProjectView } from '@/types/api'
import { ProjectPage, Settings as SettingsScreen, useProjectsT } from '@/features/projects'

type Props = { project: ProjectView; config: ProjectConfigView; projects: ProjectView[]; filters: IssueFilterView[] }

export default function Settings({ project, config, projects, filters }: Props) {
  const t = useProjectsT()
  return (
    <ProjectPage title={t('prj.tab.settings')} projects={projects} filters={filters} project={project} config={config}>
      <SettingsScreen />
    </ProjectPage>
  )
}

Settings.layout = (page: ReactNode) => <SuiteLayout>{page}</SuiteLayout>
