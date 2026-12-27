import { keeperOf } from './keeper'
import type { Shape } from './shape'

type Send = (type: 'ask' | 'unsaved', data: object) => void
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

let send: Send = () => undefined
let asked = 0
const waiting = new Map<number, Waiting>()

export function connect(through: Send): void {
  send = through
}

export function answer(reply: Reply): void {
  const held = waiting.get(reply.id)
  waiting.delete(reply.id)
  if (reply.refused === undefined) held?.resolve(reply.data)
  else held?.reject(new Refusal(reply.refused))
}

export const hold = keeperOf((isUnsaved) => send('unsaved', { isUnsaved }))

export function call<T>(method: Method, path: string, shape: Shape<T>, body: object = {}): Promise<T> {
  asked += 1
  const id = asked
  const letGo = method === 'get' ? undefined : hold()
  const answered = new Promise<T>((resolve, reject) => {
    waiting.set(id, { resolve: (value) => (shape(value) ? resolve(value) : reject(new Refusal('unreadable'))), reject })
    send('ask', { id, method, path, body })
  })
  return letGo ? answered.finally(letGo) : answered
}
