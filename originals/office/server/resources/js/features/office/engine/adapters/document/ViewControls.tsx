import { useT } from '@/i18n'
import { readStored, useStoredValue, writeStored } from '@/ui/hooks/useStoredValue'
import { ToolbarButton } from '@/ui/kit'
import { SpellCheckIcon } from 'lucide-react'
import type { AdapterContext } from '@/ui/editor/adapter'

export const AUTOCORRECT_KEY = 'editor.autocorrect'

export function autocorrectPreferred(): boolean {
  return readStored(AUTOCORRECT_KEY) !== 'off'
}

export function ViewControls({ session, readOnly, collab }: AdapterContext) {
  const t = useT()
  const on = useStoredValue(AUTOCORRECT_KEY, 'on') !== 'off'
  return (
    <ToolbarButton
      label={t('editor.autocorrect')}
      text={t('editor.autocorrect')}
      icon={<SpellCheckIcon className="size-4" />}
      pressed={on && !collab}
      disabled={readOnly || collab}
      onClick={() => {
        writeStored(AUTOCORRECT_KEY, on ? 'off' : 'on')
        session.setAutocorrect(!on)
      }}
    />
  )
}
