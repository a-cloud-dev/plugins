import { getLocale } from '@/i18n/locale'
import { notify } from '@/ui/hooks/snackbar'
import { chatTranslator } from './messages'

export function notifyFailure(retry?: () => void): void {
  const t = chatTranslator(getLocale())
  notify(t('chat.failedAction'), { tone: 'error', action: retry ? { label: t('chat.retry'), run: retry } : undefined })
}
