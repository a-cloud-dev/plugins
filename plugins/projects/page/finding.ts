import { useCall, useRef, useState, type Page } from '@a-cloud/ui'
import { useTurn } from './act.ts'
import { issueAddress, listAddress } from './address.ts'
import type { Command } from './commands.ts'
import { get } from './generated.ts'
import type { Hit } from './issue-search.tsx'
import { useText } from './model.ts'
import { isWritten, readQuery, writeQuery } from './narrowing.ts'

export type Finding = { placeholder: string; value: string; commands?: Command[]; onType: (text: string) => void; onEnter: (text: string) => void; onCommand?: (id: string) => void }

type Offers = { commands: () => Command[]; run: (id: string) => void }
type Shown = Pick<Parameters<typeof Page>[0], 'search' | 'onSearch' | 'onSearchChange' | 'onCommand'>

const ISSUE_KEY = /^([a-z][a-z0-9]*)-\d+$/i
const FOUND = 'found:'
const TYPED = 'typed:'
const MOST = 300
const FEWEST_LETTERS = 2
const LONGEST = 200

export function useNarrowing(value: string, onType: (text: string) => void): Finding {
  const t = useText()
  return { placeholder: t('prj.filter.text'), value, onType, onEnter: onType }
}

function useHits(): { hits: Hit[]; look: (text: string) => void } {
  const call = useCall()
  const latest = useRef('')
  const [hits, setHits] = useState<Hit[]>([])
  const look = async (text: string) => {
    const words = text.trim()
    latest.current = words
    if (words.length < FEWEST_LETTERS) return setHits([])
    const { data } = await call('get', get(`/quick?q=${encodeURIComponent(words)}` as '/quick'))
    if (latest.current === words) setHits((data as Hit[] | undefined) ?? [])
  }
  return { hits, look: (text) => void look(text) }
}

export function useFinding(own: Finding | undefined, { commands, run }: Offers, project = ''): Shown {
  const t = useText()
  const visit = useTurn()
  const { hits, look } = useHits()
  const open = (key: string) => void visit('get', issueAddress(key.split('-')[0]!.toUpperCase(), key.toUpperCase()))
  const isHere = (hit: Hit) => hit.key.startsWith(`${project}-`)
  const everywhere: Finding = {
    placeholder: t('prj.nav.search'),
    value: '',
    commands: [...hits.filter(isHere), ...hits.filter((hit) => !isHere(hit))].map((hit) => ({ id: `${FOUND}${hit.key}`, label: `${hit.key} ${hit.summary}`.slice(0, LONGEST) })),
    onType: look,
    onEnter: (text) => {
      if (ISSUE_KEY.test(text)) return open(text)
      if (text !== '') void visit('get', listAddress('/search', { q: isWritten(text) ? text : writeQuery({ ...readQuery(''), words: text }) }))
    },
  }
  const { placeholder, value, commands: first = [], onType, onEnter, onCommand } = own ?? everywhere
  const choose = (id: string) => {
    if (id.startsWith(FOUND)) return open(id.slice(FOUND.length))
    if (id.startsWith(TYPED)) return onCommand?.(id.slice(TYPED.length))
    run(id)
  }
  const named = own ? first.map(({ id, label }) => ({ id: `${TYPED}${id}`, label })) : first
  return { search: { placeholder, value, commands: [...named, ...commands()].slice(0, MOST) }, onSearch: onEnter, onSearchChange: onType, onCommand: choose }
}
