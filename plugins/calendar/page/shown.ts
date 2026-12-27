export const VIEWS = ['day', '4days', 'week', 'workweek', 'month', 'year', 'agenda'] as const

const WITHIN = ['new', 'find', 'view', 'side', 'settings'] as const

export type Asked = { event?: string | null; at?: number | null; title?: string | null } & { [key in (typeof WITHIN)[number]]?: string | null }

export function pathOf(asked: Asked): string {
  const wanted = Object.entries(asked).flatMap(([key, value]) => (value === null || value === undefined ? [] : [`${key}=${encodeURIComponent(String(value))}`]))
  return `/?${wanted.join('&')}`
}
