import type { Query } from './types.ts'

export function withQuery(path: string, values: Record<string, string | number | undefined>): string {
  const kept = Object.entries(values).filter(([, value]) => value !== undefined && value !== '' && value !== 0)
  const written = kept.map(([name, value]) => `${name}=${encodeURIComponent(String(value))}`)
  return written.length === 0 ? path : `${path}?${written.join('&')}`
}

export const listPath = (query: Partial<Query>): string => withQuery('/', { ...query })
