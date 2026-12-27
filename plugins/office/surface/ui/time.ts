export const shownTime = (date: string, locale: string): string => {
  const at = new Date(date)
  return Number.isNaN(at.getTime()) ? '' : at.toLocaleString(locale, { dateStyle: 'medium', timeStyle: 'short' })
}
