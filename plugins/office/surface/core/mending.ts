export type Mended = { start: number; old: string; new: string }

const OBJECT = '\uFFFC'

export function mended(before: string, after: string): Mended | null {
  if (before === after) return null
  const [old, now] = [[...before], [...after]]
  const least = Math.min(old.length, now.length)
  let start = 0
  while (start < least && old[start] === now[start]) start += 1
  let same = 0
  while (same < least - start && old[old.length - 1 - same] === now[now.length - 1 - same]) same += 1
  if (old.length - same === start) {
    if (start > 0 && old[start - 1] !== OBJECT) start -= 1
    else if (same > 0 && old[start] !== OBJECT) same -= 1
  }
  return { start, old: old.slice(start, old.length - same).join(''), new: now.slice(start, now.length - same).join('') }
}
