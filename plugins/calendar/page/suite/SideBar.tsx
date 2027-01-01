import { MonthPicker, NavAction, NavItem, NavSection, Dialog, Stack, Button, type ComponentProps } from '@a-cloud/ui'
import { isTrouble } from '@/data/feeds'
import { isOwn, type CalendarInfo } from '@/engine/model'
import { useEnv } from '@/state/env'
import { dayNumberOf, zoneTable } from '@/engine/time'
import type { Signal } from '@/theme/signal'
import { CALENDAR_COLORS, signalFor } from '@/ui/palette'
import { hexOf } from './colours.ts'
import type { Managed } from './Managing.tsx'

type Items = NonNullable<ComponentProps<'NavItem'>['menu']>

type Props = {
  calendars: readonly CalendarInfo[]
  signals: ReadonlyMap<string, Signal>
  day: string
  onDay: (day: string) => void
  onCreate: () => void
  onShow: (id: string, isShown: boolean) => void
  onManage: (what: Managed, calendar: string | null) => void
  onPaint: (calendar: CalendarInfo, color: string) => void
  onExport: (id: string) => void
  onReread: (id: string) => void
  onDo: (command: string) => void
  onTasks: () => void
  isTasks: boolean
  onBack: () => void
  isAdding: boolean
  onAdding: (isAdding: boolean) => void
}

function menuOf(calendar: CalendarInfo, all: readonly CalendarInfo[], t: ReturnType<typeof useEnv>['t']): Items {
  const isAlone = calendar.isVisible && all.every((other) => other.id === calendar.id || !other.isVisible)
  const { mayAdmin, mayWriteAll, mayReadItems, mayDelete } = calendar.rights
  const only = all.length > 1 ? [{ id: 'only', label: t(isAlone ? 'cal.manage.all' : 'cal.manage.only'), icon: 'eye' as const }] : []
  if (calendar.kind === 'birthdays') return only
  return [
    ...only,
    ...(mayAdmin ? [{ id: 'share', label: t('cal.share'), icon: 'share' as const }] : []),
    { id: 'colour', label: t('cal.manage.color'), icon: 'theme', items: CALENDAR_COLORS.map(({ signal }) => ({ id: `colour:${signal}`, label: t(`cal.color.${signal}`), signal, checked: signalFor(calendar.color) === signal })) },
    ...(mayAdmin ? [{ id: 'edit', label: t('cal.manage.edit'), icon: 'edit' as const }] : []),
    ...(mayReadItems ? [{ id: 'reminders', label: t('cal.reminders'), icon: 'bell' as const }] : []),
    ...(mayWriteAll ? [{ id: 'import', label: t('cal.import'), icon: 'upload' as const }] : []),
    ...(mayReadItems ? [{ id: 'export', label: t('cal.export'), icon: 'download' as const }] : []),
    ...(calendar.leavable ? [{ id: 'leave', label: t('cal.leave'), icon: 'close' as const }] : []),
    ...(mayDelete && calendar.owner === null && !calendar.isDefault ? [{ id: 'delete', label: t('cal.delete'), icon: 'trash' as const, danger: true }] : []),
  ]
}

const MANAGED: readonly Managed[] = ['share', 'edit', 'reminders', 'import', 'leave', 'delete']

const cityOf = (zone: string) => zone.slice(zone.lastIndexOf('/') + 1).replaceAll('_', ' ')

function Clocks({ onPress }: { onPress: () => void }) {
  const { t, fmt, now, prefs, displayZone } = useEnv()
  if (prefs.clocks.length === 0) return null
  const dayIn = (zone: string) => dayNumberOf(zoneTable(zone).instantToLocal(now))
  const timeIn = (zone: string) => `${dayIn(zone) === dayIn(displayZone) ? '' : `${fmt.weekdayShort(dayIn(zone))} `}${fmt.timeIn(now, zone)}`
  return <NavSection title={t('cal.clocks')}>{prefs.clocks.map((zone) => <NavItem key={zone} label={`${cityOf(zone)} ${timeIn(zone)}`} icon="clock" onPress={onPress} />)}</NavSection>
}

export function SideBar({ calendars, signals, day, onDay, onCreate, onShow, onPaint, onManage, onExport, onReread, onDo, onTasks, isTasks, onBack, isAdding, onAdding: setAdding }: Props) {
  const { t, weekStart, prefs } = useEnv()
  const choose = (calendar: CalendarInfo) => (id: string) => {
    const isAlone = calendar.isVisible && calendars.every((other) => other.id === calendar.id || !other.isVisible)
    if (id === 'only') calendars.forEach((other) => (isAlone || other.id === calendar.id) !== other.isVisible && onShow(other.id, isAlone || other.id === calendar.id))
    if (id === 'export') onExport(calendar.id)
    const color = id.startsWith('colour:') ? hexOf(id.slice(7)) : null
    if (color !== null) onPaint(calendar, color)
    const managed = MANAGED.find((one) => one === id)
    if (managed) onManage(managed, calendar.id)
  }
  const problemOf = ({ feed }: CalendarInfo) => (feed && isTrouble(feed.failed) ? { problem: { text: t(`cal.sub.${feed.failed}`), action: t('cal.load.retry') } } : {})
  const items = (shown: readonly CalendarInfo[]) =>
    shown.map((calendar) => (
      <NavItem key={calendar.id} label={calendar.name.slice(0, 500)} signal={signals.get(calendar.id) ?? 'blue'} pressed={calendar.isVisible} menu={menuOf(calendar, calendars, t)} onPress={() => onShow(calendar.id, !calendar.isVisible)} onChoose={choose(calendar)} {...problemOf(calendar)} onProblem={() => onReread(calendar.id)} />
    ))
  const add = (what: Managed) => () => {
    setAdding(false)
    onManage(what, null)
  }
  if (isTasks) {
    return (
      <NavSection>
        <NavItem label={t('cal.tasks.calendar')} icon="calendar" onPress={onBack} />
      </NavSection>
    )
  }
  return (
    <>
      <NavAction label={t('cal.create')} icon="plus" onPress={onCreate} />
      <NavSection>
        <MonthPicker label={t('cal.goto')} value={day} weekStart={weekStart} weekNumbers={prefs.showWeekNumbers} onChange={onDay} />
      </NavSection>
      <NavSection>
        <NavItem label={t('cal.ft.title')} icon="people" onPress={() => onDo('findTime')} />
        <NavItem label={t('cal.tasks')} icon="checklist" onPress={onTasks} />
      </NavSection>
      <NavSection title={t('cal.myCalendars')} action={t('cal.manage.create')} onAction={() => onManage('create', null)}>{items(calendars.filter(isOwn))}</NavSection>
      <NavSection title={t('cal.otherCalendars')} action={t('cal.sub.more')} onAction={() => setAdding(true)}>{items(calendars.filter((calendar) => !isOwn(calendar)))}</NavSection>
      <NavSection>
        <NavItem label={t('cal.spent')} icon="timer" onPress={() => onDo('spent')} />
        <NavItem label={t('cal.trash')} icon="trash" onPress={() => onDo('trash')} />
      </NavSection>
      <Clocks onPress={() => onDo('settings')} />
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
