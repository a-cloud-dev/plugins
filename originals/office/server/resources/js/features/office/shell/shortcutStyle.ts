import { useT } from '@/i18n'
import type { ShortcutStyle } from '../commands/shortcuts'
import { useIsApple } from '../commands/platform'

export function useShortcutStyle(): ShortcutStyle {
  const t = useT()
  return { apple: useIsApple(), ctrl: t('office.key.ctrl'), shift: t('office.key.shift') }
}
