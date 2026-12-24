import type { Words } from '../core/words.ts'

const ODD = /[^\p{L}\p{N}_.]/gu

const written = (name: string): string => name.replace(ODD, (sign) => `\\${sign}`)

export function formulaFrom(text: string, names: readonly string[]): string {
  const known = [...names].sort((a, b) => b.length - a.length).filter((name) => written(name) !== name)
  const parts = known.map((name) => name.replace(/[.*+?^${}()|[\]\\]/g, '\\$&'))
  const named = parts.length > 0 ? text.replace(new RegExp(parts.join('|'), 'gu'), written) : text
  return named.replace(/(\d),(?=\d)/g, '$1.').replace(/[×·]/g, '*').replace(/[÷:]/g, '/').replace(/[−–]/g, '-').trim()
}

export function shownFormula(text: string, comma: boolean): string {
  const plain = text.replace(/\\(.)/gu, '$1')
  return comma ? plain.replace(/(?<![\p{L}\p{N}_.])(\d+)\.(\d+)/gu, '$1,$2') : plain
}

export function formulaRefused(cause: string): Words {
  const name = cause.replace(/^formula:\s*/, '')
  if (name) return [`There is no other field named “${name}”. The formula was left as it was.`, `Es gibt kein anderes Feld namens „${name}“. Die Formel blieb, wie sie war.`]
  return ['This formula cannot be worked out. Write it like Price * (Amount + 1).', 'Diese Formel lässt sich nicht ausrechnen. Schreib sie zum Beispiel so: Preis * (Menge + 1).']
}
