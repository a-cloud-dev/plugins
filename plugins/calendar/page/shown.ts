export const VIEWS = ['day', '4days', 'week', 'workweek', 'month', 'year', 'agenda'] as const

export type Shown = { title: string; day: number | null; view: (typeof VIEWS)[number]; canUndo: boolean; canRedo: boolean; isSideOpen: boolean; isRound: boolean }

const WITHIN = ['new', 'find', 'view', 'side', 'settings'] as const

export type Asked = { event?: string | null; at?: number | null; title?: string | null } & { [key in (typeof WITHIN)[number]]?: string | null }

export function pathOf(asked: Asked): string {
  const wanted = Object.entries(asked).flatMap(([key, value]) => (value === null || value === undefined ? [] : [`${key}=${encodeURIComponent(String(value))}`]))
  return `/?${wanted.join('&')}`
}

export const isWithin = (asked: Asked): boolean => WITHIN.some((key) => typeof asked[key] === 'string')

export const placeOf = ({ view, day, isSideOpen }: Shown, asked: Asked) => (day !== null && isWithin(asked) ? { view, day, isSideOpen } : null)

export function atFirst(locale: string, usual: string, isNarrow: boolean): Shown {
  const view = isNarrow ? 'agenda' : (VIEWS.find((one) => one === usual) ?? 'week')
  const title = new Intl.DateTimeFormat(locale, isNarrow ? { month: 'long' } : { month: 'long', year: 'numeric' }).format(new Date())
  return { title, day: null, view, canUndo: false, canRedo: false, isSideOpen: !isNarrow, isRound: isNarrow }
}
