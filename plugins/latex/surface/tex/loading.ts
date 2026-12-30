import type { Words } from '../core/words.ts'
import type { Loading } from './typesetter.ts'

export function loadingOf({ loaded, total }: Loading, locale: string): Words {
  const amount = new Intl.NumberFormat(locale, { minimumFractionDigits: 1, maximumFractionDigits: 1 })
  const [now, all] = [loaded, total].map((bytes) => amount.format(bytes / 1e6))
  return [`Loading, ${now} of ${all} MB`, `Wird geladen, ${now} von ${all} MB`]
}
