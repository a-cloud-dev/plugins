import type { ReactNode } from 'react'
import { Head } from '@inertiajs/react'
import SuiteLayout from '@/layouts/SuiteLayout'
import { MeetLanding } from '@/features/meet'
import type { MeetHome } from '@/types/api'
import { useT } from '@/i18n'

export default function Landing({ meet }: { meet: MeetHome }) {
  const t = useT()
  return (
    <>
      <Head title={t('app.meet')} />
      <MeetLanding meet={meet} />
    </>
  )
}

Landing.layout = (page: ReactNode) => <SuiteLayout>{page}</SuiteLayout>
