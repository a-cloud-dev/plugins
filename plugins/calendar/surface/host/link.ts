import type { SurfaceArea } from '@a-cloud/ui/surface'
import { keeperOf } from './keeper'

type Area = Pick<SurfaceArea<never>, 'onMessage' | 'send'> & Partial<Pick<SurfaceArea<never>, 'download' | 'open' | 'print'>>
type Waiting = { resolve: (value: unknown) => void; reject: (reason: Refusal) => void }
type Reply = { id: number; data?: unknown; refused?: string }

export type Method = 'get' | 'post' | 'put' | 'delete'

export class Refusal extends Error {
  readonly reason: string

  constructor(reason: string) {
    super(reason)
    this.reason = reason
  }
}

let area: Area | null = null
let asked = 0
const waiting = new Map<number, Waiting>()
const listeners = new Map<string, Set<(data: unknown) => void>>()

function answer(reply: Reply): void {
  const held = waiting.get(reply.id)
  waiting.delete(reply.id)
  if (reply.refused === undefined) held?.resolve(reply.data)
  else held?.reject(new Refusal(reply.refused))
}

export function connect(surface: Area): void {
  area = surface
  surface.onMessage(({ type, data }) => {
    if (type === 'answer') answer(data as Reply)
    else if (type === 'save') void surface.download?.('export').then(() => tell('saved'), () => tell('heldBack'))
    else listeners.get(type)?.forEach((listener) => listener(data))
  })
}

export function hear<T>(type: string, listener: (data: T) => void): () => void {
  const known = listeners.get(type) ?? new Set()
  known.add(listener as (data: unknown) => void)
  listeners.set(type, known)
  return () => known.delete(listener as (data: unknown) => void)
}

export function follow(type: string, data: object): void {
  listeners.get(type)?.forEach((listener) => listener(data))
}

export function tell(type: string, data: object = {}): void {
  area?.send(type, data as never)
}

export const hold = keeperOf((isUnsaved) => tell('unsaved', { isUnsaved }))

export function openAddress(address: string): Promise<void> {
  return area?.open?.(address) ?? Promise.reject(new Refusal('closed'))
}

export function printArea(): void {
  area?.print?.()
}

export function call<T>(method: Method, path: string, body: object = {}): Promise<T> {
  asked += 1
  const id = asked
  const letGo = method === 'get' ? undefined : hold()
  const answered = new Promise<T>((resolve, reject) => {
    waiting.set(id, { resolve: (value) => resolve(value as T), reject })
    tell('ask', { id, method, path, body })
  })
  return letGo ? answered.finally(letGo) : answered
}
