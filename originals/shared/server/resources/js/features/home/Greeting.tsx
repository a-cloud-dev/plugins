import { useT } from '@/i18n'

function partOfDay(hour: number): 'morning' | 'day' | 'evening' {
  if (hour < 11) return 'morning'
  if (hour < 18) return 'day'
  return 'evening'
}

export function greetingOf(t: ReturnType<typeof useT>, name: string, now: number): string {
  const first = name.split(' ')[0] ?? name
  return t(`home.greeting.${partOfDay(new Date(now).getHours())}`, { name: first })
}
