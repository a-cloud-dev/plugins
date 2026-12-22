export function isYearless(value: string): boolean {
  return value.startsWith('--')
}

export function yearlessInput(value: string, locale = 'en'): string {
  const digits = value.replace(/\D/g, '')
  if (digits.length !== 4) return value
  return locale === 'de' ? `${digits.slice(2)}.${digits.slice(0, 2)}.` : `${digits.slice(0, 2)}-${digits.slice(2)}`
}

export function parseBirthday(text: string): string | null | undefined {
  const value = text.trim()
  if (value === '') return null
  const short = /^(\d{1,2})([-./])(\d{1,2})\.?$/.exec(value)
  if (short) {
    const dayFirst = short[2] === '.'
    const month = Number(dayFirst ? short[3] : short[1])
    const day = Number(dayFirst ? short[1] : short[3])
    return month >= 1 && month <= 12 && day >= 1 && day <= 31 ? `--${String(month).padStart(2, '0')}-${String(day).padStart(2, '0')}` : undefined
  }
  return /^\d{4}-\d{2}-\d{2}$/.test(value) ? value : undefined
}
