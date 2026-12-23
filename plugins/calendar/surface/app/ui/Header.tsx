import { useState } from 'react'
import { CalendarCheckIcon, ChevronDownIcon, ChevronLeftIcon, ChevronRightIcon, KeyboardIcon, MenuIcon, PrinterIcon, Redo2Icon, SettingsIcon, Undo2Icon } from 'lucide-react'
import { Button, IconButton } from '@/ui/Button'
import { Menu } from '@/ui/Menu'
import { Popover } from '@/ui/Popover'
import { SegmentedControl } from '@/ui/SegmentedControl'
import { useIsPhone, useIsTablet } from '@/ui/hooks/useMediaQuery'
import { Select } from '@/ui/kit/Select'
import { useEnv } from '../state/env'
import { VIEW_KEY, VIEW_ORDER, type ViewKind } from '../state/range'
import { MiniMonth } from './MiniMonth'
import { SearchBox, type Pick as Found } from './SearchBox'

type Props = {
  title: string
  anchorDay: number
  today: number
  onDay: (day: number) => void
  view: ViewKind
  canUndo: boolean
  canRedo: boolean
  onView: (view: ViewKind) => void
  onStep: (direction: 1 | -1) => void
  onToday: () => void
  onShortcuts: () => void
  onPrint: () => void
  onSettings: () => void
  onMenu: () => void
  onFound: Found
}

function ViewChoice({ view, onView }: ViewProps) {
  const { t } = useEnv()
  const compact = useIsTablet()
  if (compact) return <Select label={t('cal.view.label')} value={view} options={VIEW_ORDER.map((id) => ({ value: id, label: t(`cal.view.${id}`) }))} onChange={onView} />
  return (
    <SegmentedControl
      label={t('cal.view.label')}
      value={view}
      items={VIEW_ORDER.map((id) => ({ id, label: t(`cal.view.${id}`), shortcut: VIEW_KEY[id] }))}
      onChange={(id) => {
        const next = VIEW_ORDER.find((candidate) => candidate === id)
        if (next) onView(next)
      }}
    />
  )
}

type ViewProps = { view: ViewKind; onView: (view: ViewKind) => void }

function TitleMonth({ title, anchorDay, today, onDay }: Pick<Props, 'title' | 'anchorDay' | 'today' | 'onDay'>) {
  const { t } = useEnv()
  const phone = useIsPhone()
  const [open, setOpen] = useState(false)
  return (
    <Popover
      label={t('cal.mini.label')}
      open={open}
      onOpenChange={setOpen}
      width={256}
      trigger={
        <Button compact endIcon={phone ? undefined : ChevronDownIcon} aria-label={`${title}, ${t('cal.mini.label')}`}>
          <span className="truncate text-base font-semibold text-foreground">{title}</span>
        </Button>
      }
    >
      <MiniMonth
        anchorDay={anchorDay}
        today={today}
        onMonth={onDay}
        onPick={(day) => {
          setOpen(false)
          onDay(day)
        }}
      />
    </Popover>
  )
}

export function Header(props: Props) {
  const { t, store } = useEnv()
  const phone = useIsPhone()
  const compact = useIsTablet()
  return (
    <header className="flex h-toolbar shrink-0 items-center gap-1 border-b border-border px-2 md:px-3">
      <IconButton small icon={MenuIcon} label={t('cal.menu')} onClick={props.onMenu} />
      {phone ? (
        <IconButton small icon={CalendarCheckIcon} label={t('cal.today')} onClick={props.onToday} />
      ) : (
        <Button variant="neutral" compact onClick={props.onToday}>
          {t('cal.today')}
        </Button>
      )}
      <IconButton small icon={ChevronLeftIcon} label={t('cal.previous')} onClick={() => props.onStep(-1)} />
      <IconButton small icon={ChevronRightIcon} label={t('cal.next')} onClick={() => props.onStep(1)} />
      <h1 aria-live="polite" className="flex min-w-0 items-center">
        <TitleMonth title={props.title} anchorDay={props.anchorDay} today={props.today} onDay={props.onDay} />
      </h1>
      <div className="ml-auto flex shrink-0 items-center gap-1">
        <SearchBox onPick={props.onFound} />
        {phone ? null : <IconButton small icon={Undo2Icon} label={`${t('cal.undo')} (Ctrl+Z)`} disabled={!props.canUndo} onClick={() => store.undo()} />}
        {compact ? null : <IconButton small icon={Redo2Icon} label={`${t('cal.redo')} (Ctrl+Shift+Z)`} disabled={!props.canRedo} onClick={() => store.redo()} />}
        <ViewChoice view={props.view} onView={props.onView} />
        <Menu
          align="end"
          trigger={<IconButton small icon={SettingsIcon} label={t('cal.settings')} tipAlign="end" />}
          entries={[
            { id: 'settings', label: t('cal.settings.open'), icon: SettingsIcon, onSelect: props.onSettings },
            { id: 'print', label: t('cal.print'), icon: PrinterIcon, onSelect: props.onPrint },
            { id: 'shortcuts', label: t('cal.shortcuts'), icon: KeyboardIcon, onSelect: props.onShortcuts },
          ]}
        />
      </div>
    </header>
  )
}
