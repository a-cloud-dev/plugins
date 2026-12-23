import { CopyIcon, CopyPlusIcon, MailIcon, MoreVerticalIcon, PaletteIcon } from 'lucide-react'
import { IconButton } from '@/ui/Button'
import { Menu, type MenuEntry } from '@/ui/Menu'
import { Dot } from '@/ui/kit/Dot'
import { isMe } from '../engine/identity'
import type { CalendarInfo } from '../engine/model'
import type { Occurrence } from '../engine/occurrence'
import { homeFor } from '../state/editorDraft'
import { useEnv } from '../state/env'
import { copyText } from './copy'
import { colorEntries } from './colors'
import { signalFor } from './palette'

type Props = { occurrence: Occurrence; calendars: readonly CalendarInfo[]; canEdit: boolean; onCopy: (calendarId: string) => void; onColor: (color: string | null) => void }

export function EventMenu({ occurrence, calendars, canEdit, onCopy, onColor }: Props) {
  const { t, myAddresses } = useEnv()
  const writable = calendars.filter((calendar) => calendar.rights.mayWriteAll)
  const home = homeFor(calendars, occurrence.calendarId)
  const color = calendars.find((calendar) => calendar.id === occurrence.calendarId)?.color ?? ''
  const addresses = Object.values(occurrence.fields.participants).map((participant) => participant.email).filter((email) => email !== '' && !isMe(myAddresses, email))
  const targets = writable.map((calendar): MenuEntry => ({ id: calendar.id, label: calendar.name, icon: <Dot signal={signalFor(calendar.color)} />, onSelect: () => onCopy(calendar.id) }))
  const entries: MenuEntry[] = [
    ...(home ? [{ id: 'duplicate', label: t('cal.duplicate'), icon: CopyPlusIcon, onSelect: () => onCopy(home) }] : []),
    ...(writable.length > 1 ? [{ id: 'copy', label: t('cal.copyTo'), icon: CopyIcon, submenu: targets }] : []),
    ...(canEdit && !occurrence.isInvitation ? [{ id: 'color', label: t('cal.color'), icon: PaletteIcon, submenu: colorEntries(t, occurrence.color, color, onColor) }] : []),
    ...(addresses.length > 0 ? [{ id: 'addresses', label: t('cal.guests.copy'), icon: MailIcon, onSelect: () => copyText(addresses.join(', '), t) }] : []),
  ]
  if (entries.length === 0) return null
  return <Menu align="end" trigger={<IconButton small icon={MoreVerticalIcon} label={t('cal.more')} />} entries={entries} />
}
