import { outline } from '../model/geometry.ts'
import { laid, LINE, type Measure } from '../model/layout.ts'
import { byPlace } from '../model/order.ts'
import { CLEAR, PLAIN, round, type Bind, type Json, type Plain, type Thing } from '../model/thing.ts'
import { restored } from './aside.ts'
import { PEN } from './names.ts'

const EXTENSION = 'https://excalidraw.com'
const TYPES: Partial<Record<Thing['form'], string>> = { rect: 'rectangle', round: 'rectangle', oval: 'ellipse', diamond: 'diamond' }

export function seedOf(id: string): number {
  let seed = 7
  for (const letter of id) seed = (seed * 31 + letter.charCodeAt(0)) % 2147483647
  return seed + 1
}

const isPlain = (value: Json | undefined): value is Plain => typeof value === 'object' && value !== null && !Array.isArray(value)

function custom(thing: Thing, board: Plain, more: Plain = thing.more): Plain {
  const theirs = isPlain(more.customData) ? more.customData : {}
  const held = { ...(thing.by === '' ? {} : { by: thing.by }), ...board }
  const all = { ...theirs, ...(Object.keys(held).length > 0 ? { board: held } : {}) }
  return Object.keys(all).length > 0 ? { customData: all } : {}
}

function common(thing: Thing, bound: readonly Plain[]): Plain {
  const { label: _label, was: _was, ...more } = thing.more
  const seed = seedOf(thing.id)
  return {
    roughness: 0,
    fillStyle: 'solid',
    seed,
    ...more,
    id: thing.id,
    x: thing.x,
    y: thing.y,
    width: thing.w,
    height: thing.h,
    angle: thing.angle,
    strokeColor: thing.stroke,
    backgroundColor: thing.fill,
    strokeWidth: thing.width,
    strokeStyle: thing.dash,
    opacity: thing.opacity,
    groupIds: thing.groups,
    frameId: thing.frame,
    locked: thing.locked,
    link: thing.link,
    roundness: null,
    index: thing.z,
    version: 1,
    versionNonce: seed,
    updated: 1,
    isDeleted: false,
    boundElements: bound.length > 0 ? bound : null,
  }
}

function texted(thing: Thing, measure: Measure): Plain {
  const { lines, size, width } = laid(thing, measure)
  return { text: lines.join('\n'), originalText: thing.text, fontSize: size, textAlign: thing.align, lineHeight: LINE, width: round(width), height: round(lines.length * size * LINE) }
}

function label(thing: Thing, holder: string, measure: Measure): Plain {
  const { was, ...held } = isPlain(thing.more.label) ? thing.more.label : {}
  const written = texted(thing, measure)
  const [w, h] = [Number(written.width), Number(written.height)]
  const isBound = holder !== 'line'
  const left = thing.align === 'left' ? thing.x + 10 : thing.align === 'right' ? thing.x + thing.w - w - 10 : thing.x + (thing.w - w) / 2
  const made: Plain = {
    ...common({ ...thing, more: held, link: null }, []),
    fontFamily: 2,
    ...held,
    ...written,
    id: typeof held.id === 'string' ? held.id : `${thing.id}-t`,
    type: 'text',
    x: round(left),
    y: round(thing.y + (thing.h - h) / 2),
    strokeColor: thing.ink,
    backgroundColor: CLEAR,
    verticalAlign: 'middle',
    autoResize: true,
    containerId: isBound ? thing.id : null,
    ...custom({ ...thing, by: '' }, { ...(thing.kind === 'note' && thing.size === 0 ? { auto: true } : {}), ...(isBound ? {} : { for: thing.id }) }, held),
  }
  return restored(made, was)
}

const bindText = (bind: Bind | null): Plain | null => bind && { elementId: bind.id, focus: 0, gap: 4, fixedPoint: [bind.fx, bind.fy] }

function strung(thing: Thing, points: readonly number[]): Json {
  return Array.from({ length: points.length / 2 }, (_, at) => [points[at * 2] ?? 0, points[at * 2 + 1] ?? 0])
}

function line(thing: Thing, base: Plain): Plain {
  const isArrow = thing.head !== 'none' || thing.tail !== 'none' || thing.start !== null || thing.end !== null
  const head = (one: Thing['head']): string | null => (one === 'none' ? null : one)
  const held = { ...(thing.start ? { start: [thing.start.fx, thing.start.fy] } : {}), ...(thing.end ? { end: [thing.end.fx, thing.end.fy] } : {}), ...(thing.route === 'straight' ? {} : { route: thing.route }) }
  const joint: Plain = isArrow ? { startBinding: bindText(thing.start), endBinding: bindText(thing.end), elbowed: false } : { startBinding: null, endBinding: null }
  return { ...base, type: isArrow ? 'arrow' : 'line', points: strung(thing, thing.points), lastCommittedPoint: null, startArrowhead: head(thing.tail), endArrowhead: head(thing.head), roundness: thing.route === 'curved' ? { type: 2 } : null, ...joint, ...custom(thing, held) }
}

function kept(thing: Thing): Plain {
  if (thing.text !== '') return {}
  const usual = thing.kind === 'note' ? 0 : PLAIN.size
  return { ...(thing.ink === PLAIN.ink ? {} : { ink: thing.ink }), ...(thing.size === usual ? {} : { size: thing.size }), ...(thing.align === 'center' ? {} : { align: thing.align }) }
}

function shape(thing: Thing, base: Plain): Plain {
  const type = TYPES[thing.form]
  if (type) return { ...base, type, roundness: thing.form === 'round' ? { type: 3 } : null, ...custom(thing, kept(thing)) }
  const corners = outline({ ...thing, x: 0, y: 0 })
  const points = [...corners, ...corners.slice(0, 1)].flatMap(({ x, y }) => [round(x), round(y)])
  return { ...base, type: 'line', points: strung(thing, points), polygon: true, startBinding: null, endBinding: null, lastCommittedPoint: null, startArrowhead: null, endArrowhead: null, ...custom(thing, { form: thing.form, ...kept(thing) }) }
}

function element(thing: Thing, bound: readonly Plain[], measure: Measure): Plain[] {
  if (thing.kind === 'other') return [{ ...thing.more, ...moved(thing), index: thing.z }]
  const [own, ...labels] = drawn(thing, bound, measure)
  return own ? [restored(own, thing.more.was), ...labels] : []
}

function drawn(thing: Thing, bound: readonly Plain[], measure: Measure): Plain[] {
  const hasLabel = thing.text !== '' && (thing.kind === 'note' || thing.kind === 'shape')
  const isBox = thing.kind === 'note' || TYPES[thing.form] !== undefined
  const held = isPlain(thing.more.label) && typeof thing.more.label.id === 'string' ? thing.more.label.id : `${thing.id}-t`
  const base = common(thing, hasLabel && isBox ? [{ type: 'text', id: held }, ...bound] : bound)
  if (thing.kind === 'line') return [line(thing, base)]
  if (thing.kind === 'pen') return [{ simulatePressure: true, pressures: [], ...base, type: 'freedraw', strokeWidth: thing.width / PEN, points: strung(thing, thing.points), lastCommittedPoint: null, ...custom(thing, thing.marker ? { marker: true } : {}) }]
  if (thing.kind === 'picture') return [{ status: 'saved', scale: [1, 1], crop: null, ...base, type: 'image', fileId: thing.picture, ...custom(thing, {}) }]
  if (thing.kind === 'frame') return [{ ...base, type: 'frame', name: thing.text === '' ? null : thing.text, ...custom(thing, {}) }]
  if (thing.kind === 'text') return [{ fontFamily: 2, ...base, ...texted(thing, measure), type: 'text', strokeColor: thing.ink, width: thing.w, height: thing.h, verticalAlign: 'top', containerId: null, autoResize: !thing.fixed, ...custom(thing, {}) }]
  const own = thing.kind === 'note' ? { ...base, type: 'rectangle', ...custom(thing, { kind: 'note', ...kept(thing) }) } : shape(thing, base)
  return hasLabel ? [own, label(thing, isBox ? 'box' : 'line', measure)] : [own]
}

const moved = (thing: Thing): Plain => ({ x: thing.x, y: thing.y, width: thing.w, height: thing.h, angle: thing.angle, groupIds: thing.groups, frameId: thing.frame, locked: thing.locked })

export function elements(things: readonly Thing[], measure: Measure): Plain[] {
  const bound = new Map<string, Plain[]>()
  for (const thing of things) {
    for (const bind of [thing.start, thing.end]) if (bind) bound.set(bind.id, [...(bound.get(bind.id) ?? []), { type: 'arrow', id: thing.id }])
  }
  return [...things].sort(byPlace).flatMap((thing) => element(thing, bound.get(thing.id) ?? [], measure))
}

export type Written = { readonly start: string; readonly end: string }

export function written(things: readonly Thing[], meta: Plain, pictures: ReadonlyMap<string, string>, measure: Measure): Written {
  const files = [...new Set(things.flatMap(({ picture }) => picture ?? []))].flatMap((id) => {
    const dataURL = pictures.get(id)
    return dataURL ? [`${JSON.stringify(id)}:${JSON.stringify({ id, mimeType: dataURL.slice(5, dataURL.indexOf(';')), dataURL, created: 1 })}`] : []
  })
  const { paper = '#ffffff', app, ground, ...board } = meta
  const [original, shown] = Array.isArray(ground) ? ground : []
  const state = { ...(isPlain(app) ? app : {}), viewBackgroundColor: original !== undefined && shown === paper ? original : paper }
  const start = `{"type":"excalidraw","version":2,"source":${JSON.stringify(EXTENSION)},"files":{${files.join(',')}},`
  return { start, end: `"appState":${JSON.stringify({ gridSize: null, ...state })},"board":${JSON.stringify(board)},"elements":[${elements(things, measure).map((one) => JSON.stringify(one)).join(',\n')}]}` }
}
