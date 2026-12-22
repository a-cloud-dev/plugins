import type { ReactNode } from 'react'
import { Head } from '@inertiajs/react'
import SuiteLayout from '@/layouts/SuiteLayout'
import { ChatApp } from '@/features/chat'
import type { ChatHome } from '@/types/api'
import { useT } from '@/i18n'

export default function Index({ chat }: { chat: ChatHome }) {
  const t = useT()
  return (
    <>
      <Head title={t('app.chat')} />
      <ChatApp chat={chat} />
    </>
  )
}

Index.layout = (page: ReactNode) => <SuiteLayout>{page}</SuiteLayout>
