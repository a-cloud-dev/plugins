import { useFormat, useT } from '@a-cloud/ui'
import type { Difference } from '../shared/types.ts'

export function useDifferences() {
  const t = useT()
  const { fill, when } = useFormat()
  const shown = ({ field }: Difference, value: string) => (field === 'since' && /^\d{4}-\d\d-\d\d$/.test(value) ? when(value, 'date') : value)
  return (all: Difference[]) =>
    all
      .map((one) => {
        const [field, before, after] = [t(`field.${one.field}`), shown(one, one.before), shown(one, one.after)]
        if (before === '') return fill('difference.set', { field, after })
        return after === '' ? fill('difference.gone', { field, before }) : fill('difference', { field, before, after })
      })
      .join('; ')
}
