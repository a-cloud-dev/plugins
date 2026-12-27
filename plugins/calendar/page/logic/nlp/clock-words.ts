const MONTH = 'jan(?:uary|uar)?|jän(?:ner)?|feb(?:ruary|ruar)?|mar(?:ch)?|mär(?:z)?|apr(?:il)?|may|mai|june?|juni|july?|juli|aug(?:ust)?|sept?(?:ember)?|oct(?:ober)?|okt(?:ober)?|nov(?:ember)?|dec(?:ember)?|dez(?:ember)?'
const DAY = '\\d{1,2}(?:st|nd|rd|th|\\.)?'
const RANGE = '(\\d{1,2})\\s*[-\u2013]\\s*(\\d{1,2})(?![\\d:.,-])'
const AFTER_DATE = new RegExp(`(?<![\\p{L}\\d])((?:${DAY}\\s*(?:${MONTH})|(?:${MONTH})\\.?\\s+${DAY})\\.?,?)\\s+${RANGE}`, 'iu')
const GERMAN_RANGE = /(?<![\d.:])(\d{1,2})\s*(?:bis|-|\u2013)\s*(\d{1,2})\s*uhr\b/i
const GERMAN_HOUR = /(?<![\d.:]|[-\u2013]\s*)(\d{1,2})\s*uhr\b(?!\s*\d)/gi
const GERMAN_DOTTED = /(?<![\d.:])(\d{1,2})\.(\d\d)\s*uhr\b/gi
const SHORT_DATE = /(?<![\d.:])(\d{1,2})\.\s?(\d{1,2})\.(?!\d)/g
const LAST_HOUR = 24

const isRange = (from: string, to: string) => Number(from) < Number(to) && Number(to) <= LAST_HOUR
const isHour = (hour: string) => Number(hour) < LAST_HOUR

export function writeOutDates(text: string, now: Date): string {
  const today = Date.UTC(now.getUTCFullYear(), now.getUTCMonth(), now.getUTCDate())
  return text.replace(SHORT_DATE, (said, day: string, month: string) => {
    const dateIn = (year: number) => new Date(Date.UTC(year, Number(month) - 1, Number(day)))
    const thisYear = dateIn(now.getUTCFullYear())
    if (thisYear.getUTCMonth() !== Number(month) - 1 || thisYear.getUTCDate() !== Number(day)) return said
    const next = thisYear.getTime() < today ? dateIn(now.getUTCFullYear() + 1) : thisYear
    return `${day}.${month}.${next.getUTCFullYear()}`
  })
}

export function writeOutClock(text: string): string {
  return text
    .replace(GERMAN_RANGE, (said, from: string, to: string) => (isRange(from, to) ? `${from}:00 - ${to}:00 Uhr` : said))
    .replace(GERMAN_DOTTED, '$1:$2 Uhr')
    .replace(GERMAN_HOUR, (said, hour: string) => (isHour(hour) ? `${hour}:00 Uhr` : said))
    .replace(AFTER_DATE, (said, date: string, from: string, to: string) => (isRange(from, to) ? `${date} ${from}:00 - ${to}:00` : said))
}
