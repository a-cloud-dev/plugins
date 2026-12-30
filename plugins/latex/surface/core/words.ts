import { createContext, use } from 'react'

export type Words = readonly [en: string, de: string]

export const LocaleContext = createContext('en')

export const said = ([en, de]: Words, locale: string): string => (locale.startsWith('de') ? de : en)

export function useWords(): (words: Words) => string {
  const locale = use(LocaleContext)
  return (words) => said(words, locale)
}
