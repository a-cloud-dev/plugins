import type { ReactNode } from 'react'
import { usePage } from '@inertiajs/react'
import SuiteLayout from '@/layouts/SuiteLayout'
import type { IssueDetailView, IssueFilterView, IssuePage, ProjectConfigView, ProjectView } from '@/types/api'
import { ListView, ProjectPage, useProjectsT } from '@/features/projects'

type Props = { project: ProjectView; config: ProjectConfigView; result: IssuePage; query: string; issue: IssueDetailView | null; error: string | null; projects: ProjectView[]; filters: IssueFilterView[] }

export default function List({ project, config, result, query, issue, error, projects, filters }: Props) {
  const t = useProjectsT()
  const { url } = usePage()
  const offset = Number(new URL(url, 'http://local').searchParams.get('offset') ?? 0)
  return (
    <ProjectPage title={t('prj.tab.issues')} projects={projects} filters={filters} project={project} config={config} issue={issue}>
      <ListView url={url} result={result} query={query} error={error} filters={filters} selected={issue?.issue.key ?? null} offset={offset} />
    </ProjectPage>
  )
}

List.layout = (page: ReactNode) => <SuiteLayout>{page}</SuiteLayout>
