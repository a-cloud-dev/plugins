import { useEffect, useReducer } from 'react'
import { BellIcon, CircleCheckIcon, EyeIcon, DownloadIcon, LinkIcon, LogOutIcon, PartyPopperIcon, PencilIcon, PlusIcon, Trash2Icon, UploadIcon, UserPlusIcon, UsersIcon } from 'lucide-react'
import { hear, tell } from '@/host/link'
import { Button } from '@/ui/Button'
import type { MenuEntry } from '@/ui/Menu'
import { SideList, type SideEntry } from '@/ui/SideList'
import { Dot } from '@/ui/kit/Dot'
import { isOwn, type CalendarInfo } from '../engine/model'
import { useEnv } from '../state/env'
import { CalendarManager, type ManageTarget } from './CalendarManager'
import { CalendarShareDialog } from './CalendarShareDialog'
import { CalendarRemindersDialog } from './CalendarRemindersDialog'
import { MiniMonth } from './MiniMonth'
import { OfferedCalendars } from './OfferedCalendars'
import { signalFor } from './palette'
import { AddressDialog, HolidaysDialog } from './SubscribeDialog'
import { TimeSpent } from './TimeSpent'
import { ImportPicker } from './ImportPicker'
import { useImport } from './useImport'
import { WorldClock } from './WorldClock'

type Props = {
  calendars: readonly CalendarInfo[]
  anchorDay: number
  today: number
  findTimeOpen: boolean
  onFindTime: () => void
  tasksOpen: boolean
  onTasks: () => void
  onTrash: () => void
  onCreate?: () => void
  onPick: (day: number) => void
  onMonth: (day: number) => void
  onToggle: (id: string, visible: boolean) => void
}

type Managed = { what: string; calendar: string | null }
type Manage = { target: ManageTarget | null; sharing: CalendarInfo | null; reminding: CalendarInfo | null; adding: 'offers' | 'days' | 'address' | null }
const mergeManage = (state: Manage, change: Partial<Manage>): Manage => ({ ...state, ...change })

export function Sidebar(props: Props) {
  const { t } = useEnv()
  const { picker, start, take } = useImport()
  const [manage, patchManage] = useReducer(mergeManage, { target: null, sharing: null, reminding: null, adding: null })
  const mine = props.calendars.filter(isOwn)
  const others = props.calendars.filter((calendar) => !isOwn(calendar))
  const aim = (kind: 'edit' | 'delete' | 'leave', calendar: CalendarInfo) => () => patchManage({ target: { kind, calendar } })
  useEffect(() => hear<Managed>('manage', ({ what, calendar: id }) => {
    const calendar = props.calendars.find((one) => one.id === id)
    if (what === 'offers' || what === 'days' || what === 'address') patchManage({ adding: what })
    if (calendar && what === 'share') patchManage({ sharing: calendar })
    if (calendar && what === 'reminders') patchManage({ reminding: calendar })
    if (calendar && (what === 'edit' || what === 'delete' || what === 'leave')) patchManage({ target: { kind: what, calendar } })
  }))
  const menuOf = (calendar: CalendarInfo): MenuEntry[] => {
    const isAlone = calendar.isVisible && props.calendars.every((other) => other.id === calendar.id || !other.isVisible)
    const showing = (wanted: (id: string) => boolean) => () => props.calendars.filter((other) => other.isVisible !== wanted(other.id)).forEach((other) => props.onToggle(other.id, wanted(other.id)))
    const { mayAdmin, mayWriteAll, mayReadItems, mayDelete } = calendar.rights
    return [
      ...(props.calendars.length > 1 ? [{ id: 'only', label: t(isAlone ? 'cal.manage.all' : 'cal.manage.only'), icon: EyeIcon, onSelect: showing((id) => isAlone || id === calendar.id) }] : []),
      ...(mayAdmin ? [{ id: 'share', label: t('cal.share'), icon: UserPlusIcon, onSelect: () => patchManage({ sharing: calendar }) }] : []),
      ...(mayAdmin ? [{ id: 'edit', label: t('cal.manage.edit'), icon: PencilIcon, onSelect: aim('edit', calendar) }] : []),
      ...(mayReadItems ? [{ id: 'reminders', label: t('cal.reminders'), icon: BellIcon, onSelect: () => patchManage({ reminding: calendar }) }] : []),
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
      warning: calendar.feed?.failed ? t('cal.sub.failed') : undefined,
      menuLabel: t('cal.manage.more', { name: calendar.name }),
      menu: menuOf(calendar),
    }))
  const more: MenuEntry[] = [
    { id: 'offers', label: t('cal.offers'), icon: UsersIcon, onSelect: () => patchManage({ adding: 'offers' }) },
    { id: 'days', label: t('cal.sub.days'), icon: PartyPopperIcon, onSelect: () => patchManage({ adding: 'days' }) },
    { id: 'address', label: t('cal.sub.address'), icon: LinkIcon, onSelect: () => patchManage({ adding: 'address' }) },
  ]
  const added = () => patchManage({ adding: null })
  return (
    <div className="flex flex-col gap-2">
      {props.onCreate ? <Button variant="filled" large icon={PlusIcon} onClick={props.onCreate}>{t('cal.create')}</Button> : null}
      <MiniMonth anchorDay={props.anchorDay} today={props.today} onPick={props.onPick} onMonth={props.onMonth} />
      <Button variant={props.findTimeOpen ? 'tonal' : 'text'} icon={UsersIcon} block align="start" aria-pressed={props.findTimeOpen} onClick={props.onFindTime}>
        {t('cal.ft.title')}
      </Button>
      <Button variant={props.tasksOpen ? 'tonal' : 'text'} icon={CircleCheckIcon} block align="start" aria-pressed={props.tasksOpen} onClick={props.onTasks}>
        {t('cal.tasks')}
      </Button>
      <SideList title={t('cal.myCalendars')} items={entries(mine)} add={{ label: t('cal.manage.create'), onClick: () => patchManage({ target: { kind: 'create' } }) }} collapsible />
      <SideList title={t('cal.otherCalendars')} items={entries(others)} add={{ label: t('cal.sub.more'), entries: more }} collapsible />
      <TimeSpent calendars={props.calendars} anchorDay={props.anchorDay} />
      <WorldClock />
      <Button variant="text" icon={Trash2Icon} block align="start" onClick={props.onTrash}>
        {t('cal.trash')}
      </Button>
      <ImportPicker picker={picker} onFile={take} />
      {manage.adding === 'offers' ? <OfferedCalendars onClose={added} /> : null}
      {manage.adding === 'days' ? <HolidaysDialog onClose={added} /> : null}
      {manage.adding === 'address' ? <AddressDialog onClose={added} /> : null}
      {manage.sharing ? <CalendarShareDialog calendar={manage.sharing} onClose={() => patchManage({ sharing: null })} /> : null}
      {manage.reminding ? <CalendarRemindersDialog calendar={manage.reminding} onClose={() => patchManage({ reminding: null })} /> : null}
      {manage.target ? <CalendarManager target={manage.target} onClose={() => patchManage({ target: null })} /> : null}
    </div>
  )
}
