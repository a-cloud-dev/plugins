import { useCall, useRef, useState, useT, type useSurface } from '@a-cloud/ui'
import { get, post, put, remove } from '../generated.ts'

export type Change = { path: string; what: 'new' | 'changed' | 'gone'; mark: string }
export type Inside = { isText: boolean; before: string; after: string; isCut: boolean }
export type Choice = 'ours' | 'theirs' | 'both'
export type Repository = { page: string; server: string; branch: string; at: string | null; hasKey: boolean; isFetched: boolean; changed: Change[] }
export type Far = { page: string; branch: string; key: string }
type Counts = { head: string; taken: number; merged: number; gone: number; left: number; conflicts: string[]; goneThere: string[]; sent: number; hasMore: boolean; isBehind: boolean; isOther: boolean; isAlone: boolean; tooLarge: string[]; kept: string[] }
type Answer = { errors: Record<string, string>; data?: unknown }

const MOST_TURNS = 6
const MOST_WAIT_MS = 10_000
const BUSY = 'busy'
const WHATS = ['new', 'changed', 'gone'] as const

const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === 'object' && value !== null
const fields = (value: unknown): Record<string, unknown> => (isRecord(value) ? value : {})
const words = (value: unknown): string => (typeof value === 'string' ? value : '')
const count = (value: unknown): number => (typeof value === 'number' ? value : 0)
const list = (value: unknown): unknown[] => (Array.isArray(value) ? value : [])

export function repositoryIn(data: unknown): Repository | null {
  if (!isRecord(data)) return null
  const changed = list(data.changed).map(fields).map(({ path, what, mark }) => ({ path: words(path), what: WHATS.find((one) => one === what) ?? 'changed', mark: words(mark) }))
  return { page: words(data.page), server: words(data.server), branch: words(data.branch), at: words(data.at) || null, hasKey: data.has_key === true, isFetched: data.is_fetched === true, changed }
}

export function countsIn(data: unknown): Counts {
  const given = fields(data)
  return { head: words(given.head), taken: count(given.taken), merged: count(given.merged), gone: count(given.gone), left: count(given.left_out), conflicts: list(given.conflicts).map(words), goneThere: list(given.gone_there).map(words), sent: count(given.sent), hasMore: given.more === true, isBehind: given.is_behind === true, isOther: given.is_other === true, isAlone: given.alone === true, tooLarge: list(given.too_large).map(words), kept: list(given.kept).map(words) }
}

const isAsking = ({ conflicts, goneThere }: Counts): boolean => conflicts.length + goneThere.length > 0

export function insideOf(data: unknown): Inside {
  const given = fields(data)
  return { isText: given.is_text === true, before: words(given.before), after: words(given.after), isCut: given.is_cut === true }
}

export function useCode(id: string, surface: ReturnType<typeof useSurface>) {
  const t = useT()
  const call = useCall()
  const [repository, setRepository] = useState<Repository | null | undefined>(undefined)
  const [doing, setDoing] = useState<'fetch' | 'send' | 'link' | null>(null)
  const [wrong, setWrong] = useState('')
  const [done, setDone] = useState('')
  const [open, setOpen] = useState<{ head: string; paths: string[]; gone: string[] } | null>(null)
  const still = useRef<() => void>(() => undefined)
  const at = `/projects/${id}/code` as const
  const filled = (text: 'code.taken' | 'code.merged' | 'code.gone' | 'code.left' | 'code.sent', number: number) => (number > 0 ? [t(text).replace('{count}', String(number))] : [])
  const named = (text: 'code.large' | 'code.large.there' | 'code.kept', paths: string[]) => (paths.length > 0 ? [t(text).replace('{names}', paths.slice(0, 5).join(', '))] : [])
  const failed = ({ errors }: Answer): boolean => {
    const problem = Object.values(errors)[0]
    if (problem !== undefined) setWrong(problem.startsWith('failed') ? t('refused') : problem)
    return problem !== undefined
  }
  const load = async () => {
    const found = await call('get', get(at))
    if (!failed(found)) setRepository(repositoryIn(found.data))
  }
  const begin = (what: typeof doing) => (setDoing(what), setWrong(''), setDone(''))
  const quietly = async (ask: (anyway: boolean) => Promise<Answer>): Promise<Answer> => {
    for (let turn = 1; ; turn += 1) {
      const settled = new Promise<void>((resolve) => {
        still.current = resolve
        setTimeout(resolve, MOST_WAIT_MS)
      })
      surface.send('still', turn)
      await settled
      const answer = await ask(turn === MOST_TURNS)
      if (Object.values(answer.errors)[0] !== BUSY || turn === MOST_TURNS) return answer
    }
  }
  const simply = async (ask: Promise<Answer>) => {
    begin('link')
    if (!failed(await ask)) await load()
    setDoing(null)
  }
  const fetch = async (choices: Record<string, Choice> = {}) => {
    begin('fetch')
    let told = { ...countsIn(null), head: open?.head ?? '' }
    const sum = { taken: 0, merged: 0, gone: 0 }
    let isBroken = false
    for (let isFirst = true; isFirst || (told.hasMore && !isAsking(told)); isFirst = false) {
      const { head, isAlone: alone, tooLarge: skip } = told
      const answer = await quietly((anyway) => call('post', post(`${at}/fetch`), { choices, anyway, alone, skip, ...(head ? { head } : {}) }))
      isBroken = failed(answer)
      if (isBroken) break
      told = countsIn(answer.data)
      sum.taken += told.taken
      sum.merged += told.merged
      sum.gone += told.gone
      if (told.hasMore) setDone(t('code.so.far').replace('{count}', String(sum.taken + sum.merged)))
    }
    const parts = [...filled('code.taken', sum.taken), ...filled('code.merged', sum.merged), ...filled('code.gone', sum.gone), ...filled('code.left', told.left), ...named('code.large.there', told.tooLarge)]
    if (!isBroken) setOpen(isAsking(told) ? { head: told.head, paths: told.conflicts, gone: told.goneThere } : null)
    setDone(parts.length > 0 ? parts.join(' ') : isBroken || isAsking(told) ? '' : t('code.same'))
    await load()
    setDoing(null)
  }
  const send = async (message: string): Promise<boolean> => {
    begin('send')
    let total = 0
    let turn = countsIn(null)
    const { page = '', branch = '', changed: files = [] } = repository ?? {}
    const [large, kept] = [new Set<string>(), new Set<string>()]
    do {
      const answer = await quietly((anyway) => call('post', post(`${at}/send`), { message, page, branch, files, anyway }))
      if (failed(answer)) break
      turn = countsIn(answer.data)
      total += turn.sent
      turn.tooLarge.forEach((path) => large.add(path))
      turn.kept.forEach((path) => kept.add(path))
      if (turn.isBehind) setWrong(t('code.behind'))
      if (turn.isOther) setWrong(t('code.other'))
    } while (turn.hasMore && turn.sent > 0)
    setDone([...filled('code.sent', total), ...named('code.large', [...large]), ...named('code.kept', [...kept])].join(' '))
    await load()
    setDoing(null)
    return total > 0
  }
  const inside = async (path: string): Promise<Inside | null> => {
    const found = await call('get', get(`${at}/change`), { q: path })
    return failed(found) ? null : insideOf(found.data)
  }
  return {
    inside,
    repository, doing, wrong, done, open, load, fetch, send,
    heardStill: () => still.current(),
    link: (far: Far) => simply(call('put', put(at), far)),
    unlink: () => (setOpen(null), simply(call('delete', remove(at)))),
    enter: (key: string) => simply(call('put', put(`${at}/key`), { key })),
  }
}

export type Code = ReturnType<typeof useCode>
