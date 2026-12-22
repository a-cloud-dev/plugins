import type { ReactNode } from 'react'
import { Head } from '@inertiajs/react'
import SuiteLayout from '@/layouts/SuiteLayout'
import type { MailListView, MailRuleView, MailSenderView, MailSettingsView, MailThreadView, MailVacationView, MailboxView } from '@/types/api'
import { MailApp, useMailT } from '@/features/mail'

type Props = { mailboxes: MailboxView[]; list: MailListView; thread: MailThreadView | null; senders: MailSenderView[]; settings: MailSettingsView; rules: MailRuleView[]; vacation: MailVacationView; labels: string[] }

export default function Mail(props: Props) {
  const t = useMailT()
  return (
    <>
      <Head title={t('mail.title')} />
      <MailApp {...props} />
    </>
  )
}

Mail.layout = (page: ReactNode) => <SuiteLayout>{page}</SuiteLayout>
