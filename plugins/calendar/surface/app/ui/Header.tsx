import { CalendarCheckIcon, ChevronLeftIcon, ChevronRightIcon, KeyboardIcon, MenuIcon, Redo2Icon, SettingsIcon, Undo2Icon } from 'lucide-react'
import { Button, IconButton } from '@/ui/Button'
import { Menu } from '@/ui/Menu'
import { SegmentedControl } from '@/ui/SegmentedControl'
import { useIsPhone, useIsTablet } from '@/ui/hooks/useMediaQuery'
import { Select } from '@/ui/kit/Select'
import { useEnv } from '../state/env'
import { VIEW_KEY, VIEW_ORDER, type ViewKind } from '../state/range'
import { SearchBox, type Pick } from './SearchBox'

type Props = {
  title: string
  view: ViewKind
  canUndo: boolean
  canRedo: boolean
  onView: (view: ViewKind) => void
  onStep: (direction: 1 | -1) => void
  onToday: () => void
  onShortcuts: () => void
  onSettings: () => void
  onMenu: () => void
  onFound: Pick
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
      <h1 aria-live="polite" className="min-w-0 truncate pl-1 text-base font-semibold">{props.title}</h1>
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
            { id: 'shortcuts', label: t('cal.shortcuts'), icon: KeyboardIcon, onSelect: props.onShortcuts },
          ]}
        />
      </div>
    </header>
  )
}
