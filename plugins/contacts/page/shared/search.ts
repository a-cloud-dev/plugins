import { useT, useVisit } from '@a-cloud/ui'
import { listPath, withQuery } from './paths.ts'
import type { Query } from './types.ts'

const LONGEST = 200

type Sought = { query?: Query; directory?: string }

export function useSearch({ query, directory }: Sought, mayWrite: boolean, leave: (path: string) => void) {
  const t = useT()
  const visit = useVisit()
  const held = (directory ?? query?.q ?? '').slice(0, LONGEST)
  const isLive = directory !== undefined || query !== undefined
  const find = (typed: string) => {
    const q = typed.slice(0, LONGEST)
    return directory === undefined ? listPath({ ...query, q, page: 0 }) : withQuery('/directory', { q })
  }
  const commands = [
    { id: '/new', label: t('person.new'), icon: 'plus' as const },
    { id: '/exchange', label: t('nav.exchange'), icon: 'upload' as const },
  ]
  const follow = (typed: string) => {
    if (isLive && typed.slice(0, LONGEST) !== held) void visit('get', find(typed), undefined, { background: true })
  }
  return {
    search: { placeholder: t(directory === undefined ? 'search' : 'directory.search'), value: held, commands: mayWrite ? commands : [] },
    onSearch: (typed: string) => leave(find(typed)),
    onSearchChange: follow,
    onCommand: leave,
  }
}
