export class Bell {
  private waiting = new Set<() => void>()

  ring(): void {
    this.waiting.forEach((go) => go())
  }

  async until(done: () => boolean, most: number): Promise<boolean> {
    const end = Date.now() + most
    while (!done() && Date.now() < end) await this.next(end - Date.now())
    return done()
  }

  private next(most: number): Promise<void> {
    return new Promise((resolve) => {
      const go = () => {
        this.waiting.delete(go)
        clearTimeout(timer)
        resolve()
      }
      const timer = setTimeout(go, most)
      this.waiting.add(go)
    })
  }
}

export class Queue {
  private last: Promise<unknown> = Promise.resolve()

  run<T>(work: () => Promise<T>): Promise<T> {
    const next = this.last.then(work)
    this.last = next.catch(() => undefined)
    return next
  }
}
