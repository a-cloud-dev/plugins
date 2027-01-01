export function placeOfNear(line: string, near: string, word: string): number {
  if (word === '') return -1
  const before = near.replace(/^\.\.\./, '').trimEnd()
  const start = line.indexOf(before)
  return start < 0 ? line.lastIndexOf(word) : start + before.length - word.length
}

export function lineNow(before: readonly string[], now: readonly string[], line: number): number {
  const wanted = before[line - 1]
  if (wanted === undefined || now[line - 1] === wanted) return line
  let best = 0
  now.forEach((one, at) => {
    if (one === wanted && (best === 0 || Math.abs(at + 1 - line) < Math.abs(best - line))) best = at + 1
  })
  return best || line
}
