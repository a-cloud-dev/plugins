import { useState } from 'react'
import { AppHeader } from '@/ui/AppHeader'
import { Button, IconButton } from '@/ui/Button'
import { Dialog } from '@/ui/Dialog'
import { Menu } from '@/ui/Menu'
import { SegmentedControl } from '@/ui/SegmentedControl'
import { Combobox } from '@/ui/kit/Combobox'
import { Select } from '@/ui/kit/Select'
import { useIsTablet } from '@/ui/hooks/useMediaQuery'
import { useEnv } from '../state/env'
import { VIEW_ORDER, type ViewKind } from '../state/range'
import { ChevronLeftIcon, ChevronRightIcon, KeyboardIcon, Redo2Icon, SettingsIcon, Undo2Icon } from 'lucide-react'

type Props = {
  title: string
  view: ViewKind
  canUndo: boolean
  canRedo: boolean
  secondZone: string | null
  zones: readonly string[]
  onView: (view: ViewKind) => void
  onPrev: () => void
  onNext: () => void
  onToday: () => void
  onUndo: () => void
  onRedo: () => void
  onSecondZone: (zone: string | null) => void
  onShortcuts: () => void
  onSettings: () => void
}

const VIEW_KEYS: Partial<Record<ViewKind, string>> = { day: 'd', '4days': '4', week: 'w', workweek: '5', month: 'm', year: 'y', agenda: 'a' }

export function Header(props: Props) {
  const { t } = useEnv()
  const [zoneOpen, setZoneOpen] = useState(false)
  const compact = useIsTablet()
  const views = VIEW_ORDER.map((view) => ({ id: view, label: t(`cal.view.${view}`), shortcut: VIEW_KEYS[view] }))
  return (
    <AppHeader
      title={props.title}
      live
      actions={
        <>
          {compact ? null : (
            <div className="flex items-center">
              <IconButton small icon={Undo2Icon} label={`${t('cal.undo')} (Ctrl+Z)`} disabled={!props.canUndo} onClick={props.onUndo} />
              <IconButton small icon={Redo2Icon} label={`${t('cal.redo')} (Ctrl+Shift+Z)`} disabled={!props.canRedo} onClick={props.onRedo} />
            </div>
          )}
          {compact ? (
            <Select label={t('cal.view.label')} value={props.view} options={VIEW_ORDER.map((view) => ({ value: view, label: t(`cal.view.${view}`) }))} onChange={props.onView} width={96} />
          ) : (
            <SegmentedControl
              label={t('cal.view.label')}
              value={props.view}
              items={views}
              onChange={(id) => {
                const next = VIEW_ORDER.find((view) => view === id)
                if (next) props.onView(next)
              }}
            />
          )}
          <Menu
            align="end"
            trigger={<IconButton small icon={SettingsIcon} label={t('cal.settings')} tipAlign="end" />}
            entries={[
              { id: 'settings', label: t('cal.settings.open'), icon: SettingsIcon, onSelect: props.onSettings },
              { id: 'shortcuts', label: t('cal.shortcuts'), icon: KeyboardIcon, onSelect: props.onShortcuts },
              { kind: 'separator', id: 'separator' },
              { id: 'zone', label: `${t('cal.zone.second')}: ${props.secondZone ?? t('cal.zone.none')}`, onSelect: () => setZoneOpen(true) },
            ]}
          />
          <Dialog open={zoneOpen} onOpenChange={setZoneOpen} title={t('cal.zone.second')} width={360}>
            <Combobox
              label={t('cal.zone.second')}
              width={312}
              value={props.secondZone ?? ''}
              options={[{ value: '', label: t('cal.zone.none'), text: t('cal.zone.none') }, ...props.zones.map((zone) => ({ value: zone, label: zone, text: zone }))]}
              onChange={(zone) => {
                props.onSecondZone(zone === '' ? null : zone)
                setZoneOpen(false)
              }}
            />
          </Dialog>
        </>
      }
    >
      <div className="flex shrink-0 items-center gap-0.5">
        <IconButton small icon={ChevronLeftIcon} label={t('cal.previous')} onClick={props.onPrev} />
        <Button variant="neutral" compact onClick={props.onToday}>
          {t('cal.today')}
        </Button>
        <IconButton small icon={ChevronRightIcon} label={t('cal.next')} onClick={props.onNext} />
      </div>
    </AppHeader>
  )
}
