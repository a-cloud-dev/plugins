import { useFormat, useT } from '@a-cloud/ui'
import type { OwnField, Sort } from '../generated.ts'

export const SORTS: Sort[] = ['text', 'number', 'money', 'day', 'truth', 'choice', 'link']

const PLAIN = /^-?\d{1,12}(\.\d{1,4})?$/
const SAMPLE = 12345.6

export const canonical = (typed: string, language: string): string | null => {
  const text = typed.replace(/[\s\u00a0\u202f'’]/g, '').replace('−', '-')
  const group = new Intl.NumberFormat(language).formatToParts(SAMPLE).find(({ type }) => type === 'group')?.value === '.' ? '.' : ','
  const point = group === '.' ? ',' : '.'
  const isGrouped = group === '.' ? /^-?\d{1,3}(\.\d{3})+(,\d+)?$/ : /^-?\d{1,3}(,\d{3})+(\.\d+)?$/
  const plain = isGrouped.test(text) ? text.replaceAll(group, '').replace(point, '.') : text.replace(',', '.')
  return PLAIN.test(plain) ? plain : null
}

export function useOwn() {
  const t = useT()
  const { when } = useFormat()
  const language = t('language')
  const shown = (field: OwnField | undefined, text: string): string => {
    if (!field || text === '') return ''
    if (field.sort === 'number') return PLAIN.test(text) ? new Intl.NumberFormat(language, { maximumFractionDigits: 4 }).format(Number(text)) : text
    if (field.sort === 'day') return when(text, 'date')
    if (field.sort === 'truth') return t(text === 'yes' ? 'yes' : 'no')
    if (field.sort === 'choice') return field.choices.find(({ id }) => String(id) === text)?.name ?? ''
    if (field.sort !== 'money') return text
    const [value, currency] = text.split(' ')
    return currency && Number.isFinite(Number(value)) ? new Intl.NumberFormat(language, { style: 'currency', currency }).format(Number(value)) : text
  }
  const typed = (field: OwnField | undefined, text: string): string => (field?.sort === 'number' || field?.sort === 'money' ? shown(field, text) : text)
  const read = (field: OwnField | undefined, text: string): string | null => (field?.sort === 'number' && text.trim() !== '' ? canonical(text, language) : text)
  return { shown, typed, read }
}
