import { TextCursorInputIcon } from 'lucide-react'
import { useT } from '@/i18n'
import { ToolbarButton } from '@/ui/kit'
import type { AdapterContext } from '@/ui/editor/adapter'
import { DRAW_TEXT } from './drawModel'

export function DrawControls({ readOnly, panel, setPanel }: AdapterContext) {
  const t = useT()
  const armed = panel === DRAW_TEXT
  return <ToolbarButton label={t('office.deck.drawTextBox')} text={t('office.deck.drawTextBox')} icon={<TextCursorInputIcon className="size-4" />} pressed={armed} disabled={readOnly} onClick={() => setPanel?.(armed ? null : DRAW_TEXT)} />
}
