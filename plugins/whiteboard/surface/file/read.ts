import { colourOf, idOf, isRecord, linkOf, numberOf, oneOf, parsed, plainOf, pointsOf, textOf } from '../model/check.ts'
import { hexOf } from '../draw/names.ts'
import { turned } from '../model/geometry.ts'
import { isPlace, places } from '../model/order.ts'
import { ALIGNS, CLEAR, DASHES, FORMS, HEADS, INK, PLAIN, round, ROUTES, type Bind, type Plain, type Thing } from '../model/thing.ts'
import { asideOf } from './aside.ts'
import { DERIVED, KNOWN, PEN, TEXT_KNOWN, USUAL } from './names.ts'
import { elements, seedOf } from './write.ts'

type Raw = Record<string, unknown>
export type Pictures = ReadonlyMap<string, string>
export type Opened = { readonly things: readonly Thing[]; readonly pictures: Pictures; readonly meta: Plain }

const WHOLE = 5_000_000
const PLACED = ['x', 'y', 'width', 'height']
const MOST_THINGS = 50_000
const MOST_FILE_POINTS = 50_000

const tintOf = (value: unknown, instead?: string): string => colourOf(hexOf(value), instead)

const ours = (raw: Raw): Raw => (isRecord(raw.customData) && isRecord(raw.customData.board) ? raw.customData.board : {})

function leftover(raw: Raw, known: readonly string[]): Plain {
  const rest = Object.entries(raw).filter(([key, value]) => !known.includes(key) && !DERIVED.includes(key) && !(key === 'seed' && value === seedOf(String(raw.id))) && !(key in USUAL && JSON.stringify(value) === USUAL[key]))
  const { customData, ...others } = Object.fromEntries(rest)
  const theirs = isRecord(customData) ? Object.fromEntries(Object.entries(customData).filter(([key]) => key !== 'board')) : {}
  return plainOf({ ...others, ...(Object.keys(theirs).length > 0 ? { customData: theirs } : {}) }, WHOLE)
}

function common(raw: Raw, id: string, z: string): Thing {
  return {
    ...PLAIN,
    id,
    z,
    x: numberOf(raw.x),
    y: numberOf(raw.y),
    w: numberOf(raw.width, 0),
    h: numberOf(raw.height, 0),
    angle: numberOf(raw.angle, -7, 7),
    groups: Array.isArray(raw.groupIds) ? raw.groupIds.slice(0, 20).flatMap((one) => idOf(one) ?? []) : [],
    frame: idOf(raw.frameId),
    locked: raw.locked === true,
    by: textOf(ours(raw).by, 200),
    stroke: tintOf(raw.strokeColor),
    fill: tintOf(raw.backgroundColor, CLEAR),
    width: numberOf(raw.strokeWidth, 0.1, 200, 2),
    dash: oneOf(DASHES, raw.strokeStyle, 'solid'),
    opacity: numberOf(raw.opacity, 0, 100, 100),
    link: linkOf(raw.link),
    more: leftover(raw, KNOWN),
  }
}

function bindOf(raw: unknown, held: unknown): Bind | null {
  const id = isRecord(raw) ? idOf(raw.elementId) : null
  if (!isRecord(raw) || !id) return null
  const [fx, fy] = Array.isArray(held) ? held : Array.isArray(raw.fixedPoint) ? raw.fixedPoint : [0.5, 0.5]
  return { id, fx: numberOf(fx, -1, 2, 0.5), fy: numberOf(fy, -1, 2, 0.5) }
}

const headOf = (value: unknown): Thing['head'] => (value === null || value === undefined ? 'none' : oneOf(HEADS, value, value === 'circle' || value === 'circle_outline' ? 'dot' : 'arrow'))

function flat(raw: Raw, thing: Thing): Pick<Thing, 'points' | 'x' | 'y' | 'w' | 'h' | 'angle'> {
  const points = Array.isArray(raw.points) ? raw.points.flatMap((point: unknown) => (Array.isArray(point) ? [numberOf(point[0]), numberOf(point[1])] : [])) : []
  const { x, y, w, h, angle } = thing
  if (angle === 0) return { points: pointsOf(points, MOST_FILE_POINTS), x, y, w, h, angle }
  const middle = { x: w / 2, y: h / 2 }
  const baked = Array.from({ length: points.length / 2 }, (_, at) => turned({ x: points[at * 2] ?? 0, y: points[at * 2 + 1] ?? 0 }, middle, angle))
  return { points: baked.flatMap((point) => [round(point.x), round(point.y)]), x, y, w, h, angle: 0 }
}

function line(raw: Raw, thing: Thing): Thing {
  const held = ours(raw)
  const route = raw.elbowed === true ? 'elbow' : isRecord(raw.roundness) ? 'curved' : 'straight'
  return { ...thing, ...flat(raw, thing), kind: 'line', route: oneOf(ROUTES, held.route, route), start: bindOf(raw.startBinding, held.start), end: bindOf(raw.endBinding, held.end), tail: headOf(raw.startArrowhead), head: headOf(raw.endArrowhead) }
}

function shape(raw: Raw, thing: Thing): Thing | null {
  const held = ours(raw)
  if (raw.type === 'rectangle' && held.kind === 'note') return { ...thing, kind: 'note', size: 0 }
  if (raw.type === 'rectangle') return { ...thing, kind: 'shape', form: isRecord(raw.roundness) ? 'round' : 'rect' }
  if (raw.type === 'ellipse') return { ...thing, kind: 'shape', form: 'oval' }
  if (raw.type === 'diamond') return { ...thing, kind: 'shape', form: 'diamond' }
  const form = FORMS.find((one) => one === held.form)
  return raw.type === 'line' && form ? { ...thing, kind: 'shape', form } : null
}

function thingOf(raw: Raw, id: string, z: string): Thing {
  const thing = common(raw, id, z)
  const held = ours(raw)
  const shaped = shape(raw, thing)
  if (shaped) return { ...shaped, ink: colourOf(held.ink), size: numberOf(held.size, 0, 1000, shaped.size), align: oneOf(ALIGNS, held.align, 'center') }
  if (raw.type === 'text') return { ...said(raw, thing), kind: 'text', stroke: INK, more: leftover(raw, [...KNOWN, ...TEXT_KNOWN]) }
  if (raw.type === 'arrow' || raw.type === 'line') return line(raw, thing)
  if (raw.type === 'freedraw') return { ...thing, ...flat(raw, thing), kind: 'pen', width: thing.width * PEN, marker: held.marker === true }
  if (raw.type === 'image') return { ...thing, kind: 'picture', picture: idOf(raw.fileId) }
  if (raw.type === 'frame') return { ...thing, kind: 'frame', text: textOf(raw.name, 200) }
  return { ...thing, kind: 'other', more: plainOf(raw, WHOLE) }
}

function said(raw: Raw, thing: Thing): Thing {
  const size = numberOf(raw.fontSize, 1, 1000, 20)
  return { ...thing, text: textOf(raw.originalText ?? raw.text), ink: tintOf(raw.strokeColor), size, align: oneOf(ALIGNS, raw.textAlign, 'left'), fixed: raw.autoResize === false }
}

function labelled(thing: Thing, raw: Raw): Thing {
  const { text, ink, size, align } = said(raw, thing)
  const extra = leftover(raw, [...KNOWN, ...TEXT_KNOWN])
  const label = { id: idOf(raw.id) ?? '', ...extra }
  const isOwn = label.id === `${thing.id}-t` && Object.keys(extra).length === 0
  return { ...thing, text, ink, align, size: thing.kind === 'note' && ours(raw).auto === true ? 0 : size, more: isOwn ? thing.more : { ...thing.more, label } }
}

function ordered(rows: readonly Raw[]): string[] {
  const keys = rows.map(({ index }) => (typeof index === 'string' && isPlace(index) ? index : null))
  const isKept = keys.every((key, at) => key !== null && (at === 0 || key >= (keys[at - 1] ?? key)))
  return isKept ? keys.map((key) => key ?? PLAIN.z) : places(rows.length)
}

const unmeasured = (): number => 0

function beside(thing: Thing, raw: Raw, label: Raw | undefined): Thing {
  if (thing.kind === 'other') return thing
  const [own = {}, words = {}] = elements([thing], unmeasured)
  const was = asideOf(raw, own)
  const said = label ? asideOf(label, words, PLACED) : {}
  if (!('was' in was) && !('was' in said)) return thing
  const held = isRecord(thing.more.label) ? thing.more.label : label ? { id: label.id } : {}
  return { ...thing, more: { ...thing.more, ...was, ...('was' in said ? { label: plainOf({ ...held, ...said }, WHOLE) } : {}) } }
}

const holderOf = (raw: Raw): string | null => (raw.type === 'text' ? (idOf(raw.containerId) ?? idOf(ours(raw).for)) : null)

export function things(elements: readonly unknown[]): Thing[] {
  const rows = elements.filter(isRecord).filter((raw) => raw.isDeleted !== true && idOf(raw.id) !== null && typeof raw.type === 'string')
  const labels = new Map(rows.flatMap((raw) => (holderOf(raw) ? [[holderOf(raw), raw]] : [])))
  const known = new Set(rows.filter((raw) => ['rectangle', 'ellipse', 'diamond'].includes(String(raw.type)) || (raw.type === 'line' && typeof ours(raw).form === 'string')).map(({ id }) => id))
  const free = rows.filter((raw) => !known.has(holderOf(raw)))
  if (free.length > MOST_THINGS) throw new Error('too many')
  const keys = ordered(free)
  const all = new Map<string, Thing>()
  free.forEach((raw, at) => {
    const id = idOf(raw.id) ?? ''
    const thing = thingOf(raw, id, keys[at] ?? PLAIN.z)
    const label = known.has(id) ? labels.get(id) : undefined
    all.set(id, beside(label ? labelled(thing, label) : thing, raw, label))
  })
  return [...all.values()]
}

const isPictureUrl = (url: unknown): url is string => typeof url === 'string' && /^data:image\/[\w.+-]{1,40};base64,/.test(url)

export function picturesOf(files: unknown): Map<string, string> {
  const held = isRecord(files) ? Object.entries(files) : []
  return new Map(held.flatMap(([key, file]) => (isRecord(file) && isPictureUrl(file.dataURL) ? [[key, file.dataURL] as const] : [])))
}

function groundOf({ viewBackgroundColor: ground, ...app }: Raw): Plain {
  const paper = tintOf(ground, '#ffffff')
  const rest = Object.entries(app).filter(([key, value]) => key !== 'gridSize' || value !== null)
  return { paper, ...plainOf(ground === undefined || ground === paper ? {} : { ground: [ground, paper] }), ...(rest.length > 0 ? { app: plainOf(Object.fromEntries(rest)) } : {}) }
}

export function opened(text: string): Opened {
  const value = text.trim() === '' ? { elements: [] } : parsed(text)
  if (!isRecord(value) || !Array.isArray(value.elements)) throw new Error('not a board')
  const state = isRecord(value.appState) ? value.appState : {}
  const board = isRecord(value.board) ? value.board : {}
  return { things: things(value.elements), pictures: picturesOf(value.files), meta: { ...plainOf(board), ...groundOf(state) } }
}
