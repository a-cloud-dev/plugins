const underway = new Map<string, Promise<unknown>>()

export function sameAnswer<T>(asked: readonly unknown[], run: () => Promise<T>): Promise<T> {
  const key = JSON.stringify(asked)
  const known = underway.get(key) as Promise<T> | undefined
  if (known) return known
  const answer = run().finally(() => underway.delete(key))
  underway.set(key, answer)
  return answer
}
