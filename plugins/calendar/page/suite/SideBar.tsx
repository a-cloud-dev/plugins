import { MonthPicker, NavAction, NavItem, NavSection, Dialog, Stack, Button, useState, type ComponentProps } from '@a-cloud/ui'
import { isOwn, type CalendarInfo } from '@/app/engine/model'
import { useEnv } from '@/app/state/env'
import type { Signal } from '@/ui/theme/signal'

export type Managed = 'offers' | 'days' | 'address' | 'share' | 'edit' | 'reminders' | 'import' | 'leave' | 'delete'
type Items = NonNullable<ComponentProps<'NavItem'>['menu']>

type Props = {
  calendars: readonly CalendarInfo[]
  signals: ReadonlyMap<string, Signal>
  day: string
  onDay: (day: string) => void
  onCreate: () => void
  onShow: (id: string, isShown: boolean) => void
  onManage: (what: Managed, calendar: string | null) => void
  onExport: (id: string) => void
  onDo: (command: string) => void
}

function menuOf(calendar: CalendarInfo, all: readonly CalendarInfo[], t: ReturnType<typeof useEnv>['t']): Items {
  const isAlone = calendar.isVisible && all.every((other) => other.id === calendar.id || !other.isVisible)
  const { mayAdmin, mayWriteAll, mayReadItems, mayDelete } = calendar.rights
  return [
    ...(calendar.feed?.failed ? [{ id: 'failed', label: t('cal.sub.failed'), icon: 'warning' as const, disabled: true }] : []),
    ...(all.length > 1 ? [{ id: 'only', label: t(isAlone ? 'cal.manage.all' : 'cal.manage.only'), icon: 'eye' as const }] : []),
    ...(mayAdmin ? [{ id: 'share', label: t('cal.share'), icon: 'share' as const }] : []),
    ...(mayAdmin ? [{ id: 'edit', label: t('cal.manage.edit'), icon: 'edit' as const }] : []),
    ...(mayReadItems ? [{ id: 'reminders', label: t('cal.reminders'), icon: 'bell' as const }] : []),
    ...(mayWriteAll ? [{ id: 'import', label: t('cal.import'), icon: 'upload' as const }] : []),
    ...(mayReadItems ? [{ id: 'export', label: t('cal.export'), icon: 'download' as const }] : []),
    ...(calendar.leavable ? [{ id: 'leave', label: t('cal.leave'), icon: 'close' as const }] : []),
    ...(mayDelete && calendar.owner === null && !calendar.isDefault ? [{ id: 'delete', label: t('cal.delete'), icon: 'trash' as const, danger: true }] : []),
  ]
}

const MANAGED: readonly Managed[] = ['share', 'edit', 'reminders', 'import', 'leave', 'delete']

export function SideBar({ calendars, signals, day, onDay, onCreate, onShow, onManage, onExport, onDo }: Props) {
  const { t, weekStart, prefs } = useEnv()
  const [isAdding, setAdding] = useState(false)
  const choose = (calendar: CalendarInfo) => (id: string) => {
    const isAlone = calendar.isVisible && calendars.every((other) => other.id === calendar.id || !other.isVisible)
    if (id === 'only') calendars.forEach((other) => (isAlone || other.id === calendar.id) !== other.isVisible && onShow(other.id, isAlone || other.id === calendar.id))
    if (id === 'export') onExport(calendar.id)
    const managed = MANAGED.find((one) => one === id)
    if (managed) onManage(managed, calendar.id)
  }
  const items = (shown: readonly CalendarInfo[]) =>
    shown.map((calendar) => (
      <NavItem key={calendar.id} label={calendar.name.slice(0, 500)} signal={signals.get(calendar.id) ?? 'blue'} pressed={calendar.isVisible} menu={menuOf(calendar, calendars, t)} onPress={() => onShow(calendar.id, !calendar.isVisible)} onChoose={choose(calendar)} />
    ))
  const add = (what: Managed) => () => {
    setAdding(false)
    onManage(what, null)
  }
  return (
    <>
      <NavAction label={t('cal.create')} icon="plus" onPress={onCreate} />
      <NavSection>
        <MonthPicker label={t('cal.goto')} value={day} weekStart={weekStart} weekNumbers={prefs.showWeekNumbers} onChange={onDay} />
      </NavSection>
      <NavSection>
        <NavItem label={t('cal.ft.title')} icon="people" onPress={() => onDo('findTime')} />
        <NavItem label={t('cal.tasks')} icon="checklist" onPress={() => onDo('tasks')} />
      </NavSection>
      <NavSection title={t('cal.myCalendars')} action={t('cal.manage.create')} onAction={() => onDo('calendar')}>{items(calendars.filter(isOwn))}</NavSection>
      <NavSection title={t('cal.otherCalendars')} action={t('cal.sub.more')} onAction={() => setAdding(true)}>{items(calendars.filter((calendar) => !isOwn(calendar)))}</NavSection>
      <NavSection>
        <NavItem label={t('cal.spent')} icon="timer" onPress={() => onDo('side')} />
        <NavItem label={t('cal.trash')} icon="trash" onPress={() => onDo('trash')} />
      </NavSection>
      <Dialog title={t('cal.sub.more')} open={isAdding} onClose={() => setAdding(false)}>
        <Stack gap={2}>
          <Button stretch onPress={add('offers')}>{t('cal.offers')}</Button>
          <Button stretch onPress={add('days')}>{t('cal.sub.days')}</Button>
          <Button stretch onPress={add('address')}>{t('cal.sub.address')}</Button>
        </Stack>
      </Dialog>
    </>
  )
}
