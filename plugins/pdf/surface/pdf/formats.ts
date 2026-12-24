import type { Words } from '../core/words.ts'
import type { Field, Rule } from './model.ts'

const GERMAN: Record<string, string> = { d: 'T', m: 'M', y: 'J' }

export const isRefusedValue = (cause: string | null): boolean => /^(format|range):/.test(cause ?? '')

export function typed({ value, rule }: Pick<Field, 'value' | 'rule'>): string {
  const [held = ''] = value
  const text = rule && /^-?\d*\.\d{11,}$/.test(held) ? String(Number(Number(held).toFixed(10))) : held
  return rule?.comma && /^-?\d*\.\d+$/.test(text) ? text.replace('.', ',') : text
}

function wantedOf({ kind, pattern }: Rule): Words {
  if (kind === 'date') return [`a date such as ${(pattern ?? '').toUpperCase()}`, `ein Datum wie ${(pattern ?? '').replace(/[dmy]/g, (sign) => GERMAN[sign] ?? sign)}`]
  if (kind === 'time') return [`a time such as ${pattern ?? ''}`, `eine Uhrzeit wie ${pattern ?? ''}`]
  if (kind === 'mask') return [`something of the form ${pattern ?? ''}`, `etwas in der Form ${pattern ?? ''}`]
  return ['a number', 'eine Zahl']
}

function limitsOf({ least, most, comma }: Rule): Words {
  const [low, high] = [least, most].map((limit) => (limit === null ? null : comma ? String(limit).replace('.', ',') : String(limit)))
  if (low !== null && high !== null) return [`a number from ${low} to ${high}`, `eine Zahl von ${low} bis ${high}`]
  return low === null ? [`a number up to ${high}`, `eine Zahl bis ${high}`] : [`a number from ${low} on`, `eine Zahl ab ${low}`]
}

export function refusalOf(field: Pick<Field, 'name' | 'hint' | 'rule'>, text: string, cause: string): Words {
  const name = field.hint ?? field.name
  const { rule } = field
  const limited = rule !== null && (rule.least !== null || rule.most !== null)
  const wanted: Words = cause.startsWith('range') ? (limited ? limitsOf(rule) : ['something else', 'etwas anderes']) : rule ? wantedOf(rule) : ['something else', 'etwas anderes']
  return [`“${text}” does not fit into “${name}”. It takes ${wanted[0]}. The field was left as it was.`, `„${text}“ passt nicht in „${name}“. Dorthin gehört ${wanted[1]}. Das Feld blieb, wie es war.`]
}
