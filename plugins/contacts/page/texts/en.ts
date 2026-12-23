import { people } from './people.en.ts'
import { tools } from './tools.en.ts'

export const en: Record<string, string> = { ...people, ...tools }
