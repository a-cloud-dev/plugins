import type { LiveHandlers, LiveMember, LiveRoom } from '@a-cloud/ui/surface'
import type { Json } from '@a-cloud/ui/protocol'
import { Store } from './store.ts'

export type Other = { id: string; name: string }
type Room = Pick<LiveRoom, 'signal' | 'presence' | 'leave'>
type Join = (handlers: LiveHandlers) => Promise<Room>

const JOIN_MS = 5000
const JOINS = 4
const SOON_MS = 150

function idOf(state: string | null): string | null {
  try {
    const { me } = JSON.parse(state ?? 'null') as { me?: unknown }
    return typeof me === 'string' ? me : null
  } catch {
    return null
  }
}

export class Together {
  readonly store = new Store<{ others: readonly Other[] }>({ others: [] })
  private room: Room | null = null
  private entered = false
  private left = false
  private timer: ReturnType<typeof setTimeout> | null = null

  constructor(
    private join: Join,
    private news: () => void,
    private me: string,
  ) {}

  async start(): Promise<void> {
    for (let tries = 0; tries < JOINS && !this.entered && !this.left; tries += 1) {
      this.room = await this.join(this.handlers())
      if (this.left) return this.leave()
      await this.room.presence({ me: this.me })
      await new Promise((resolve) => setTimeout(resolve, JOIN_MS))
    }
  }

  saved(version: string): void {
    if (this.store.get().others.length > 0) void this.room?.signal({ saved: version }).catch(() => undefined)
  }

  leave(): void {
    this.left = true
    if (this.timer) clearTimeout(this.timer)
    this.store.set({ others: [] })
    void this.room?.leave().catch(() => undefined)
    this.room = null
  }

  private handlers(): LiveHandlers {
    return {
      onSnapshot: () => {
        if (this.entered) this.soon()
        this.entered = true
        void this.room?.presence({ me: this.me }).catch(() => undefined)
      },
      onPresence: (members) => this.store.set({ others: this.othersOf(members) }),
      onSignal: (_, data: Json) => {
        if (data !== null && typeof data === 'object' && 'saved' in data) this.soon()
      },
      onRights: () => this.soon(),
      onClosed: () => this.leave(),
    }
  }

  private othersOf(members: readonly LiveMember[]): Other[] {
    return members.flatMap(({ name, state }) => {
      const id = idOf(state)
      return id && id !== this.me ? [{ id, name }] : []
    })
  }

  private soon(): void {
    this.timer ??= setTimeout(() => {
      this.timer = null
      this.news()
    }, SOON_MS)
  }
}
