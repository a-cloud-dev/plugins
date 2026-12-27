import type { CalendarShare, ShareRole } from '@/host/api'
import { call } from '@/host/link'
import { having, listOf } from '@/host/shape'

const base = (calendar: string) => `/calendars/${encodeURIComponent(calendar)}/shares`

export const sharesApi = {
  list: (calendar: string) => call('get', base(calendar), listOf(having<CalendarShare>('id', 'role'))),
  grant: (calendar: string, party: { id: string; kind: CalendarShare['kind'] }, role: ShareRole) => call('put', base(calendar), listOf(having<CalendarShare>('id', 'role')), { id: party.id, kind: party.kind, role }),
  revoke: (calendar: string, share: string) => call('delete', `${base(calendar)}/${encodeURIComponent(share)}`, listOf(having<CalendarShare>('id', 'role'))),
}
