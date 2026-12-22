import { usePage } from '@inertiajs/react'
import { useT } from '@/i18n'
import { IconButton } from '@/ui/Button'
import { useIsPhone } from '@/ui/hooks/useMediaQuery'
import { toggleCompanion, toggleCompanionAi, useCompanionLast, useCompanionTab } from './companionState'
import { CreateMenu } from './CreateMenu'
import { Notifications } from './Notifications'
import { openOverlay } from './overlayState'
import { PanelRightIcon, SearchIcon, SparklesIcon } from 'lucide-react'

export function BarActions({ create }: { create: boolean }) {
  const t = useT()
  const phone = useIsPhone()
  const aiEnabled = usePage().props.aiEnabled === true
  const tab = useCompanionTab()
  const last = useCompanionLast()
  return (
    <>
      {phone ? <IconButton icon={SearchIcon} label={t('shell.search')} onClick={() => openOverlay('palette')} /> : null}
      {create ? <CreateMenu compact={phone} /> : null}
      {aiEnabled ? (
        <IconButton
          icon={SparklesIcon}
          label={t('shell.ai.open')}
          aria-pressed={tab === 'ai'}
          className={tab === 'ai' ? 'bg-accent text-primary' : 'text-primary'}
          onClick={() => toggleCompanionAi(tab)}
        />
      ) : null}
      <IconButton
        icon={PanelRightIcon}
        label={t('shell.companion.toggle')}
        aria-pressed={tab !== null}
        className={tab !== null ? 'bg-accent' : undefined}
        onClick={() => toggleCompanion(tab, last)}
      />
      <Notifications />
    </>
  )
}
