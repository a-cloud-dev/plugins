import type { Engine } from './engine.ts'

const LIST = 'words/german.dat'

export class Speller {
  private taught: Promise<boolean> | null = null
  private failed = false

  constructor(private engine: Engine) {}

  async teach(again = false): Promise<boolean> {
    if (this.failed && !again) return false
    if (this.taught || !(await this.engine.call<boolean>('speaks'))) return (await this.taught, false)
    this.taught ??= this.fetched()
    return this.taught
  }

  private async fetched(): Promise<boolean> {
    try {
      const answer = await fetch(new URL(LIST, this.engine.assets))
      if (!answer.ok || !answer.body) throw new Error(`${LIST}: ${answer.status}`)
      const list = await new Response(answer.body.pipeThrough(new DecompressionStream('gzip'))).arrayBuffer()
      await this.engine.call('teach', new Uint8Array(list))
      return true
    } catch {
      this.taught = null
      this.failed = true
      return false
    }
  }
}
