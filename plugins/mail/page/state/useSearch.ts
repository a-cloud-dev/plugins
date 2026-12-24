import { useCall, useRef, useState, useT, useVisit } from '@a-cloud/ui'
import type { GetPath } from '../generated.ts'
import { fill } from '../shared/format.ts'
import { mailPath, placePath, type Where } from '../shared/paths.ts'
import type { Contact } from '../shared/types.ts'

const MOST = 5
const LONGEST = 500
const NAMED = 200
const FROM = 'from-'

export function useSearch(where: Where, onCompose?: () => void) {
  const t = useT()
  const visit = useVisit()
  const call = useCall()
  const [isOpen, setOpen] = useState(false)
  const [people, setPeople] = useState<Contact[]>([])
  const asked = useRef('')

  const find = (query: string) => {
    setOpen(false)
    setPeople([])
    asked.current = ''
    void visit('get', query.trim() === '' ? placePath(where.place) : mailPath({ place: 'inbox', query: query.trim(), unread: false }))
  }
  const suggest = async (words: string) => {
    const text = words.trim()
    asked.current = text
    if (text.length < 2 || /[:"\s]/.test(text)) return setPeople([])
    const { data } = await call('get', `/suggest?text=${encodeURIComponent(text)}` as GetPath)
    if (asked.current === text) setPeople(((data as unknown as Contact[] | undefined) ?? []).slice(0, MOST))
  }
  const choose = (id: string) => {
    if (id === 'write') return onCompose?.()
    const one = people[Number(id.slice(FROM.length))]
    if (one) find(`from:${one.address}`)
  }
  const named = ({ name, address }: Contact) => (name === '' || name === address ? address : `${name} (${address})`)
  const commands = [
    ...people.map((one, at) => ({ id: `${FROM}${at}`, label: fill(t('search.of'), { name: named(one) }).slice(0, NAMED), icon: 'user' as const })),
    ...(onCompose ? [{ id: 'write', label: t('compose'), icon: 'edit' as const, keys: 'c' }] : []),
  ]
  return {
    isOpen,
    close: () => setOpen(false),
    find,
    told: {
      search: { placeholder: t('search.hint'), value: where.query.slice(0, LONGEST), filter: t('search.options'), commands },
      onSearch: find,
      onSearchChange: (words: string) => void suggest(words),
      onFilter: () => setOpen(true),
      onCommand: choose,
    },
  }
}

export type Search = ReturnType<typeof useSearch>['told']
