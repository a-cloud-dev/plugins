import type { DeviceStore } from './store.ts'

export type SurfaceStore = {
  get(names: string[]): Promise<(Uint8Array | undefined)[]>
  keys(prefix?: string): Promise<string[]>
  change(change: { put?: Record<string, Uint8Array> | Map<string, Uint8Array>; delete?: string[] }): Promise<void>
  clear(): Promise<void>
  lock<Value>(name: string, work: () => Promise<Value>): Promise<Value>
}

export type Shelf = {
  names(): Promise<string[]>
  read(names: string[]): Promise<(Uint8Array | undefined)[]>
  change(put: [string, Uint8Array][], drop: string[]): Promise<void>
}

const KEYS = 'keys/'

const hasStore = (surface: object): surface is { store: SurfaceStore } => 'store' in surface && typeof surface.store === 'object' && surface.store !== null

export const storeOf = (surface: object): SurfaceStore | null => (hasStore(surface) ? surface.store : null)

export const shelfOn = (store: SurfaceStore): Shelf => ({
  names: () => store.keys(KEYS),
  read: (names) => store.get(names),
  change: (put, drop) => store.change({ put: new Map(put), delete: drop }),
})

export const wordsOn = (store: SurfaceStore): DeviceStore => ({
  get: async (name) => (await store.get([name]))[0],
  change: ({ put = {}, drop = [] }) => store.change({ put, delete: drop }),
})

export async function kept<Value>(store: SurfaceStore, name: string): Promise<Value | null> {
  const [bytes] = await store.get([name])
  return bytes === undefined ? null : JSON.parse(new TextDecoder().decode(bytes))
}

export const packed = (value: unknown): Uint8Array => new TextEncoder().encode(JSON.stringify(value))

export const keep = (store: SurfaceStore, name: string, value: unknown): Promise<void> => (value === null ? store.change({ delete: [name] }) : store.change({ put: { [name]: packed(value) } }))

export const codeOf = (error: unknown): string => {
  if (typeof error !== 'object' || error === null) return 'library'
  if ('code' in error && typeof error.code === 'string') return error.code
  return error instanceof Error ? error.message : 'library'
}
