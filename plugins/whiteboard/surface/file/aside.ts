import { isJson, isRecord } from '../model/check.ts'
import type { Json, Plain, Thing } from '../model/thing.ts'

type Raw = Readonly<Record<string, unknown>>

const SHAPE: readonly string[] = ['angle', 'points', 'elbowed']
const HELD: readonly string[] = [...SHAPE, 'x', 'y', 'width', 'height', 'strokeColor', 'backgroundColor', 'strokeWidth', 'strokeStyle', 'opacity', 'link', 'groupIds', 'frameId', 'locked', 'roundness', 'startArrowhead', 'endArrowhead', 'startBinding', 'endBinding', 'fileId', 'name', 'textAlign', 'verticalAlign', 'lineHeight', 'autoResize', 'containerId', 'originalText']
const WORDS: readonly string[] = ['text', 'width', 'height']
const LONGEST_MARK = 60

function markOf(value: unknown): string {
  const text = JSON.stringify(value) ?? ''
  if (text.length <= LONGEST_MARK) return text
  let sum = 5381
  for (let at = 0; at < text.length; at += 1) sum = ((sum * 33) ^ text.charCodeAt(at)) >>> 0
  return `${text.length}.${sum}`
}

const shapeOf = (written: Raw): string => markOf(SHAPE.map((key) => written[key] ?? null))

const jsonOf = (value: unknown): Json => (isJson(value) ? value : null)

export function asideOf(raw: Raw, written: Raw, except: readonly string[] = []): Plain {
  const keys = HELD.filter((key) => !except.includes(key) && raw[key] !== undefined && written[key] !== undefined && JSON.stringify(raw[key]) !== JSON.stringify(written[key]))
  if (keys.length === 0) return {}
  const values = Object.fromEntries(keys.map((key) => [key, [jsonOf(raw[key]), markOf(written[key])]]))
  const shape: Plain = keys.some((key) => SHAPE.includes(key)) ? { shape: shapeOf(written) } : {}
  const words: Plain = keys.includes('originalText') ? { words: Object.fromEntries(WORDS.map((key) => [key, jsonOf(raw[key])])) } : {}
  return { was: { values, ...shape, ...words } }
}

export function restored(written: Plain, was: Json | undefined): Plain {
  if (!isRecord(was) || !isRecord(was.values)) return written
  const { values } = was
  const isSameShape = was.shape === shapeOf(written)
  const back = HELD.flatMap((key) => {
    const held = values[key]
    if (!Array.isArray(held) || held[1] !== markOf(written[key]) || (SHAPE.includes(key) && !isSameShape)) return []
    return [[key, jsonOf(held[0])] as const]
  })
  const words = isRecord(was.words) && back.some(([key]) => key === 'originalText') ? Object.entries(was.words).filter(([key]) => WORDS.includes(key)) : []
  return { ...written, ...Object.fromEntries([...back, ...words.map(([key, value]) => [key, jsonOf(value)] as const)]) }
}

const isHeld = (more: unknown, key: string): boolean => isRecord(more) && isRecord(more.was) && isRecord(more.was.values) && Object.hasOwn(more.was.values, key)

export const isCut = ({ more }: Thing): boolean => isHeld(more, 'originalText') || isHeld(more, 'name') || isHeld(more.label, 'originalText')
