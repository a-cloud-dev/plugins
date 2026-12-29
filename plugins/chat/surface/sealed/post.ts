import type { Keys, Letter } from './keys.ts'

export type Ask = (path: string, input: object, files?: string[]) => Promise<{ ok: boolean; value: unknown; reason: string }>
export type Since = { taken: number; rings: Record<string, number> }
export type News = Since & { ended?: boolean; toDevice: unknown[]; changed: string[]; left: string[]; counts: Record<string, number>; unused: string[] | null }

const MOST_ROUNDS = 6

export class Refused extends Error {
  readonly code: string

  constructor(code: string) {
    super(code)
    this.code = code
  }
}

const OK = 200

const isObject = (value: unknown): value is Record<string, unknown> => typeof value === 'object' && value !== null

export class Post {
  constructor(
    private readonly ask: Ask,
    private readonly device: string,
    private readonly label: string,
  ) {}

  async tries(method: string, path: string, body: unknown = null): Promise<{ status: number; body: unknown }> {
    const [place = '', query = ''] = path.split('?')
    const { ok, value } = await this.ask('/sealed/ask', { device: this.device, method, path: place, query, body })
    if (!ok || !isObject(value) || typeof value.status !== 'number') throw new Refused('offline')
    return { status: value.status, body: value.body }
  }

  async wants<Value = unknown>(method: string, path: string, body?: unknown): Promise<Value> {
    const told = await this.tries(method, path, body)
    if (told.status !== OK) throw new Refused(`refused${told.status}`)
    return JSON.parse(JSON.stringify(told.body ?? null))
  }

  async news(since: Since): Promise<News> {
    const { ok, value } = await this.ask('/sealed/news', { device: this.device, label: this.label, ...since })
    if (!ok || !isObject(value)) throw new Refused('offline')
    if (value.ended === true) throw new Refused('removed')
    return JSON.parse(JSON.stringify(value))
  }

  async brings(id: string): Promise<string> {
    const { ok, value } = await this.ask('/sealed/file', { device: this.device }, [id])
    if (!ok || !isObject(value) || typeof value.url !== 'string') throw new Refused('offline')
    return value.url
  }

  async sends(keys: Keys, told: string): Promise<number> {
    const letters: Letter[] = JSON.parse(told) ?? []
    for (const { id, kind, method, path, body } of letters) await keys.told(id, kind, JSON.stringify(await this.wants(method, path, body)))
    return letters.length
  }

  async untilNone(sends: () => Promise<number>): Promise<boolean> {
    for (let round = 0; round < MOST_ROUNDS; round += 1) if ((await sends()) === 0) return true
    return false
  }

  async rests(keys: Keys): Promise<void> {
    await this.untilNone(() => keys.letters().then((told) => this.sends(keys, told)))
  }
}
