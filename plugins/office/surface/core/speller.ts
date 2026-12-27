import type { Engine } from '../../../../kit/shared/surface/engine.ts'

export class Speller {
  private coming = new Map<string, Promise<boolean>>()
  private failed = new Set<string>()

  constructor(private engine: Engine) {}

  async teach(again = false): Promise<boolean> {
    if (again) this.failed.clear()
    const wanted = (await this.engine.call<string[] | undefined>('wanted')) ?? []
    const news = wanted.filter((name) => !this.failed.has(name) && !this.coming.has(name))
    for (const name of news) this.coming.set(name, this.fetched(name))
    const came = await Promise.all(wanted.map((name) => this.coming.get(name)))
    return news.length > 0 && came.includes(true)
  }

  private async fetched(name: string): Promise<boolean> {
    try {
      const answer = await fetch(new URL(`words/${name}.dat`, this.engine.assets))
      if (!answer.ok || !answer.body) throw new Error(`${name}: ${answer.status}`)
      const list = await new Response(answer.body.pipeThrough(new DecompressionStream('gzip'))).arrayBuffer()
      await this.engine.call('teach', name, new Uint8Array(list))
      return true
    } catch {
      this.failed.add(name)
      return false
    } finally {
      this.coming.delete(name)
    }
  }
}
