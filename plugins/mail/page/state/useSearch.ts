import { useCall, useEffect, useRef, useShared, useState, useT } from '@a-cloud/ui'
import { post, remove, type GetPath } from '../generated.ts'
import { addressTitle, fill, headline } from '../shared/format.ts'
import { boxed, mailPath, morePath, placePath, shownBox, type Where } from '../shared/paths.ts'
import type { Contact, Listing, Row } from '../shared/types.ts'
import { useGoing } from '../shared/visit.ts'

const MOST = 3
const EARLIER = 5
const LONGEST = 500
const NAMED = 200
const PART = 90
const FROM = 'from-'
const MAIL = 'mail-'
const AGAIN = 'again-'
const NOBODY: Contact[] = []
const NOTHING: Row[] = []

const subjectOf = (text: string): Where => ({ place: 'inbox', query: `subject:"${text.replaceAll('"', ' ').trim()}"`, unread: false })

export function useSearch(where: Where, searched: string[], onCompose?: () => void) {
  const t = useT()
  const visit = useGoing()
  const call = useCall()
  const [opened, setOpened] = useState<{ start: string; isWhole: boolean } | null>(null)
  const [people, setPeople] = useState(NOBODY)
  const [mails, setMails] = useState(NOTHING)
  const [fresh, setFresh] = useShared<string[] | null>(`searched.${shownBox()}`, null)
  const earlier = fresh ?? searched
  const asked = useRef('')
  const [typed, setTyped] = useState<string | null>(null)
  useEffect(() => setTyped(null), [where.query, where.place])

  const clear = () => {
    asked.current = ''
    setPeople(NOBODY)
    setMails(NOTHING)
  }
  const keep = async (words: string) => {
    const { data } = await call('post', boxed(post('/searched')), { words })
    if (data) setFresh(data as unknown as string[])
  }
  const forget = async () => {
    setFresh([])
    await call('delete', boxed(remove('/searched')))
  }
  const find = (query: string) => {
    setOpened(null)
    clear()
    if (query.trim() !== '') void keep(query.trim())
    void visit('get', query.trim() === '' ? placePath(where.place) : mailPath({ place: 'inbox', query: query.trim(), unread: false }))
  }
  const suggest = async (words: string) => {
    setTyped(words)
    const text = words.trim()
    asked.current = text
    if (text.length < 2 || /[:"]/.test(text)) {
      setPeople(NOBODY)
      return setMails(NOTHING)
    }
    const known = async () => {
      const { data } = await call('get', `/suggest?text=${encodeURIComponent(text)}` as GetPath)
      if (asked.current === text) setPeople(((data as unknown as Contact[] | undefined) ?? NOBODY).slice(0, MOST))
    }
    const written = async () => {
      const { data } = await call('get', morePath(subjectOf(text), ''))
      if (asked.current === text) setMails(((data as unknown as Listing | undefined)?.rows ?? NOTHING).slice(0, MOST))
    }
    await Promise.all([known(), written()])
  }
  const choose = (id: string) => {
    if (id === 'write') return onCompose?.()
    if (id === 'forget') return void forget()
    const at = Number(id.slice(id.indexOf('-') + 1))
    const again = earlier[at]
    if (id.startsWith(AGAIN) && again !== undefined) return find(again)
    const letter = mails[at]
    if (id.startsWith(MAIL) && letter) {
      clear()
      return void visit('get', mailPath({ place: 'all', query: '', unread: false }, { open: letter.id }))
    }
    const one = people[at]
    if (id.startsWith(FROM) && one) find(`from:${one.address}`)
  }
  const named = ({ name, address }: Contact) => (name === '' || name === address ? addressTitle(address, PART) : `${headline(name, PART)} (${addressTitle(address, PART)})`)
  const commands = [
    ...mails.map((one, at) => ({ id: `${MAIL}${at}`, label: `${one.subject} – ${one.people.map((name) => name || t('me')).join(', ')}`.slice(0, NAMED), icon: 'inbox' as const })),
    ...people.map((one, at) => ({ id: `${FROM}${at}`, label: fill(t('search.of'), { name: named(one) }), icon: 'user' as const })),
    ...earlier.slice(0, EARLIER).map((words, at) => ({ id: `${AGAIN}${at}`, label: words.slice(0, NAMED), icon: 'search' as const })),
    ...(earlier.length > 0 ? [{ id: 'forget', label: t('search.forget'), icon: 'trash' as const }] : []),
    ...(onCompose ? [{ id: 'write', label: t('compose'), icon: 'edit' as const, keys: 'c' }] : []),
  ]
  return {
    opened,
    openDates: (start: string) => setOpened({ start, isWhole: true }),
    close: () => setOpened(null),
    find,
    told: {
      search: { placeholder: t('search.hint'), value: where.query.slice(0, LONGEST), filter: t('search.options'), commands },
      onSearch: find,
      onSearchChange: (words: string) => void suggest(words),
      onFilter: () => setOpened({ start: typed ?? where.query, isWhole: false }),
      onCommand: choose,
    },
  }
}

export type Search = ReturnType<typeof useSearch>['told']
