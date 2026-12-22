import { useState } from 'react'
import { PresentationIcon } from 'lucide-react'
import { useT } from '@/i18n'
import { ToolbarButton } from '@/ui/kit'
import type { AdapterContext } from '@/ui/editor/adapter'
import { SlideShow } from './SlideShow'

export function PresentControls({ session }: AdapterContext) {
  const t = useT()
  const [running, setRunning] = useState(false)
  return (
    <>
      <ToolbarButton label={t('office.deck.present')} text={t('office.deck.present')} icon={<PresentationIcon className="size-4" />} onClick={() => setRunning(true)} />
      {running ? <SlideShow session={session} onExit={() => setRunning(false)} /> : null}
    </>
  )
}
