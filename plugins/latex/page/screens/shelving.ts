import { useCall, useState, useT } from '@a-cloud/ui'
import { get, put } from '../generated.ts'
import { fields } from './coding.ts'
import { missingIn } from './heard.ts'
import type { useBring } from './bring.ts'

export type Shelf = { source: string; name: string; inside: boolean }
export type Shelves = { hasKey: boolean; isRefused: boolean; isCut: boolean; source: string; name: string; at: string | null; shelves: Shelf[] }

type Missing = ReturnType<typeof missingIn>

const words = (value: unknown): string => (typeof value === 'string' ? value : '')

export function shelvesIn(data: unknown): Shelves {
  const given = fields(data)
  const shelves = Array.isArray(given.shelves) ? given.shelves : []
  return {
    hasKey: given.has_key === true,
    isRefused: given.is_refused === true,
    isCut: given.is_cut === true,
    source: words(given.source),
    name: words(given.name),
    at: typeof given.at === 'string' ? given.at : null,
    shelves: shelves.map(fields).map(({ source, name, inside }) => ({ source: words(source), name: words(name), inside: inside === true })),
  }
}

export function useZotero(id: string, bring: ReturnType<typeof useBring>) {
  const t = useT()
  const call = useCall()
  const [held, setHeld] = useState<Shelves | null>(null)
  const [isBusy, setIsBusy] = useState(false)
  const [wrong, setWrong] = useState('')
  const [done, setDone] = useState<Missing | null>(null)
  const at = `/projects/${id}/zotero` as const
  const failed = (errors: Record<string, string>): boolean => {
    const problem = Object.values(errors)[0]
    if (problem !== undefined) setWrong(problem.startsWith('failed') ? t('refused') : problem)
    return problem !== undefined
  }
  const load = async () => {
    const { errors, data } = await call('get', get(at))
    if (!failed(errors)) setHeld(shelvesIn(data))
  }
  const during = async (work: () => Promise<Record<string, string>>): Promise<boolean> => {
    setIsBusy(true)
    setWrong('')
    setDone(null)
    const isDone = !failed(await work())
    if (isDone) await load()
    setIsBusy(false)
    return isDone
  }
  const enter = (key: string) => during(async () => (await call('put', put(at), { key })).errors)
  const fetch = async ({ source, name }: { source: string; name: string }) => {
    let missing: Missing = { count: 0, names: [] }
    const isDone = await during(() => bring('zotero', { source, name }, [], (data) => (missing = missingIn(data))))
    if (isDone) setDone(missing)
  }
  return { held, isBusy, wrong, done, load: () => during(() => Promise.resolve({})), enter, fetch }
}
