import type { ReactNode } from 'react'
import { Head } from '@inertiajs/react'
import SuiteLayout from '@/layouts/SuiteLayout'
import type { GadgetDataView, IssueFilterView, ProjectView } from '@/types/api'
import { DashboardView, Frame, useProjectsT } from '@/features/projects'

export default function Dashboard({ gadgets, projects, filters }: { gadgets: GadgetDataView[]; projects: ProjectView[]; filters: IssueFilterView[] }) {
  const t = useProjectsT()
  return (
    <>
      <Head title={t('prj.nav.dashboard')} />
      <Frame projects={projects} filters={filters}>
        <DashboardView gadgets={gadgets} />
      </Frame>
    </>
  )
}

Dashboard.layout = (page: ReactNode) => <SuiteLayout>{page}</SuiteLayout>
