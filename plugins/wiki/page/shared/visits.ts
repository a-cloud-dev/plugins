import { useT, useVisit } from '@a-cloud/ui'

type Visit = ReturnType<typeof useVisit>
type Errors = Awaited<ReturnType<Visit>>

const LOST = /^failed \d+$/

export const isLost = (failure: string): boolean => LOST.test(failure)

export const inWords = ({ visit, ...errors }: Errors, t: (key: string) => string): Errors => (visit === undefined ? errors : { ...errors, visit: isLost(visit) ? t('act.lost') : visit })

export function useWrite(): Visit {
  const t = useT()
  const visit = useVisit()
  return async (...order) => inWords(await visit(...order), t)
}
