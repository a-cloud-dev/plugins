export type Marks = { decimal: '.' | ','; group: '.' | ',' }
export type Counted = { value: number; format: string }

const NUMBER = /^[-−+]?\d[\d.,]*$/
const MONEY = /^([€$£])?\s*([-−+]?\d[\d.,]*)\s*([€$£%])?$/
const PARTS = { '.': /^[-−+]?\d{1,3}(\.\d{3})*(,\d+)?$|^[-−+]?\d+(,\d+)?$/, ',': /^[-−+]?\d{1,3}(,\d{3})*(\.\d+)?$|^[-−+]?\d+(\.\d+)?$/ }
const MOST_DIGITS = 15

const bare = (text: string): string => MONEY.exec(text.trim())?.[2] ?? ''

function commaIsDecimal(numbers: readonly string[]): boolean {
  const both = numbers.find((text) => text.includes(',') && text.includes('.'))
  if (both) return both.lastIndexOf(',') > both.lastIndexOf('.')
  const single = (mark: string) => numbers.some((text) => text.split(mark).length === 2 && (!/^\d{3}$/.test(text.split(mark)[1] ?? '') || /^[-−+]?0/.test(text)))
  const grouped = (mark: string) => numbers.some((text) => text.includes(mark))
  if (single(',')) return true
  return !single('.') && grouped('.')
}

export function marksOf(texts: readonly string[]): Marks {
  return commaIsDecimal(texts.map(bare).filter((text) => NUMBER.test(text))) ? { decimal: ',', group: '.' } : { decimal: '.', group: ',' }
}

export function numberOf(text: string, { decimal, group }: Marks): Counted | null {
  const found = MONEY.exec(text.trim())
  const digits = found?.[2] ?? ''
  if (!found || !PARTS[group].test(digits) || /^[-−+]?0\d/.test(digits) || digits.replace(/\D/g, '').length > MOST_DIGITS) return null
  const [before, after] = [found[1], found[3]]
  if (before && after) return null
  const places = digits.split(decimal)[1]?.length ?? 0
  const value = Number(digits.replaceAll(group, '').replace(decimal, '.').replace('−', '-'))
  const shown = `${digits.includes(group) ? '#,##0' : '0'}${places > 0 ? `.${'0'.repeat(places)}` : ''}`
  if (after === '%') return { value: Number((value / 100).toPrecision(MOST_DIGITS)), format: `${shown}%` }
  if (after) return { value, format: `${shown} "${after}"` }
  return { value, format: before ? `"${before}"${shown}` : shown === '0' ? 'General' : shown }
}
