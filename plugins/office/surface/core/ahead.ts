import type { Courier } from './courier.ts'
import type { Desk } from './roles.ts'

const BUNDLE_MS = 100

export class Ahead {
  private timer: ReturnType<typeof setTimeout> | null = null
  private flushedAt = 0
  private isAsking = false
  private isStale = false

  constructor(
    private desk: Desk,
    private courier: Courier,
    private flush: () => void,
  ) {
    courier.onSend = () => void this.hold()
  }

  changed(): void {
    void this.hold()
    this.timer ??= setTimeout(() => {
      this.timer = null
      this.flushedAt = Date.now()
      this.flush()
    }, Math.max(0, this.flushedAt + BUNDLE_MS - Date.now()))
  }

  private async hold(): Promise<void> {
    this.isStale = true
    if (this.isAsking) return
    this.isAsking = true
    while (this.isStale) {
      this.isStale = false
      const more = await this.desk.run('room.ahead').catch(() => null)
      this.courier.last(more ? JSON.stringify(more) : null)
    }
    this.isAsking = false
  }
}
