import type { Keys, Standing } from './keys.ts'
import { kept, type SurfaceStore } from './shelf.ts'

export const ME = 'page/me'
export const SINCE = 'page/since'
const WORDS = 'words/'
const OF_DEVICE = ['keys/', WORDS, 'drafts/']
const LETTERS = 'ABCDEFGHJKLMNPQRSTUVWXYZ23456789'

export const newDevice = (): string => `PAGE${[...crypto.getRandomValues(new Uint8Array(16))].map((byte) => LETTERS[byte % LETTERS.length]).join('')}`

export async function forgetsKeys(store: SurfaceStore, device: string): Promise<void> {
  if ((await kept<string>(store, ME)) !== device) return
  const gone = await Promise.all(OF_DEVICE.map((area) => store.keys(area)))
  await store.change({ delete: [...gone.flat(), ME, SINCE] })
}

export async function forgetsWords(store: SurfaceStore): Promise<number> {
  const words = await store.keys(WORDS)
  if (words.length > 0) await store.change({ delete: words })
  return words.length
}

export async function identityOf(keys: Keys, person: string): Promise<string | null> {
  const [own]: Standing[] = JSON.parse(await keys.standing([person]))
  return own?.identity ?? null
}
