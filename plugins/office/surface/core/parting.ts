import type { Bell } from './bell.ts'
import type { Desk, Shelf } from './roles.ts'

const TURN_MS = 1500
const TRIES = 6

type Left = { version: string; isBehind: boolean; isFirst: boolean }

export class Parting {
  constructor(
    private desk: Desk,
    private shelf: Shelf,
    private bell: Bell,
    private left: Left,
  ) {}

  async save(): Promise<string> {
    for (let tries = 0; tries < TRIES; tries += 1) {
      const isMine = Boolean(await this.desk.run('room.mine'))
      if (!isMine && !this.left.isBehind) return 'saved'
      if (!this.left.isFirst) await this.yield()
      const { outcome, version } = await this.shelf.store(await this.desk.agreed(true), this.left.version)
      if (outcome === 'failed' || outcome === 'gone') return outcome
      if (version) {
        if (isMine) await this.desk.run('room.take', { own: true })
        return this.known(version), 'saved'
      }
      const fresh = await this.shelf.fresh()
      await this.desk.renew(fresh.bytes, false)
      this.known(fresh.version)
    }
    return 'failed'
  }

  private known(version: string): void {
    this.left = { version, isBehind: false, isFirst: true }
    this.shelf.known(version)
  }

  private async yield(): Promise<void> {
    this.left.isFirst = true
    await this.bell.until(() => false, TURN_MS)
  }
}
