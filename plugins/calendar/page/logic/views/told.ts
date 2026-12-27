import type { EntityChange } from '../engine/series'
import type { CalendarEnv } from '../state/env'
import { guestsLeft, guestsReached } from '../state/reached'

export function toldOf(changes: readonly EntityChange[], { t, myAddresses, myMail }: Pick<CalendarEnv, 't' | 'myAddresses' | 'myMail'>): string {
  const [left, reached] = [guestsLeft(changes, myAddresses, myMail !== null), guestsReached(changes, myAddresses, myMail !== null)]
  if (left > 0) return left === 1 ? t('cal.told.off.one') : t('cal.told.off.many', { n: left })
  if (reached > 0) return reached === 1 ? t('cal.told.one') : t('cal.told.many', { n: reached })
  return ''
}
