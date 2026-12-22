import { call } from '@/http/client'
import type { CollectionShare, CreateCollectionShare, ShareRole } from '@/types/api'

const base = (calendar: string) => `/calendar/calendars/${encodeURIComponent(calendar)}/shares`

export const sharesApi = {
  list: (calendar: string) => call<CollectionShare[]>('get', base(calendar)),
  create: (calendar: string, body: CreateCollectionShare) => call<CollectionShare>('post', base(calendar), body),
  update: (id: number, role: ShareRole) => call<null>('put', `/calendar/shares/${id}`, { role }),
  remove: (id: number) => call<null>('delete', `/calendar/shares/${id}`),
}
