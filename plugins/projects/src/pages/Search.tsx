import type { ReactNode } from 'react'
import { Head, usePage } from '@inertiajs/react'
import SuiteLayout from '@/layouts/SuiteLayout'
import type { IssueDetailView, IssueFilterView, IssuePage, ProjectView } from '@/types/api'
import { Frame, SearchView, useProjectsT } from '@/features/projects'

type Props = { result: IssuePage; query: string; projects: ProjectView[]; filters: IssueFilterView[]; issue: IssueDetailView | null; error: string | null }

export default function Search({ result, query, projects, filters, error }: Props) {
  const t = useProjectsT()
  const { url } = usePage()
  return (
    <>
      <Head title={t('prj.nav.search')} />
      <Frame projects={projects} filters={filters}>
        <SearchView url={url} result={result} query={query} error={error} filters={filters} />
      </Frame>
    </>
  )
}

Search.layout = (page: ReactNode) => <SuiteLayout>{page}</SuiteLayout>
