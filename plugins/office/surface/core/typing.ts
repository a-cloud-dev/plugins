const PIECES = /[\p{L}\p{M}\p{N}]+|[^\p{L}\p{M}\p{N}]\p{M}*/gu

export const pieces = (text: string): readonly string[] => text.match(PIECES) ?? []

const REST_MS = 2000

export class Writing {
  private left = ''
  private isBusy = false
  private typedAt = Infinity

  constructor(
    private send: (text: string) => Promise<unknown>,
    private rest: () => Promise<unknown>,
  ) {}

  type(text: string): void {
    this.left += text
    if (!this.isBusy) void this.drain()
  }

  flush(): Promise<unknown> {
    if (!this.left) return Promise.resolve()
    const parts = pieces(this.left)
    this.left = ''
    const now = Date.now()
    const rested = now - this.typedAt > REST_MS ? [this.rest()] : []
    this.typedAt = now
    return Promise.all([...rested, ...parts.map(this.send)])
  }

  private async drain(): Promise<void> {
    this.isBusy = true
    while (this.left) await this.flush()
    this.isBusy = false
  }
}
