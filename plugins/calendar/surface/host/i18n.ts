export type Locale = 'en' | 'de'

const GAP = /\{(\w+)\}/g

export function useLocale(): Locale {
  return document.documentElement.lang.startsWith('de') ? 'de' : 'en'
}

export function interpolate(template: string, params: Record<string, string | number> | undefined, locale: Locale): string {
  if (!params) return template
  return template.replace(GAP, (gap, name: string) => {
    const value = params[name]
    if (value === undefined) return gap
    return typeof value === 'number' ? new Intl.NumberFormat(locale).format(value) : value
  })
}
