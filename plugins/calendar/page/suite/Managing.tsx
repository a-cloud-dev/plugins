import type { CalendarInfo } from '@/app/engine/model'
import { Details, Farewell } from './CalendarForms.tsx'
import { Import } from './Import.tsx'
import { Offers } from './Offers.tsx'
import { Reminders } from './Reminders.tsx'
import { Share } from './Share.tsx'
import { ByAddress, Holidays } from './Subscribe.tsx'

export type Managed = 'create' | 'offers' | 'days' | 'address' | 'share' | 'edit' | 'reminders' | 'import' | 'leave' | 'delete'
export type Managing = { what: Managed; calendar: string | null }

type Props = { managing: Managing | null; calendars: readonly CalendarInfo[]; reload: () => Promise<void>; tell: (message: string) => void; onClose: () => void }

export function ManagingDialog({ managing, calendars, reload, tell, onClose }: Props) {
  if (managing === null) return null
  const { what } = managing
  const form = { reload, onClose }
  if (what === 'create') return <Details calendar={null} calendars={calendars} {...form} />
  if (what === 'offers') return <Offers tell={tell} {...form} />
  if (what === 'days') return <Holidays calendars={calendars} {...form} />
  if (what === 'address') return <ByAddress calendars={calendars} {...form} />
  const calendar = calendars.find(({ id }) => id === managing.calendar)
  if (!calendar) return null
  if (what === 'share') return <Share calendar={calendar} tell={tell} onClose={onClose} />
  if (what === 'edit') return <Details calendar={calendar} calendars={calendars} {...form} />
  if (what === 'reminders') return <Reminders calendar={calendar} onClose={onClose} />
  if (what === 'import') return <Import calendar={calendar} tell={tell} onDone={() => void reload()} onClose={onClose} />
  return <Farewell kind={what} calendar={calendar} {...form} />
}
