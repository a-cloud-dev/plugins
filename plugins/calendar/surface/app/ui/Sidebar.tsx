import { useReducer, useRef } from 'react'
import { BellIcon, DownloadIcon, LogOutIcon, PencilIcon, Trash2Icon, UploadIcon, UserPlusIcon, UsersIcon } from 'lucide-react'
import { tell } from '@/host/link'
import { Button } from '@/ui/Button'
import { FilePicker } from '@/ui/FilePicker'
import type { MenuEntry } from '@/ui/Menu'
import { SideList, type SideEntry } from '@/ui/SideList'
import { notify, notifyError } from '@/ui/hooks/snackbar'
import { useKeyMap } from '@/ui/hooks/useHotkeys'
import { Dot } from '@/ui/kit/Dot'
import { calendarsApi } from '../data/calendars'
import { icsOfCsv } from '../data/csv'
import type { CalendarInfo } from '../engine/model'
import { useEnv } from '../state/env'
import { CalendarManager, type ManageTarget } from './CalendarManager'
import { CalendarShareDialog } from './CalendarShareDialog'
import { CalendarRemindersDialog } from './CalendarRemindersDialog'
import { MiniMonth } from './MiniMonth'
import { signalFor } from './palette'
import { TimeSpent } from './TimeSpent'
import { WorldClock } from './WorldClock'

type Props = {
  calendars: readonly CalendarInfo[]
  anchorDay: number
  today: number
  findTimeOpen: boolean
  onFindTime: () => void
  onPick: (day: number) => void
  onMonth: (day: number) => void
  onToggle: (id: string, visible: boolean) => void
}

type Manage = { target: ManageTarget | null; sharing: CalendarInfo | null; reminding: CalendarInfo | null }
const mergeManage = (state: Manage, change: Partial<Manage>): Manage => ({ ...state, ...change })

function useImport() {
  const { t, reload, displayZone } = useEnv()
  const picker = useRef<HTMLInputElement>(null)
  const into = useRef<string | null>(null)
  const start = (id: string) => {
    into.current = id
    picker.current?.click()
  }
  const take = (file: File) => {
    const id = into.current
    if (!id) return
    const read = async () => {
      const text = await file.text()
      const { ics, skipped } = text.includes('BEGIN:VCALENDAR') ? { ics: text, skipped: 0 } : icsOfCsv(text, displayZone)
      const done = await calendarsApi.importFile(id, ics)
      return { ...done, skipped: done.skipped + skipped }
    }
    read().then(
      (done) => {
        reload()
        notify(t('cal.import.done', { added: done.added, updated: done.updated, skipped: done.skipped }))
      },
      () => notifyError(t('cal.import.failed')),
    )
  }
  return { picker, start, take }
}

export function Sidebar(props: Props) {
  const { t } = useEnv()
  const { picker, start, take } = useImport()
  const [manage, patchManage] = useReducer(mergeManage, { target: null, sharing: null, reminding: null })
  useKeyMap({ '+': () => patchManage({ target: { kind: 'create' } }) }, manage.target === null)
  const mine = props.calendars.filter((calendar) => calendar.owner === null)
  const others = props.calendars.filter((calendar) => calendar.owner !== null)
  const aim = (kind: 'edit' | 'delete' | 'leave', calendar: CalendarInfo) => () => patchManage({ target: { kind, calendar } })
  const menuOf = (calendar: CalendarInfo): MenuEntry[] => {
    const { mayAdmin, mayWriteAll, mayReadItems, mayDelete } = calendar.rights
    return [
      ...(mayAdmin ? [{ id: 'share', label: t('cal.share'), icon: UserPlusIcon, onSelect: () => patchManage({ sharing: calendar }) }] : []),
      ...(mayAdmin ? [{ id: 'edit', label: t('cal.manage.edit'), icon: PencilIcon, onSelect: aim('edit', calendar) }] : []),
      ...(mayWriteAll ? [{ id: 'reminders', label: t('cal.reminders'), icon: BellIcon, onSelect: () => patchManage({ reminding: calendar }) }] : []),
      ...(mayWriteAll ? [{ id: 'import', label: t('cal.import'), icon: UploadIcon, onSelect: () => start(calendar.id) }] : []),
      ...(mayReadItems ? [{ id: 'export', label: t('cal.export'), icon: DownloadIcon, onSelect: () => tell('export', { id: calendar.id }) }] : []),
      ...(calendar.leavable ? [{ id: 'leave', label: t('cal.leave'), icon: LogOutIcon, onSelect: aim('leave', calendar) }] : []),
      ...(mayDelete && calendar.owner === null && !calendar.isDefault ? [{ id: 'delete', label: t('cal.delete'), icon: Trash2Icon, danger: true, onSelect: aim('delete', calendar) }] : []),
    ]
  }
  const entries = (items: readonly CalendarInfo[]): SideEntry[] =>
    items.map((calendar) => ({
      id: calendar.id,
      label: calendar.name,
      icon: <Dot signal={signalFor(calendar.color)} />,
      check: { checked: calendar.isVisible, onChange: (visible) => props.onToggle(calendar.id, visible) },
      menuLabel: t('cal.manage.more', { name: calendar.name }),
      menu: menuOf(calendar),
    }))
  return (
    <div className="flex flex-col gap-2">
      <MiniMonth anchorDay={props.anchorDay} today={props.today} onPick={props.onPick} onMonth={props.onMonth} />
      <Button variant={props.findTimeOpen ? 'tonal' : 'text'} icon={UsersIcon} block align="start" aria-pressed={props.findTimeOpen} onClick={props.onFindTime}>
        {t('cal.ft.title')}
      </Button>
      <SideList title={t('cal.myCalendars')} items={entries(mine)} add={{ label: t('cal.manage.create'), onClick: () => patchManage({ target: { kind: 'create' } }) }} collapsible />
      {others.length > 0 ? <SideList title={t('cal.otherCalendars')} items={entries(others)} collapsible /> : null}
      <TimeSpent calendars={props.calendars} anchorDay={props.anchorDay} />
      <WorldClock />
      <FilePicker ref={picker} accept=".ics,.csv,text/calendar,text/csv" onFiles={(files) => files[0] && take(files[0])} />
      {manage.sharing ? <CalendarShareDialog calendar={manage.sharing} onClose={() => patchManage({ sharing: null })} /> : null}
      {manage.reminding ? <CalendarRemindersDialog calendar={manage.reminding} onClose={() => patchManage({ reminding: null })} /> : null}
      {manage.target ? <CalendarManager target={manage.target} onClose={() => patchManage({ target: null })} /> : null}
    </div>
  )
}
