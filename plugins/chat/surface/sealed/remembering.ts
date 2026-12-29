import { keep, kept, type SurfaceStore } from './shelf.ts'

const ROOMS = 'page/rooms'

const bare = (room: string): string => room.replace(/^!/, '').replace(/:.*$/, '')

export const remembered = async (store: SurfaceStore, room: string): Promise<boolean> => ((await kept<string[]>(store, ROOMS)) ?? []).includes(bare(room))

export async function remembers(store: SurfaceStore, room: string): Promise<void> {
  const rooms = (await kept<string[]>(store, ROOMS)) ?? []
  if (!rooms.includes(bare(room))) await keep(store, ROOMS, [...rooms, bare(room)])
}
