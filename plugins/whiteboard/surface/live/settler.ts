import { beginText, packed, type Changes } from '../model/change.ts'
import { BATCH, type Content, type Shared } from './roles.ts'
import type { Sending } from './sender.ts'

const LONGEST_PAUSE_MS = 60_000
const PATIENCE = 3

export const pauseOf = (known: number, tries: number): number => Math.min(LONGEST_PAUSE_MS, known * 2 ** tries)

export class Settler {
  private begun = 0

  constructor(private shared: Shared, private key: string, private content: Content, private sit: (at: number, content: Content) => void, private show: (content: Content) => void) {}

  private get isAnchored(): boolean {
    return this.shared.log.anchor(this.content.version) !== null
  }

  private get mayBegin(): boolean {
    return this.shared.members.begins && this.shared.log.isBlank
  }

  private mustBegin(tries: number): boolean {
    const { members } = this.shared
    return this.mayBegin || (members.begins && tries > 1) || (members.writes && members.isIn && tries > PATIENCE)
  }

  async settle(): Promise<void> {
    const { log, bell, sender, members, times, live, isSettled } = this.shared
    for (let tries = 0; !isSettled() && !sender.isShut; tries += 1) {
      const at = log.anchor(this.content.version)
      if (at !== null) return this.sit(at, this.content)
      if (this.mustBegin(tries)) {
        await this.anew()
        continue
      }
      const seen = log.end
      await bell.until(() => sender.isShut || this.isAnchored || this.mayBegin, times.known)
      if (this.isAnchored || this.mayBegin) continue
      if (tries > 0 && members.isLed) void live()?.signal('moved').catch(() => undefined)
      if (!members.writes) {
        this.show(this.content)
        await bell.until(() => sender.isShut || log.end !== seen || members.writes, pauseOf(times.known, tries))
      }
      await this.reload()
    }
  }

  private async reload(): Promise<void> {
    this.content = await this.shared.shelf.load().catch(() => this.content)
  }

  async anew(): Promise<void> {
    const { log, board, sender, isSettled } = this.shared
    await this.reload()
    if (this.isAnchored) return
    const wasSettled = isSettled()
    const isWiped = log.isBlank
    if ((await this.begin(beginText(this.content.version), true)) !== 'stored') return
    const at = log.anchor(this.content.version)
    if (at === null) return
    let loose: Changes = wasSettled || isWiped ? board.unsaved() : log.loose(at)
    while (loose.size > 0 && !sender.isShut) {
      const { text, changes } = packed(loose, BATCH)
      await this.begin(text)
      loose = new Map([...loose].filter(([id]) => !changes.has(id)))
    }
  }

  private begin(text: string, isFirst = false): Promise<Sending> {
    this.begun += 1
    return this.shared.sender.send(text, `${this.key}b.${this.begun}`, isFirst)
  }
}
