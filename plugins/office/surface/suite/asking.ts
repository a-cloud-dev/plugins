import type { Area } from './app.ts'

const MOST_MS = 20_000

export function asking(surface: Area): (what: 'now' | 'fresh', at?: string) => Promise<string> {
  const waiting = new Map<string, Set<(version: string) => void>>()
  surface.onMessage(({ type, data }) => {
    waiting.get(type)?.forEach((answer) => answer(String(data)))
    waiting.delete(type)
  })
  return (what, at) =>
    new Promise((resolve, reject) => {
      const answers = waiting.get(what) ?? new Set()
      waiting.set(what, answers.add(resolve))
      if (answers.size === 1) surface.send(what, at)
      setTimeout(() => reject(new Error('the page did not answer')), MOST_MS)
    })
}
