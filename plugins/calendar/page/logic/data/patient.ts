const PAUSES_MS = [500, 2000]

export type Ask = (path: string, body: object) => Promise<unknown>
export type Asking = { ask: Ask; wait?: (ms: number) => Promise<void> }

const pause = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms))

export async function asked<T>({ ask, wait = pause }: Asking, path: string, body: object, isRight: (value: unknown) => value is T): Promise<T> {
  for (const ms of [...PAUSES_MS, null]) {
    const data = await ask(path, body)
    if (isRight(data)) return data
    if (ms !== null) await wait(ms)
  }
  throw new Error('no answer')
}
