type Found = { from: number; at: number }

export class Ahead {
  private readonly source: string
  private readonly held = new Map<string, Found>()

  constructor(source: string) {
    this.source = source
  }

  find(words: string, from: number): number {
    const last = this.held.get(words)
    if (last && from >= last.from && (last.at < 0 || last.at >= from)) return last.at
    const at = this.source.indexOf(words, from)
    this.held.set(words, { from, at })
    return at
  }

  end(words: string, from: number): number {
    const at = this.find(words, from)
    return at < 0 ? this.source.length : at
  }
}

export function pairsIn(source: string): Map<number, number> {
  const pairs = new Map<number, number>()
  let open: number[] = []
  for (let at = 0; at < source.length; at += 1) {
    const sign = source[at]
    if (sign === '\\') at += 1
    else if (sign === '{') open.push(at)
    else if (sign === '\n' && source[at + 1] === '\n') open = []
    else if (sign === '}') {
      const from = open.pop()
      if (from !== undefined) pairs.set(from, at)
    }
  }
  return pairs
}
