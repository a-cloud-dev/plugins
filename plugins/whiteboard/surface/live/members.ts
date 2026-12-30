import type { LiveMember, LiveRoom } from '@a-cloud/ui/surface'
import type { Json } from '@a-cloud/ui/protocol'
import { isRecord, parsed, textOf } from '../model/check.ts'
import { Store } from '../core/store.ts'

export type Member = { readonly member: string; readonly person: string; readonly name: string; readonly key: string; readonly writes: boolean; readonly ready: boolean; readonly about: Record<string, unknown> }
const EVERY_MS = 300

function memberOf({ member, person, name, state }: LiveMember): Member[] {
  const told = state === null ? null : parsed(state)
  if (!isRecord(told)) return []
  return [{ member, person, name, key: textOf(told.key, 40), writes: told.w === true, ready: told.r === true, about: isRecord(told.about) ? told.about : {} }]
}

export class Members {
  readonly store = new Store<{ all: readonly Member[] }>({ all: [] })
  ready = false
  writes = false
  private about: Json = {}
  private last = ''
  private timer: ReturnType<typeof setTimeout> | null = null

  constructor(readonly key: string, private room: () => LiveRoom | null) {}

  take(members: readonly LiveMember[]): void {
    this.store.set({ all: members.flatMap(memberOf) })
    if (!this.isIn) this.last = ''
    this.tell()
  }

  get isIn(): boolean {
    return this.all.some(({ key }) => key === this.key)
  }

  get leads(): boolean {
    return this.writes && this.ready && this.first((member) => member.writes && member.ready) === this.key
  }

  get isLed(): boolean {
    return this.all.some(({ writes, ready }) => writes && ready)
  }

  get begins(): boolean {
    return this.writes && this.isIn && !this.isLed && this.first((member) => member.writes) === this.key
  }

  get others(): readonly Member[] {
    return this.all.filter(({ key }) => key !== this.key)
  }

  get windows(): number {
    const mine = this.all.find(({ key }) => key === this.key)?.person
    return Math.max(1, this.all.filter(({ person }) => person === mine).length)
  }

  say(about: Json): void {
    this.about = about
    this.tell()
  }

  tell(): void {
    this.timer ??= setTimeout(() => {
      this.timer = null
      this.now()
    }, EVERY_MS)
  }

  again(): void {
    this.last = ''
    this.now()
  }

  now(): void {
    const state = { key: this.key, w: this.writes, r: this.ready, about: this.about }
    const text = JSON.stringify(state)
    if (text === this.last) return
    this.last = text
    this.room()?.presence(state).catch(() => (this.last = ''))
  }

  async answers(): Promise<boolean> {
    const room = this.room()
    if (!room) return false
    return room.presence({ key: this.key, w: this.writes, r: this.ready, about: this.about }).then(
      () => true,
      () => false,
    )
  }

  private get all(): readonly Member[] {
    return this.store.get().all
  }

  private first(fits: (member: Member) => boolean): string | undefined {
    return this.all.filter(fits).map(({ key }) => key).sort()[0]
  }
}
