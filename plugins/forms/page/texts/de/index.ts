import { asking } from './asking.ts'
import { filling } from './filling.ts'
import { making } from './making.ts'
import { results } from './results.ts'
import { settings } from './settings.ts'

export const de = { ...asking, ...filling, ...making, ...results, ...settings }
