export function coalesced<T>(run: (value: T) => Promise<unknown>): (value: T) => Promise<void> {
  let next: { value: T } | null = null
  let busy: Promise<void> | null = null
  const follow = async () => {
    while (next) {
      const { value } = next
      next = null
      await run(value)
    }
    busy = null
  }
  return (value) => {
    next = { value }
    busy ??= follow()
    return busy
  }
}
