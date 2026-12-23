import { interpolate, useLocale, type Locale } from '@/host/i18n'
import { deCalendar } from './de'
import { enCalendar } from './en'

type Params = Record<string, string | number>
export type CalendarMessageKey = keyof typeof enCalendar
export type CalendarTranslator = (key: CalendarMessageKey, params?: Params) => string

const catalogues: Record<Locale, Record<CalendarMessageKey, string>> = { en: enCalendar, de: deCalendar }

export function calendarTranslator(locale: Locale): CalendarTranslator {
  return (key, params) => interpolate(catalogues[locale][key], params, locale)
}

export function useCalendarT(): CalendarTranslator {
  return calendarTranslator(useLocale())
}

export type { Locale }
