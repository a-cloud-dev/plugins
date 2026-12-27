import type { ParsedResult } from 'chrono-node'

type Found = Pick<ParsedResult, 'index' | 'text'>

const HOURS = /(?<![\d.,:\p{L}-])(\d{1,2})\s*[-\u2013]\s*(\d{1,2})(?![\d.,:\p{L}-])/u
const BARE_RANGE = /^\d{1,2}\s*[-\u2013]\s*\d{1,2}$/
const LAST_HOUR = 24

export function isBareRange(text: string): boolean {
  return BARE_RANGE.test(text.trim())
}

export function writeOutHours(text: string, dates: readonly Found[], hasDay: boolean): string {
  const range = HOURS.exec(text)
  if (!range) return text
  const [whole, from, to] = range
  const isTaken = dates.some((date) => date.index < range.index + whole.length && range.index < date.index + date.text.length)
  if (!hasDay || isTaken || Number(from) >= Number(to) || Number(to) > LAST_HOUR) return text
  return `${text.slice(0, range.index)}${from}:00 - ${to}:00${text.slice(range.index + whole.length)}`
}
