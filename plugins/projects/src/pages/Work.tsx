import type { ReactNode } from 'react'
import { Head } from '@inertiajs/react'
import SuiteLayout from '@/layouts/SuiteLayout'
import type { IssueFilterView, ProjectView, ProjectWorkView } from '@/types/api'
import { Frame, WorkView, useProjectsT } from '@/features/projects'

export default function Work({ work, projects, filters }: { work: ProjectWorkView; projects: ProjectView[]; filters: IssueFilterView[] }) {
  const t = useProjectsT()
  return (
    <>
      <Head title={t('prj.nav.work')} />
      <Frame projects={projects} filters={filters}>
        <WorkView work={work} />
      </Frame>
    </>
  )
}

Work.layout = (page: ReactNode) => <SuiteLayout>{page}</SuiteLayout>
