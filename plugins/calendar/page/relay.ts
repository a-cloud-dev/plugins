import type { useCall } from '@a-cloud/ui'
import type { Gate } from './pace.ts'

type Call = ReturnType<typeof useCall>
type Method = Parameters<Call>[0]
export type Json = null | boolean | number | string | Json[] | { [key: string]: Json }
export type Ask = { id: number; method: Method; path: string; body: object }
export type Reply = { id: number; data: Json } | { id: number; refused: string }

const PAUSES_MS = [150, 400, 1000, 2500]
const METHODS: readonly string[] = ['get', 'post', 'put', 'delete']

const pause = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms))

export function isAsk(value: unknown): value is Ask {
  if (typeof value !== 'object' || value === null) return false
  const { id, method, path, body } = value as Partial<Ask>
  return typeof id === 'number' && METHODS.includes(method ?? '') && typeof path === 'string' && path.startsWith('/') && typeof body === 'object'
}

export async function relay(call: Call, ask: Ask, enter: Gate = () => Promise.resolve(), wait = pause): Promise<Reply> {
  const run = async () => {
    await enter()
    return call(ask.method, ask.path, ask.method === 'get' ? undefined : ask.body)
  }
  let answer = await run()
  for (const ms of PAUSES_MS) {
    if (answer.errors.visit !== 'busy') break
    await wait(ms)
    answer = await run()
  }
  const refused = Object.values(answer.errors)[0]
  return refused === undefined ? { id: ask.id, data: (answer.data ?? null) as Json } : { id: ask.id, refused }
}
