import type { SurfaceFact, SurfaceField, SurfaceSection } from '@a-cloud/ui/surface'
import type { Words } from '../core/words.ts'
import type { Field, FormSpec, Value, Values } from './FormDialog.tsx'
import { toRead, unitWords, type Unit } from './units.ts'

type Say = (words: Words) => string
type Line = SurfaceField<unknown> | SurfaceFact
type Part = Line | SurfaceSection
type Asked = { title: string; description?: string; confirm?: string; danger?: true; columns?: 2; fields: Record<string, Part>; error?: string; errors?: Record<string, string> }
type Answer = { values: Record<string, unknown>; changed: readonly string[] }

export type AskAny = (dialog: Asked) => Promise<Answer | null>

const MOST_FIELDS = 24
const MOST_OPTIONS = 200
const LONGEST_START = 2000
const LONGEST_ANSWER = 10_000
const LONGEST_WORD = 200
const WIDE_FROM = 7
const MOST_NUMBERS = 4
const POINTS_PER_CM = 72 / 2.54

const isMeasure = ({ unit }: { unit: Unit }): boolean => unit === 'length' || unit === 'pt'
const isSecret = (field: Field): boolean => field.type === 'text' && field.secret === true
const clipped = (text: string): string => (text.length > LONGEST_WORD ? `${text.slice(0, LONGEST_WORD - 1)}…` : text)

const isDrawn = (field: Field, start: Value): boolean => {
  switch (field.type) {
    case 'own':
      return false
    case 'fact':
      return toRead(start).length <= LONGEST_START
    case 'choice':
      return field.options.length > 0 && field.options.length <= MOST_OPTIONS && field.options.every(([key]) => key.length <= LONGEST_WORD)
    case 'text':
      return !field.endless && String(start ?? '').length <= LONGEST_START && (field.suggestions ?? []).every((one) => one.length <= LONGEST_WORD) && (field.suggestions ?? []).length <= MOST_OPTIONS
    default:
      return true
  }
}

export const isAskable = ({ fields, start }: FormSpec): boolean => fields.length <= MOST_FIELDS && fields.every((field) => isDrawn(field, start[field.key] ?? null))

const isWide = (fields: readonly Field[]): boolean => fields.length >= WIDE_FROM || (fields.length > 1 && fields.length <= MOST_NUMBERS && fields.every(({ type }) => type === 'number'))

const rounded = (value: number): number => Math.round(value * 1000) / 1000
const withoutNoise = (value: number): number => Math.round(value * 1e6) / 1e6
const inCm = (points: number | undefined): number | undefined => (points === undefined ? undefined : rounded(points / POINTS_PER_CM))

function numberFor(field: Extract<Field, { type: 'number' }>, label: string, value: Value, say: Say): SurfaceField<unknown> {
  const isLength = field.unit === 'length'
  const shown = (one: number | undefined) => (isLength || one === undefined ? inCm(one) : withoutNoise(one))
  const unit = isLength ? 'cm' : say(unitWords(field.unit))
  const least = shown(field.least)
  const most = shown(field.most)
  return {
    kind: 'number',
    label,
    ...(value !== null ? { value: shown(Number(value)) ?? null } : field.empty ? {} : { value }),
    ...(unit === '' ? {} : { unit }),
    ...(least === undefined ? {} : { least }),
    ...(most === undefined ? {} : { most }),
    ...(field.step === undefined ? {} : { step: field.step }),
    ...(!isMeasure(field) && (field.step !== undefined || field.fraction) ? { between: true } : {}),
    ...(field.empty ? {} : { required: true }),
  }
}

function drawn(field: Field, value: Value | undefined = null, say: Say): Line {
  const label = clipped(say(field.words))
  switch (field.type) {
    case 'fact':
      return { kind: 'fact', label, value: toRead(value) }
    case 'number':
      return numberFor(field, label, value, say)
    case 'text':
      if (field.secret) return { kind: 'password', label, maxLength: LONGEST_ANSWER }
      return {
        kind: field.long ? 'textarea' : 'text',
        label,
        value: String(value ?? ''),
        maxLength: LONGEST_ANSWER,
        ...(field.hint ? { example: clipped(say(field.hint)) } : {}),
        ...(field.suggestions ? { suggestions: field.suggestions } : {}),
      }
    case 'choice': {
      const options = field.options.map(([key, words]) => ({ value: key, label: clipped(say(words)) }))
      const held = String(value ?? '')
      return { kind: 'select', label, value: options.some((option) => option.value === held) ? held : null, options }
    }
    case 'check':
      return { kind: 'checkbox', label, value }
    case 'colour':
      return { kind: 'colour', label, value: value ? `#${value}` : field.none ? '' : null, ...(field.none ? { none: say(field.none) } : {}) }
    default:
      throw new Error(`a.cloud cannot draw a field of the type ${field.type}`)
  }
}

function heardAs(field: Field, value: unknown): Value {
  if (field.type === 'number' && field.unit === 'length' && typeof value === 'number') return rounded(value * POINTS_PER_CM)
  if (field.type === 'colour') return typeof value === 'string' && value !== '' ? value.replace('#', '').toUpperCase() : null
  return typeof value === 'string' || typeof value === 'number' || typeof value === 'boolean' ? value : null
}

type Row = { name: string; field: Field }

function partsOf(rows: readonly Row[], values: Values, say: Say): Record<string, Part> {
  const parts: Record<string, Part> = {}
  let inside: Record<string, Line> | null = null
  rows.forEach(({ name, field }, at) => {
    if (field.section) {
      inside = {}
      parts[`s${at}`] = { kind: 'section', title: clipped(say(field.section)), fields: inside }
    }
    ;(inside ?? parts)[name] = drawn(field, values[field.key] ?? (field.type === 'check' && !(field.key in values) ? false : null), say)
  })
  return parts
}

function refusalOf(rows: readonly Row[], values: Values, reason: string | undefined, say: Say): Pick<Asked, 'error' | 'errors'> {
  if (reason === undefined) return {}
  if (reason !== '') return { error: reason.slice(0, LONGEST_START) }
  const missing = say(['Something is still missing here.', 'Hier fehlt noch eine Angabe.'])
  const empty = rows.find(({ field }) => field.type === 'text' && !String(values[field.key] ?? '').trim())
  return empty ? { errors: { [empty.name]: missing } } : { error: missing }
}

export async function askForm(dialog: AskAny, say: Say, spec: FormSpec): Promise<FormSpec | null> {
  const rows = spec.fields.map((field, at) => ({ name: `f${at}`, field }))
  const ask = async (values: Values, changed: ReadonlySet<string>, reason?: string): Promise<FormSpec | null> => {
    const answer = await dialog({
      title: clipped(say(spec.words)),
      ...(spec.note ? { description: say(spec.note) } : {}),
      ...(spec.done ? { confirm: say(spec.submit ?? ['OK', 'OK']) } : {}),
      ...(spec.danger ? { danger: true } : {}),
      ...(isWide(spec.fields) ? { columns: 2 } : {}),
      fields: partsOf(rows, values, say),
      ...refusalOf(rows, values, reason, say),
    }).catch(() => 'refused' as const)
    if (answer === 'refused') return { ...spec, start: values, note: reason ? [reason, reason] : spec.note, ...(spec.done ? { done: (last, more) => spec.done?.(last, new Set([...changed, ...more])) } : {}) }
    if (!answer) return null
    const touched = rows.filter(({ name, field }) => isSecret(field) || answer.changed.includes(name))
    const written = { ...values, ...Object.fromEntries(touched.map(({ name, field }) => [field.key, heardAs(field, answer.values[name])])) }
    const all = new Set([...changed, ...touched.map(({ field }) => field.key)])
    const refused = await spec.done?.(written, all)
    return typeof refused === 'string' ? ask(written, all, refused) : null
  }
  return ask(spec.start, new Set())
}
