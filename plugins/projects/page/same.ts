import { useMemo } from '@a-cloud/ui'

export function useSame<T>(value: T): T {
  const written = JSON.stringify(value)
  return useMemo(() => value, [written])
}
