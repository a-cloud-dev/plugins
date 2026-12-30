import type { IconName } from '@a-cloud/ui'
import { BLANK, newId, type Item, type Kind } from './types.ts'

export const SIGNS: Record<Kind, IconName> = {
  short: 'text-box',
  long: 'align-left',
  one: 'accept',
  many: 'checklist',
  drop: 'list',
  scale: 'ruler',
  stars: 'star',
  grid: 'table',
  number: 'sum',
  date: 'calendar',
  time: 'clock',
  address: 'inbox',
  file: 'paperclip',
  text: 'pilcrow',
  picture: 'picture',
  section: 'page-break',
}

export const make = (kind: Kind): Item => ({ ...BLANK, id: newId(), kind, high: 5 })

export const copyOf = (item: Item): Item => ({ ...item, id: newId() })
