import { ALIGNS, CLEAR, DASHES, FAR, FORMS, HEADS, INK, KINDS, LONGEST_TEXT, LONGEST_THING, MOST_POINTS, PLAIN, ROUTES, thinned, type Bind, type Json, type Patch, type Plain, type Thing } from './thing.ts'

const LONGEST_ID = 100
const MOST_GROUPS = 20
const LONGEST_MORE = LONGEST_THING

export const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === 'object' && value !== null && !Array.isArray(value)

export const isJson = (value: unknown): value is Json => value === null || ['string', 'number', 'boolean'].includes(typeof value) || (Array.isArray(value) ? value.every(isJson) : isRecord(value) && Object.values(value).every(isJson))

export function parsed(text: string): unknown {
  try {
    const value: unknown = JSON.parse(text)
    return value
  } catch {
    return null
  }
}

export const numberOf = (value: unknown, least = -FAR, most = FAR, instead = 0): number => (typeof value === 'number' && Number.isFinite(value) ? Math.min(most, Math.max(least, value)) : instead)

export const textOf = (value: unknown, longest = LONGEST_TEXT): string => (typeof value === 'string' ? value.slice(0, longest) : '')

export const idOf = (value: unknown): string | null => (typeof value === 'string' && value !== '' && value.length <= LONGEST_ID ? value : null)

export function oneOf<const Known extends readonly string[]>(known: Known, value: unknown, instead: Known[number]): Known[number] {
  return known.find((one) => one === value) ?? instead
}

export function colourOf(value: unknown, instead = INK): string {
  if (value === CLEAR) return CLEAR
  return typeof value === 'string' && /^#([0-9a-f]{3}|[0-9a-f]{6}|[0-9a-f]{8})$/i.test(value) ? value.toLowerCase() : instead
}

export function linkOf(value: unknown): string | null {
  return typeof value === 'string' && value.length <= 2000 && /^(https?:\/\/|mailto:)/i.test(value) ? value : null
}

export const opensOf = (value: unknown): string | null => {
  const link = linkOf(value)
  return link && /^(https:\/\/|mailto:)/i.test(link) ? link : null
}

function bindOf(value: unknown): Bind | null {
  const id = isRecord(value) ? idOf(value.id) : null
  return isRecord(value) && id ? { id, fx: numberOf(value.fx, -1, 2, 0.5), fy: numberOf(value.fy, -1, 2, 0.5) } : null
}

export function plainOf(value: unknown, longest = LONGEST_MORE): Plain {
  try {
    if (!isRecord(value) || JSON.stringify(value).length > longest) return {}
    return Object.fromEntries(Object.entries(value).flatMap(([key, held]) => (isJson(held) ? [[key, held]] : [])))
  } catch {
    return {}
  }
}

export const pointsOf = (value: unknown, most = MOST_POINTS): readonly number[] => (Array.isArray(value) && value.length % 2 === 0 ? thinned(value.slice(0, most * 40).map((one) => numberOf(one)), most) : [])

type Checks = { readonly [Key in keyof Required<Patch>]: (value: unknown) => Thing[Key] }

const CHECKS: Checks = {
  x: (value) => numberOf(value),
  y: (value) => numberOf(value),
  w: (value) => numberOf(value, 0),
  h: (value) => numberOf(value, 0),
  angle: (value) => numberOf(value, -7, 7),
  z: (value) => (typeof value === 'string' && /^[a-zA-Z][0-9A-Za-z]{0,199}$/.test(value) ? value : PLAIN.z),
  groups: (value) => (Array.isArray(value) ? value.slice(0, MOST_GROUPS).flatMap((one) => idOf(one) ?? []) : []),
  frame: idOf,
  locked: (value) => value === true,
  by: (value) => textOf(value, 200),
  form: (value) => oneOf(FORMS, value, 'rect'),
  stroke: (value) => colourOf(value),
  fill: (value) => colourOf(value, CLEAR),
  width: (value) => numberOf(value, 0.1, 200, 2),
  dash: (value) => oneOf(DASHES, value, 'solid'),
  opacity: (value) => numberOf(value, 0, 100, 100),
  text: (value) => textOf(value),
  ink: (value) => colourOf(value),
  size: (value) => numberOf(value, 0, 1000, PLAIN.size),
  align: (value) => oneOf(ALIGNS, value, 'center'),
  fixed: (value) => value === true,
  points: (value) => pointsOf(value),
  marker: (value) => value === true,
  start: bindOf,
  end: bindOf,
  head: (value) => oneOf(HEADS, value, 'none'),
  tail: (value) => oneOf(HEADS, value, 'none'),
  route: (value) => oneOf(ROUTES, value, 'straight'),
  picture: idOf,
  link: linkOf,
  more: (value) => plainOf(value),
}

export function patchOf(value: unknown): Patch {
  if (!isRecord(value)) return {}
  const patch: { -readonly [Key in keyof Patch]: Patch[Key] } = {}
  const take = <Key extends keyof Checks>(key: Key): void => {
    if (Object.hasOwn(value, key)) Object.assign(patch, { [key]: CHECKS[key](value[key]) })
  }
  for (const key of KEYS) take(key)
  return patch
}

function isKey(key: string): key is keyof Checks {
  return Object.hasOwn(CHECKS, key)
}

const KEYS = Object.keys(CHECKS).filter(isKey)

export function thingOf(value: unknown): Thing | null {
  const id = isRecord(value) ? idOf(value.id) : null
  if (!isRecord(value) || !id) return null
  const kind = KINDS.find((one) => one === value.kind)
  return kind ? { ...PLAIN, ...patchOf(value), id, kind } : null
}

export function slim(thing: Thing): Plain {
  const parts = Object.entries(thing).filter(([key, value]) => key === 'id' || key === 'kind' || !isKey(key) || JSON.stringify(value) !== JSON.stringify(PLAIN[key]))
  return Object.fromEntries(parts)
}
