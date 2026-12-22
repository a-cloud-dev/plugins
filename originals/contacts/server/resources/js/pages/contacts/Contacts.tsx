import { Suspense, type ReactNode } from 'react'
import { Head, usePage } from '@inertiajs/react'
import SuiteLayout from '@/layouts/SuiteLayout'
import { ContactsApp, type ContactsProps } from '@/features/contacts'
import { useT } from '@/i18n'

export default function Contacts(props: Omit<ContactsProps, 'url'>) {
  const t = useT()
  const { url } = usePage()
  return (
    <>
      <Head title={t('app.contacts')} />
      <Suspense fallback={null}>
        <ContactsApp {...props} url={url} />
      </Suspense>
    </>
  )
}

Contacts.layout = (page: ReactNode) => <SuiteLayout>{page}</SuiteLayout>
