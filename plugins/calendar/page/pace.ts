type Clock = { now: () => number; wait: (ms: number) => Promise<void> }

const CLOCK: Clock = { now: () => Date.now(), wait: (ms) => new Promise((resolve) => setTimeout(resolve, ms)) }

export type Gate = () => Promise<void>

export function gateOf(most: number, windowMs: number, { now, wait }: Clock = CLOCK): Gate {
  let times: number[] = []
  let last: Promise<void> = Promise.resolve()
  const enter = async () => {
    times = times.filter((at) => now() - at < windowMs)
    const oldest = times[0]
    if (times.length >= most && oldest !== undefined) {
      await wait(windowMs - (now() - oldest))
      times = times.slice(1)
    }
    times.push(now())
  }
  return () => (last = last.then(enter))
}

export function calmed(run: () => void, ms: number, { now, wait }: Clock = CLOCK): () => void {
  let ran = -Infinity
  let isWaiting = false
  const go = () => {
    isWaiting = false
    ran = now()
    run()
  }
  return () => {
    if (isWaiting) return
    const left = ran + ms - now()
    if (left <= 0) return go()
    isWaiting = true
    void wait(left).then(go)
  }
}
