export type Texts = (key: string) => string

export const isToday = (at: string, now = Date.now()): boolean => new Date(at).toDateString() === new Date(now).toDateString()

export const month = (t: Texts, at: string): string => new Intl.DateTimeFormat(t('locale'), { month: 'long', year: 'numeric' }).format(new Date(at))

export const joined = (t: Texts, people: { name: string }[]): string => new Intl.ListFormat(t('locale'), { type: 'conjunction' }).format(people.map((one) => one.name))

export const named = (emoji: string, title: string): string => (emoji === '' ? title : `${emoji} ${title}`)

const LEFT_OUT = /(^|\s)(-|NOT\s+)("[^"]*"|\S+)|(^|\s)(OR|AND)(?=\s|$)/g

export const wordsOf = (query: string): string[] => (query.replace(/[„“”«»]/g, '"').replace(LEFT_OUT, ' ').match(/[\p{L}\p{N}]{1,100}/gu) ?? []).slice(0, 20)
