import type { Words } from '../core/words.ts'

export type Shape = readonly [name: string, code: string, words: Words, example: Words]

export const NUMBER_FORMATS: readonly Shape[] = [
  ['General', 'General', ['General', 'Standard'], ['1234.5', '1234,5']],
  ['Number', '0.00', ['Number', 'Zahl'], ['1234.50', '1234,50']],
  ['Currency', '', ['Currency', 'Währung'], ['$1,234.50', '1.234,50 €']],
  ['Accounting', '', ['Accounting', 'Buchhaltung'], ['$ 1,234.50', '1.234,50 €']],
  ['Short Date', 'm/d/yyyy', ['Short date', 'Datum, kurz'], ['5/3/2026', '03.05.2026']],
  ['Long Date', '', ['Long date', 'Datum, lang'], ['Sunday, May 3, 2026', 'Sonntag, 3. Mai 2026']],
  ['Time', '', ['Time', 'Uhrzeit'], ['1:30:00 PM', '13:30:00']],
  ['Percentage', '0.00%', ['Percentage', 'Prozent'], ['12.50%', '12,50 %']],
  ['Fraction', '# ?/?', ['Fraction', 'Bruch'], ['1/2', '1/2']],
  ['Scientific', '0.00E+00', ['Scientific', 'Wissenschaftlich'], ['1.23E+03', '1,23E+03']],
  ['Text', '@', ['Text', 'Text'], ['1234', '1234']],
]

const EURO = '#,##0.00 [$€-407];[Red]-#,##0.00 [$€-407]'

export const SYMBOLS: readonly (readonly [string, Words, string])[] = [
  ['€', ['€ Euro', '€ Euro'], '#,##0.00 [$€-407]'],
  ['$', ['$ US dollar', '$ US-Dollar'], '[$$-409]#,##0.00'],
  ['£', ['£ Pound', '£ Pfund'], '[$£-809]#,##0.00'],
  ['CHF', ['CHF Swiss franc', 'CHF Schweizer Franken'], '[$CHF-807] #,##0.00'],
  ['red', ['€ Euro, negative in red', '€ Euro, negativ in Rot'], EURO],
]

const german = () => document.documentElement.lang.startsWith('de')

export function formatParams(name: string): { format: string } {
  if (name === 'Currency' || name === 'Accounting') return { format: german() ? SYMBOLS[0]?.[2] ?? name : name }
  return { format: name }
}

export function formatName(code: string): Words {
  const known = NUMBER_FORMATS.find(([name, held]) => held === code || name === code)
  if (known) return known[2]
  const bare = code.replace(/\[(Red|Rot|Blue|Black)\]/g, '')
  if (/\[\$|[€$£]/.test(bare)) return /_|\*/.test(bare) ? ['Accounting', 'Buchhaltung'] : ['Currency', 'Währung']
  if (/%/.test(bare)) return ['Percentage', 'Prozent']
  if (/E\+/.test(bare)) return ['Scientific', 'Wissenschaftlich']
  if (/[dy]|mmm/i.test(bare.replace(/"[^"]*"/g, ''))) return /mmm/i.test(bare) ? ['Long date', 'Datum, lang'] : ['Date', 'Datum']
  if (/[hs]/i.test(bare.replace(/"[^"]*"/g, ''))) return ['Time', 'Uhrzeit']
  if (/^[#0,.]+$/.test(bare)) return ['Number', 'Zahl']
  return ['Custom', 'Benutzerdefiniert']
}
