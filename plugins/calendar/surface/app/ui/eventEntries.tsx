import { AtSignIcon, CopyIcon, CopyPlusIcon, ForwardIcon, MailIcon, PaletteIcon } from 'lucide-react'
import { openAddress } from '@/host/link'
import type { MenuEntry } from '@/ui/Menu'
import { Dot } from '@/ui/kit/Dot'
import { isMe } from '../engine/identity'
import type { CalendarInfo } from '../engine/model'
import type { Occurrence } from '../engine/occurrence'
import { homeFor } from '../state/editorDraft'
import { canPassOn } from '../state/forward'
import type { CalendarEnv } from '../state/env'
import { colorEntries } from './colors'
import { copyText } from './copy'
import { allReachable, mailTo } from './links'
import { signalFor } from './palette'

export type EventEntriesProps = { occurrence: Occurrence; calendars: readonly CalendarInfo[]; canEdit: boolean; onCopy: (calendarId: string) => void; onColor: (color: string | null) => void; onForward: () => void }

export function eventEntries({ t, myAddresses }: Pick<CalendarEnv, 't' | 'myAddresses'>, { occurrence, calendars, canEdit, onCopy, onColor, onForward }: EventEntriesProps): MenuEntry[] {
  const writable = calendars.filter((calendar) => calendar.rights.mayWriteAll)
  const home = homeFor(calendars, occurrence.calendarId)
  const color = calendars.find((calendar) => calendar.id === occurrence.calendarId)?.color ?? ''
  const addresses = Object.values(occurrence.fields.participants).map((participant) => participant.email).filter((email) => email !== '' && !isMe(myAddresses, email))
  const targets = writable.map((calendar): MenuEntry => ({ id: calendar.id, label: calendar.name, icon: <Dot signal={signalFor(calendar.color)} />, onSelect: () => onCopy(calendar.id) }))
  const copyAddresses = () => copyText(addresses.join(', '), t)
  const mail = () => void openAddress(mailTo(addresses, occurrence.title)).catch(copyAddresses)
  return [
    ...(canPassOn(occurrence, calendars) ? [{ id: 'forward', label: t('cal.forward'), icon: ForwardIcon, onSelect: onForward }] : []),
    ...(home ? [{ id: 'duplicate', label: t('cal.duplicate'), icon: CopyPlusIcon, onSelect: () => onCopy(home) }] : []),
    ...(writable.length > 1 ? [{ id: 'copy', label: t('cal.copyTo'), icon: CopyIcon, submenu: targets }] : []),
    ...(canEdit && !occurrence.isInvitation ? [{ id: 'color', label: t('cal.color'), icon: PaletteIcon, submenu: colorEntries(t, occurrence.color, color, onColor) }] : []),
    ...(allReachable(addresses) ? [{ id: 'mail', label: t('cal.guests.mail'), icon: MailIcon, onSelect: mail }, { id: 'addresses', label: t('cal.guests.copy'), icon: AtSignIcon, onSelect: copyAddresses }] : []),
  ]
}
