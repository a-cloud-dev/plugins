import { createContext, use, type ReactNode } from 'react'
import { router, usePage } from '@inertiajs/react'
import type { AddressBookView, ContactCounts } from '@/types/api'
import { useContactsT, type ContactsTranslator } from '../messages'
import { hrefOf, viewOf, type ContactsView } from '../model/route'
import type { ContactsSession } from './session'

export type Go = (view: ContactsView, replace?: boolean) => void

const VIEW_PROPS = ['counts', 'list', 'contact', 'duplicates']

export function refresh(books = false): void {
  router.reload({ only: books ? ['books', ...VIEW_PROPS] : VIEW_PROPS })
}

type Value = { session: ContactsSession; books: readonly AddressBookView[]; counts: ContactCounts }

const ContactsContext = createContext<Value | null>(null)

export function ContactsProvider({ session, books, counts, children }: Value & { children: ReactNode }) {
  return <ContactsContext value={{ session, books, counts }}>{children}</ContactsContext>
}

export function useContacts(): Value & { t: ContactsTranslator; go: Go; view: ContactsView; defaultBook: string; canWrite: (book: string) => boolean } {
  const value = use(ContactsContext)
  const t = useContactsT()
  const { url } = usePage()
  if (!value) throw new Error('ContactsProvider missing')
  const go: Go = (view, replace = false) => router.visit(hrefOf(view), { replace, preserveState: true, only: VIEW_PROPS })
  const writable = value.books.filter((book) => book.rights.mayWrite)
  const defaultBook = (writable.find((book) => book.isDefault) ?? writable[0] ?? value.books[0])?.id ?? ''
  const canWrite = (book: string) => value.books.find((entry) => entry.id === book)?.rights.mayWrite ?? false
  return { ...value, t, go, view: viewOf(url), defaultBook, canWrite }
}
