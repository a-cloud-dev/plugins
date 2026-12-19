import type { ReactNode } from 'react'
import { Head } from '@inertiajs/react'
import SuiteLayout from '@/layouts/SuiteLayout'
import type { IssueFilterView, ProjectView } from '@/types/api'
import { DirectoryView, Frame, useProjectsT } from '@/features/projects'

export default function Directory({ projects, query, archived, filters }: { projects: ProjectView[]; query: string; archived: boolean; filters: IssueFilterView[] }) {
  const t = useProjectsT()
  return (
    <>
      <Head title={t('prj.nav.projects')} />
      <Frame projects={projects} filters={filters}>
        <DirectoryView projects={projects} query={query} archived={archived} />
      </Frame>
    </>
  )
}

Directory.layout = (page: ReactNode) => <SuiteLayout>{page}</SuiteLayout>
