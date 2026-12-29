import { keep, kept, type SurfaceStore } from './shelf.ts'

export type Partner = { person: string; name: string; isChosen?: boolean }
type Known = { identity: string; name: string }
type Own = { identity: string; isSaved: boolean }

const SEEN = 'known/rooms/'
const WITH = 'known/with/'
const WHO = 'known/people/'
const OWN = 'known/me'

const bare = (room: string): string => room.replace(/^!/, '').replace(/:.*$/, '')

export class Memory {
  constructor(private readonly store: SurfaceStore) {}

  async wasSealed(room: string): Promise<boolean> {
    return (await kept(this.store, SEEN + bare(room))) !== null
  }

  async sealedRooms(): Promise<string[]> {
    return (await this.store.keys(SEEN)).map((name) => name.slice(SEEN.length))
  }

  async sawSealed(room: string): Promise<void> {
    if (!(await this.wasSealed(room))) await keep(this.store, SEEN + bare(room), true)
  }

  partner(room: string): Promise<Partner | null> {
    return kept(this.store, WITH + bare(room))
  }

  binds(room: string, partner: Partner): Promise<void> {
    return keep(this.store, WITH + bare(room), partner)
  }

  person(id: string): Promise<Known | null> {
    return kept(this.store, WHO + id)
  }

  trusts(id: string, known: Known): Promise<void> {
    return keep(this.store, WHO + id, known)
  }

  async namesake({ person, name }: Partner): Promise<boolean> {
    if (await this.person(person)) return false
    const others = await this.store.keys(WHO)
    const known = await Promise.all(others.map((one) => kept<Known>(this.store, one)))
    return known.some((one) => one?.name === name)
  }

  own(): Promise<Own | null> {
    return kept(this.store, OWN)
  }

  isMe(own: Own | null): Promise<void> {
    return keep(this.store, OWN, own)
  }
}
