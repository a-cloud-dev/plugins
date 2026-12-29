import { Engine, EngineError } from '../../../../kit/shared/surface/engine.ts'

export type Sheet = { width: number; height: number }
export type Trouble = 'locked' | 'damaged' | 'unloaded'
type Overview = { pages: Sheet[] }

const MOST_OPENED = 25

const troubleOf = (cause: unknown): Trouble => {
  const said = cause instanceof Error ? cause.message : ''
  return said.includes('password') ? 'locked' : 'damaged'
}

export class Reader {
  private engine: Promise<Engine> | null = null
  private opened = 0

  constructor(private assets: string) {}

  private started(): Promise<Engine> {
    this.engine ??= Engine.start('view', this.assets, () => (this.engine = null))
    return this.engine
  }

  async open(bytes: ArrayBuffer): Promise<Sheet[] | Trouble> {
    this.opened += 1
    if (this.opened % MOST_OPENED === 0) this.stop()
    const engine = await this.started().catch(() => null)
    if (!engine) {
      this.engine = null
      return 'unloaded'
    }
    try {
      return (await engine.call<Overview>('open', new Uint8Array(bytes))).pages
    } catch (cause) {
      return troubleOf(cause)
    }
  }

  async draw(page: number, scale: number): Promise<ImageBitmap | null> {
    try {
      return await (await this.started()).call<ImageBitmap>('picture', { page, scale, region: null })
    } catch (cause) {
      if (cause instanceof EngineError) return null
      throw cause
    }
  }

  private stop(): void {
    void this.engine?.then((engine) => engine.stop())
    this.engine = null
  }
}
