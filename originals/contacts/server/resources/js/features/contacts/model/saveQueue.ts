import type { ContactFields, ContactPatch, ContactView } from '@/types/api'
import { composeName, fieldsOfView, patchOf } from './draft'

export type SavePort = {
  update: (book: string, uid: string, patch: ContactPatch, etag: string) => Promise<ContactView | 'stale' | null>
  get: (book: string, uid: string) => Promise<ContactView>
  saved: () => void
}

export function patchFor(view: ContactView, change: Partial<ContactFields>, photo?: string | null): ContactPatch {
  const base = fieldsOfView(view)
  const merged = { ...base, ...change }
  return patchOf(base, { ...merged, fullName: composeName(merged) || merged.fullName }, photo)
}

export class SaveQueue {
  private tail: Promise<void> = Promise.resolve()
  private pending = 0
  private carried: ContactView | null = null

  constructor(private readonly port: SavePort) {}

  save(view: ContactView, change: Partial<ContactFields>, photo?: string | null): Promise<void> {
    this.pending += 1
    this.tail = this.tail.then(() => this.attempt(this.carried ?? view, change, photo, true)).finally(() => {
      this.pending -= 1
      if (this.pending === 0) this.carried = null
    })
    return this.tail
  }

  private async attempt(view: ContactView, change: Partial<ContactFields>, photo: string | null | undefined, retry: boolean): Promise<void> {
    const patch = patchFor(view, change, photo)
    if (Object.keys(patch).length === 0) return
    const result = await this.port.update(view.addressBookId, view.uid, patch, view.etag)
    if (result === 'stale' && retry) return this.attempt(await this.port.get(view.addressBookId, view.uid), change, photo, false)
    if (result && result !== 'stale') this.carried = result
    this.port.saved()
  }
}
