import { Saving } from './saving.ts'

type Message = { type: string; data?: unknown }
type Surface = ConstructorParameters<typeof Saving>[0]

export const BYTES = new Uint8Array(1)

export function started(outcome: string, settled: Promise<unknown> = Promise.resolve(), took = 0, bytes = () => Promise.resolve(BYTES)) {
  const sent: Message[] = []
  let answer: (message: Message) => void = () => undefined
  const given: { name: string; size: number }[] = []
  let refusals = 0
  const surface = {
    read: () => Promise.resolve(new ArrayBuffer(7)),
    download: (name: string, blob: Blob) => {
      if (refusals-- > 0) return Promise.reject(new Error('only right after a click'))
      given.push({ name, size: blob.size })
      return Promise.resolve()
    },
    upload: () => Promise.resolve('u1'),
    onMessage: (listener: (message: Message) => void) => {
      answer = listener
      return () => undefined
    },
    send: (type: string, data?: unknown) => {
      sent.push({ type, data })
      if (type === 'save') setTimeout(() => answer({ type: 'saved', data: { outcome, version: null } }), took)
    },
  } as unknown as Surface
  const saving = new Saving(surface, { name: 'letter.docx', bytes: () => bytes(), losses: () => Promise.resolve([]), settled: () => settled }, true)
  return { saving, sent, given, refuse: () => (refusals = 1), last: () => sent.at(-1) }
}
