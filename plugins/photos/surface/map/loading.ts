const PACE_MS = 16
const MOST_KEPT = 600

type Wish = { key: string; name: string; show: (address: string) => void; isInSight: () => boolean }

export type Loading = { want: (wish: Wish) => void }

export function loadingOf(read: (name: string) => Promise<ArrayBuffer>): Loading {
  const kept = new Map<string, string>()
  const lost = new Set<string>()
  let waiting: Wish[] = []
  let timer: ReturnType<typeof setInterval> | undefined

  const load = async ({ key, name, show }: Wish) => {
    try {
      const address = URL.createObjectURL(new Blob([await read(name)], { type: 'image/webp' }))
      kept.set(key, address)
      show(address)
    } catch {
      lost.add(key)
    }
    for (const [old, address] of kept) {
      if (kept.size <= MOST_KEPT) return
      kept.delete(old)
      URL.revokeObjectURL(address)
    }
  }
  const next = () => {
    waiting = waiting.filter(({ isInSight }) => isInSight())
    const wish = waiting.shift()
    if (wish) return void load(wish)
    clearInterval(timer)
    timer = undefined
  }
  return {
    want: (wish) => {
      const address = kept.get(wish.key)
      if (address !== undefined) return wish.show(address)
      if (lost.has(wish.key)) return
      waiting.push(wish)
      timer ??= setInterval(next, PACE_MS)
    },
  }
}
