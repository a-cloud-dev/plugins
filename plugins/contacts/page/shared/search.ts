import { useT, useVisit } from '@a-cloud/ui'
import { listPath } from './paths.ts'
import type { Query } from './types.ts'

const LONGEST = 200

export function useSearch(query: Query | undefined, mayWrite: boolean) {
  const t = useT()
  const visit = useVisit()
  const find = (typed: string) => listPath({ ...query, q: typed.slice(0, LONGEST), page: 0 })
  const commands = [
    { id: '/new', label: t('person.new'), icon: 'plus' as const },
    { id: '/exchange', label: t('nav.exchange'), icon: 'upload' as const },
  ]
  const follow = (typed: string) => {
    if (query !== undefined && typed.slice(0, LONGEST) !== query.q) void visit('get', find(typed), undefined, { background: true })
  }
  return {
    search: { placeholder: t('search'), value: (query?.q ?? '').slice(0, LONGEST), commands: mayWrite ? commands : [] },
    onSearch: (typed: string) => void visit('get', find(typed)),
    onSearchChange: follow,
    onCommand: (path: string) => void visit('get', path),
  }
}
