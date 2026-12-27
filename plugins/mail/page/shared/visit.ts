import { useShared, useT, useVisit } from '@a-cloud/ui'

type Visit = ReturnType<typeof useVisit>

export const isLost = (reason = ''): boolean => reason.startsWith('failed')

export const useLost = () => useShared('visit.lost', '')

export function useGoing(): Visit {
  const t = useT()
  const visit = useVisit()
  const [, setLost] = useLost()
  return async (method, path, data, options) => {
    const isOwn = options?.background !== true
    if (isOwn) setLost('')
    const errors = await visit(method, path, data, options)
    if (isOwn && isLost(errors.visit)) setLost(t('failed'))
    return errors
  }
}
