export type Texts = (key: string) => string

export const short = (text: string, most = 400): string => (text.length > most ? `${text.slice(0, most - 1).replace(/[\ud800-\udbff]$/, '')}…` : text)

const LONGEST_FIELD = 20_000

export const fits = (held: object | string): boolean => (typeof held === 'string' ? held.length <= LONGEST_FIELD : Object.values(held).every((one) => (typeof one === 'string' || (typeof one === 'object' && one !== null) ? fits(one) : true)))

const LONGEST_PATH = 2000
const EMPTY = ['tel:', 'sms:', 'mailto:']

export const link = (path: string | null, most = LONGEST_PATH): string | undefined => (path === null || path.length > most || EMPTY.includes(path) ? undefined : path)

type Pages = { page: number; total: number }

export function pageOf({ page, total }: Pages, most: number) {
  const from = page * most + 1
  return total > most ? { from, to: Math.min(from + most - 1, total), total } : undefined
}

export const turned = (page: number, way: 'previous' | 'next'): number => page + (way === 'next' ? 1 : -1)
