import { useEffect } from '@a-cloud/ui'

let walked: readonly string[] = []

export function useWalk(keys: readonly string[]) {
  useEffect(() => {
    walked = keys
  })
}

export function neighboursOf(key: string): { at: number; total: number; before: string | undefined; after: string | undefined } | null {
  const at = walked.indexOf(key)
  if (at < 0 || walked.length < 2) return null
  return { at: at + 1, total: walked.length, before: walked[at - 1], after: walked[at + 1] }
}
