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

function met(text: readonly string[], sought: readonly string[], start: number): boolean {
  let at = 0
  while (at < start) at += sought.every((letter, index) => text[at + index] === letter) ? sought.length : 1
  return at === start
}

export function reachable(before: string, change: Mended): Mended {
  const text = [...before]
  let { start } = change
  const end = start + [...change.old].length
  while (start > 0 && !met(text, text.slice(start, end), start)) start -= 1
  const more = text.slice(start, change.start).join('')
  return { start, old: more + change.old, new: more + change.new }
}
