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
  private company = false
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
    if (this.company) void this.room?.signal({ saved: version }).catch(() => undefined)
  }

  leave(): void {
    this.left = true
    this.company = false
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
      onPresence: (members) => this.meet(members),
      onSignal: (_, data: Json) => {
        if (data !== null && typeof data === 'object' && 'saved' in data) this.soon()
      },
      onRights: () => this.soon(),
      onClosed: () => this.leave(),
    }
  }

  private meet(members: readonly LiveMember[]): void {
    const windows = members.filter(({ state }) => idOf(state) !== null)
    const own = windows.find(({ state }) => idOf(state) === this.me)?.person
    const elsewhere = windows.filter(({ state }) => idOf(state) !== this.me)
    this.company = elsewhere.length > 0
    const faces = new Map(elsewhere.filter(({ person }) => person !== own).map(({ person, name }) => [person, { id: person, name }]))
    this.store.set({ others: [...faces.values()] })
  }

  private soon(): void {
    this.timer ??= setTimeout(() => {
      this.timer = null
      this.news()
    }, SOON_MS)
  }
}
