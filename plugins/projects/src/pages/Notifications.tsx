import type { ReactNode } from 'react'
import { Head } from '@inertiajs/react'
import SuiteLayout from '@/layouts/SuiteLayout'
import type { IssueFilterView, IssueNoticeView, ProjectView } from '@/types/api'
import { Frame, NoticesView, useProjectsT } from '@/features/projects'

export default function Notifications({ notices, projects, filters }: { notices: IssueNoticeView[]; projects: ProjectView[]; filters: IssueFilterView[] }) {
  const t = useProjectsT()
  return (
    <>
      <Head title={t('prj.nav.notifications')} />
      <Frame projects={projects} filters={filters}>
        <NoticesView notices={notices} />
      </Frame>
    </>
  )
}

Notifications.layout = (page: ReactNode) => <SuiteLayout>{page}</SuiteLayout>
