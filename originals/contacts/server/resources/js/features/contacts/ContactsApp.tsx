import { Suspense, lazy, useState } from 'react'
import { createPortal } from 'react-dom'
import { UserPlusIcon } from 'lucide-react'
import type { AddressBookView, BookDuplicates, ContactCounts, ContactFields, ContactList, ContactView } from '@/types/api'
import { useIntent } from '@/features/connect/light'
import { Skeleton } from '@/ui/Skeleton'
import { useAppPrimary } from '@/ui/hooks/appBar'
import { NAV_SLOT, useSlot } from '@/ui/hooks/slot'
import { useHotkeys } from '@/ui/hooks/useHotkeys'
import { contactsApi } from './data/contactsApi'
import { viewOf } from './model/route'
import { useContactActions } from './state/actions'
import { ContactsProvider, useContacts } from './state/context'
import { ContactsSession } from './state/session'
import { ListScreen } from './ui/ListScreen'
import { Missing } from './ui/Missing'
import { Sidebar } from './ui/Sidebar'

const DetailScreen = lazy(() => import('./ui/DetailScreen').then((module) => ({ default: module.DetailScreen })))
const EditScreen = lazy(() => import('./ui/EditScreen').then((module) => ({ default: module.EditScreen })))
const MergeScreen = lazy(() => import('./ui/MergeScreen').then((module) => ({ default: module.MergeScreen })))
const ImportScreen = lazy(() => import('./ui/ImportScreen').then((module) => ({ default: module.ImportScreen })))

export type ContactsProps = {
  books: AddressBookView[]
  counts: ContactCounts
  list: ContactList | null
  contact: ContactView | null
  duplicates: BookDuplicates[]
  url: string
}

function Screen({ list, contact, duplicates }: Pick<ContactsProps, 'list' | 'contact' | 'duplicates'>) {
  const { t, view, defaultBook, go } = useContacts()
  const actions = useContactActions()
  const [seed, setSeed] = useState<Partial<ContactFields> | undefined>(undefined)
  useAppPrimary({ label: t('con.newTitle'), icon: UserPlusIcon, run: () => { setSeed(undefined); go({ kind: 'new', book: defaultBook }) } })
  useIntent('contacts', (intent) => {
    const parts = (intent.name ?? '').trim().split(/\s+/).filter(Boolean)
    const givenName = parts.length > 1 ? parts.slice(0, -1).join(' ') : (parts[0] ?? '')
    const familyName = parts.length > 1 ? (parts[parts.length - 1] ?? '') : ''
    setSeed({
      givenName,
      familyName,
      fullName: intent.name ?? '',
      emails: intent.email ? [{ label: 'work', value: intent.email }] : [],
    })
    go({ kind: 'new', book: defaultBook })
  })
  useHotkeys((event) => {
    const mod = event.metaKey || event.ctrlKey
    if (mod && event.key.toLowerCase() === 'z') {
      event.preventDefault()
      void (event.shiftKey ? actions.redo() : actions.undo())
    } else if (!mod && event.key === 'c' && view.kind === 'list') {
      event.preventDefault()
      setSeed(undefined)
      go({ kind: 'new', book: defaultBook })
    }
  })
  switch (view.kind) {
    case 'list':
      return list ? <ListScreen list={list} view={view} /> : <Missing />
    case 'detail':
      return <DetailScreen contact={contact} />
    case 'edit':
      return <EditScreen key={`${view.book}/${view.uid}`} book={view.book} contact={contact} />
    case 'new':
      return <EditScreen key={`new:${seed?.fullName ?? ''}:${seed?.emails?.[0]?.value ?? ''}`} book={view.book ?? defaultBook} contact={null} seed={seed} />
    case 'merge':
      return <MergeScreen groups={duplicates} />
    case 'import':
      return <ImportScreen book={view.book} />
  }
}

export function ContactsApp({ books, counts, list, contact, duplicates, url }: ContactsProps) {
  const [session] = useState(() => new ContactsSession({ undo: contactsApi.undo }))
  const navSlot = useSlot(NAV_SLOT)
  return (
    <ContactsProvider session={session} books={books} counts={counts}>
      {navSlot ? createPortal(<Sidebar />, navSlot) : null}
      <div data-view={viewOf(url).kind} className="h-full min-h-0 overflow-y-auto">
        <Suspense fallback={<Skeleton rows={6} className="px-6 py-6" />}>
          <Screen list={list} contact={contact} duplicates={duplicates} />
        </Suspense>
      </div>
    </ContactsProvider>
  )
}

