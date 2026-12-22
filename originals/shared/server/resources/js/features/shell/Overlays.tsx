import { Suspense, lazy } from 'react'
import { router, usePage, usePoll } from '@inertiajs/react'
import { visibleApps } from '@/apps/registry'
import { useT } from '@/i18n'
import { useAccountTheme } from '@/ui/hooks/theme'
import { accessStateFor } from '@/ui/useAccess'
import { useHotkeyDispatcher, useRegisterHotkeys, type Hotkey } from '@/ui/hooks/hotkeys'
import { toggleCompanion, toggleCompanionAi, useCompanionLast, useCompanionTab } from './companionState'
import { openOverlay, useOverlay } from './overlayState'
import { useRecordRecent } from '@/ui/hooks/recentItems'

const Palette = lazy(() => import('./Palette').then((m) => ({ default: m.Palette })))
const HotkeyHelp = lazy(() => import('@/ui/HotkeyHelp').then((m) => ({ default: m.HotkeyHelp })))

const POLL_MS = 60_000
const GO_KEYS: Record<string, string> = { home: 'g h', files: 'g f', mail: 'g e', chat: 'g t', calendar: 'g c', meet: 'g m', contacts: 'g o', wiki: 'g w', projects: 'g p' }

export function Overlays() {
  const t = useT()
  const { component, props } = usePage()
  const overlay = useOverlay()
  const companionTab = useCompanionTab()
  const companionLast = useCompanionLast()
  const isAdmin = props.me?.isAdmin === true
  const calls = props.calls
  useRecordRecent()
  usePoll(POLL_MS, { only: component === 'home/Home' ? ['notifications', 'badges', 'mail', 'chat'] : ['notifications', 'badges'] })
  useAccountTheme(props.preferences?.theme)
  useHotkeyDispatcher()
  const hotkeys: Hotkey[] = (() => {
    const general = t('shell.hotkeys.general')
    const navigation = t('shell.hotkeys.navigation')
    const jumps = visibleApps(isAdmin, calls, props.instance?.disabledApps, props.access)
      .filter((app) => accessStateFor(props.access, app.id).allowed)
      .flatMap((app) => {
      const keys = GO_KEYS[app.id]
      return keys ? [{ id: `go.${app.id}`, keys, label: t('shell.hotkeys.go', { app: t(app.label) }), group: navigation, run: () => router.visit(app.home) }] : []
    })
    return [
      { id: 'palette', keys: 'mod+k', label: t('shell.hotkeys.palette'), group: general, global: true, run: () => openOverlay('palette') },
      ...(props.aiEnabled === true ? [{ id: 'ai', keys: 'g a', label: t('shell.hotkeys.ai'), group: general, run: () => toggleCompanionAi(companionTab) }] : []),
      { id: 'companion', keys: 'g s', label: t('shell.hotkeys.companion'), group: general, run: () => toggleCompanion(companionTab, companionLast) },
      { id: 'help', keys: '?', label: t('shell.hotkeys.help'), group: general, run: () => openOverlay('help') },
      ...jumps,
    ]
  })()
  useRegisterHotkeys(hotkeys)
  return (
    <Suspense fallback={null}>
      {overlay === 'palette' ? <Palette /> : null}
      {overlay === 'help' ? <HotkeyHelp open onOpenChange={(next) => openOverlay(next ? 'help' : null)} title={t('shell.hotkeys.title')} closeLabel={t('common.close')} /> : null}
    </Suspense>
  )
}
