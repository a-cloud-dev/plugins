import type { Store } from '../core/store.ts'

const REST_MS = 1500

export class PlaceKeeper {
  private timer: ReturnType<typeof setTimeout> | undefined

  constructor(
    private frame: Pick<Store<{ page: number }>, 'get' | 'subscribe'>,
    private tell: (page: number) => void,
    private told: number,
  ) {}

  start(): () => void {
    let seen = this.frame.get().page
    const leave = this.frame.subscribe(() => {
      const { page } = this.frame.get()
      if (page === seen) return
      seen = page
      clearTimeout(this.timer)
      this.timer = setTimeout(this.now, REST_MS)
    })
    return () => (leave(), this.now())
  }

  now = (): void => {
    clearTimeout(this.timer)
    const { page } = this.frame.get()
    if (page === this.told) return
    this.told = page
    this.tell(page)
  }
}
