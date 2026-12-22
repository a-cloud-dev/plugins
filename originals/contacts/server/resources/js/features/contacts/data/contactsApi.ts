import { call } from '@/http/client'
import { withQuery } from '@/http/url'
import type { CollectionShare, CreateCollectionShare, ShareRole, AddressBookName, AddressBookView, ContactChanges, ContactList, ContactPatch, ContactView, CreateContactRequest, ContactFields, ImportResult, MergeRequest, RelabelRequest, UpdateContactRequest } from '@/types/api'

const EVERYTHING_PAGE = 500

export const contactsApi = {
  createBook: (name: string) => call<AddressBookView>('post', '/contacts/books', { name } satisfies AddressBookName),
  renameBook: (book: string, name: string) => call<AddressBookView>('put', `/contacts/books/${encodeURIComponent(book)}`, { name } satisfies AddressBookName),
  deleteBook: (book: string) => call<null>('delete', `/contacts/books/${encodeURIComponent(book)}`),
  get: (book: string, uid: string) => call<ContactView>('get', `/contacts/books/${encodeURIComponent(book)}/cards/${encodeURIComponent(uid)}`),
  create: (book: string, fields: ContactFields, photo?: string) => call<ContactChanges>('post', `/contacts/books/${encodeURIComponent(book)}/cards`, { fields, ...(photo ? { photo } : {}) } satisfies CreateContactRequest),
  update: (book: string, uid: string, patch: ContactPatch, expectedEtag: string) => call<ContactChanges>('put', `/contacts/books/${encodeURIComponent(book)}/cards/${encodeURIComponent(uid)}`, { patch, expectedEtag } satisfies UpdateContactRequest),
  remove: (book: string, uid: string, etag: string) => call<ContactChanges>('delete', withQuery(`/contacts/books/${encodeURIComponent(book)}/cards/${encodeURIComponent(uid)}`, { expectedEtag: etag })),
  relabel: (book: string, body: RelabelRequest) => call<ContactChanges>('post', `/contacts/books/${encodeURIComponent(book)}/labels`, body),
  merge: (book: string, body: MergeRequest) => call<ContactChanges>('post', `/contacts/books/${encodeURIComponent(book)}/merge`, body),
  undo: (changeId: string) => call<ContactChanges>('post', `/contacts/changes/${encodeURIComponent(changeId)}/undo`, {}),
  importText: (book: string, text: string) => call<ImportResult>('post', `/contacts/books/${encodeURIComponent(book)}/import`, text),
  shares: (book: string) => call<CollectionShare[]>('get', `/contacts/books/${encodeURIComponent(book)}/shares`),
  createShare: (book: string, body: CreateCollectionShare) => call<CollectionShare>('post', `/contacts/books/${encodeURIComponent(book)}/shares`, body),
  updateShare: (id: number, role: ShareRole) => call<null>('put', `/contacts/shares/${id}`, { role }),
  removeShare: (id: number) => call<null>('delete', `/contacts/shares/${id}`),
  exportUrl: (book: string, uids?: readonly string[]) => withQuery(`/contacts/books/${encodeURIComponent(book)}/export`, { uids: uids?.join(',') }),
  everyone: async (query: { book?: string | null; q?: string; label?: string | null }) => {
    const all: ContactList['contacts'] = []
    for (let offset = 0; ; offset += EVERYTHING_PAGE) {
      const part = await call<ContactList>('get', withQuery('/contacts/cards', { book: query.book ?? null, q: query.q?.trim() ?? '', label: query.label ?? null, offset, limit: EVERYTHING_PAGE }))
      all.push(...part.contacts)
      if (part.contacts.length < EVERYTHING_PAGE || all.length >= part.total) return all
    }
  },
}
