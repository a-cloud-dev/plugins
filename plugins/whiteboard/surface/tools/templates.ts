import type { Speak, Words } from '../core/words.ts'
import { CLEAR, freshId, type Thing } from '../model/thing.ts'
import { NOTE, SHADES, START, made } from './style.ts'

export const TEMPLATES = ['retro', 'plan', 'mind', 'flow', 'week', 'kanban'] as const
export type Template = (typeof TEMPLATES)[number]
export const isTemplate = (name: unknown): name is Template => TEMPLATES.some((one) => one === name)

type Part = Partial<Thing>
type Shade = 'gray' | 'amber' | 'red' | 'violet' | 'blue' | 'teal' | 'green'
type Column = { readonly words: Words; readonly shade: Shade; readonly notes: number }

const GAP = 24
const WIDE = 2 * NOTE + 3 * GAP
const HEAD = 72

const shadeOf = (id: Shade) => SHADES.find((one) => one.id === id) ?? SHADES[0]
const note = (shade: Shade, part: Part): Thing => made('note', { ...START.note, fill: shadeOf(shade)?.note ?? CLEAR }, { id: freshId(), w: NOTE, h: NOTE, ...part })
const shape = (shade: Shade | null, part: Part): Thing => made('shape', { ...START.shape, form: 'round', ...(shade ? { fill: shadeOf(shade)?.note, stroke: shadeOf(shade)?.ink } : {}) }, { id: freshId(), ...part })
const words = (text: string, part: Part): Thing => made('text', START.text, { id: freshId(), text, fixed: true, w: WIDE - 2 * GAP, h: 35, ...part })

function framed(text: string, w: number, h: number, inside: (frame: string) => readonly Thing[]): Thing[] {
  const frame = made('frame', START.frame, { id: freshId(), text, w, h })
  return [frame, ...inside(frame.id).map((thing) => ({ ...thing, frame: frame.id }))]
}

function columns(title: string, all: readonly Column[], say: Speak, high: number, across = 2): Thing[] {
  const wide = across * NOTE + (across + 1) * GAP
  return framed(title, all.length * (wide + GAP) + GAP, high + 2 * GAP, () =>
    all.flatMap(({ words: name, shade, notes }, at) => {
      const x = GAP + at * (wide + GAP)
      const back = shape(null, { x, y: GAP, w: wide, h: high, fill: '#d5d8df', opacity: 25, stroke: CLEAR, locked: true })
      const head = words(say(name), { x: x + GAP, y: GAP + 18, w: wide - 2 * GAP })
      return [back, head, ...Array.from({ length: notes }, (_, nth) => note(shade, { x: x + GAP + (nth % across) * (NOTE + GAP), y: GAP + HEAD + Math.floor(nth / across) * (NOTE + GAP) }))]
    }),
  )
}

function line(from: Thing, to: Thing, part: Part = {}): Thing {
  const [x, y] = [from.x + from.w / 2, from.y + from.h / 2]
  const [dx, dy] = [to.x + to.w / 2 - x, to.y + to.h / 2 - y]
  return made('line', START.line, { id: freshId(), x, y, w: Math.abs(dx), h: Math.abs(dy), points: [0, 0, dx, dy], start: { id: from.id, fx: 0.5, fy: 0.5 }, end: { id: to.id, fx: 0.5, fy: 0.5 }, ...part })
}

function mind(say: Speak): Thing[] {
  const middle = shape('violet', { form: 'oval', x: -130, y: -65, w: 260, h: 130, size: 28, text: say(['Our topic', 'Unser Thema']) })
  const places: readonly (readonly [number, number, Shade])[] = [
    [-520, -230, 'blue'],
    [-520, 150, 'teal'],
    [320, -230, 'amber'],
    [320, 150, 'red'],
  ]
  const ideas = places.map(([x, y, shade], at) => shape(shade, { x, y, w: 200, h: 80, text: say([`Idea ${at + 1}`, `Idee ${at + 1}`]) }))
  return [middle, ...ideas, ...ideas.map((idea) => line(middle, idea, { route: 'curved', head: 'none' }))]
}

function flow(say: Speak): Thing[] {
  const begin = shape('green', { form: 'oval', x: -100, y: 0, w: 200, h: 80, text: say(['Begin', 'Anfang']) })
  const step = shape('blue', { x: -100, y: 160, w: 200, h: 90, text: say(['First step', 'Erster Schritt']) })
  const ask = shape('amber', { form: 'diamond', x: -120, y: 330, w: 240, h: 150, text: say(['All right?', 'Alles gut?']) })
  const again = shape('blue', { x: 260, y: 360, w: 200, h: 90, text: say(['Change it', 'Ändern']) })
  const end = shape('red', { form: 'oval', x: -100, y: 570, w: 200, h: 80, text: say(['End', 'Ende']) })
  const says = (text: Words, x: number, y: number): Thing => words(say(text), { x, y, w: 60, size: 20, h: 25 })
  const back = line(again, step, { x: 360, y: 360, points: [0, 0, 0, -155, -260, -155], start: { id: again.id, fx: 0.5, fy: 0 }, end: { id: step.id, fx: 1, fy: 0.5 } })
  return [begin, step, ask, again, end, line(begin, step), line(step, ask), line(ask, again), line(ask, end), back, says(['No', 'Nein'], 165, 370), says(['Yes', 'Ja'], 16, 510)]
}

const BUILD: Readonly<Record<Template, (say: Speak) => Thing[]>> = {
  retro: (say) =>
    columns(say(NAMES.retro), [
      { words: ['What went well', 'Was gut war'], shade: 'green', notes: 2 },
      { words: ['What can be better', 'Was besser geht'], shade: 'red', notes: 2 },
      { words: ['What we do next', 'Was wir jetzt tun'], shade: 'blue', notes: 2 },
    ], say, 640),
  plan: (say) =>
    columns(say(NAMES.plan), [
      { words: ['Now', 'Jetzt'], shade: 'green', notes: 2 },
      { words: ['Next', 'Danach'], shade: 'amber', notes: 2 },
      { words: ['Later', 'Später'], shade: 'gray', notes: 2 },
      { words: ['Open questions', 'Offene Fragen'], shade: 'violet', notes: 1 },
    ], say, 480),
  mind,
  flow,
  week: (say) =>
    columns(say(NAMES.week), [['Monday', 'Montag'], ['Tuesday', 'Dienstag'], ['Wednesday', 'Mittwoch'], ['Thursday', 'Donnerstag'], ['Friday', 'Freitag'], ['Weekend', 'Wochenende']].map(([en = '', de = ''], at) => ({ words: [en, de], shade: at < 5 ? 'amber' : 'teal', notes: 1 })), say, 840, 1),
  kanban: (say) =>
    columns(say(NAMES.kanban), [
      { words: ['To do', 'Zu tun'], shade: 'amber', notes: 3 },
      { words: ['Doing', 'In Arbeit'], shade: 'blue', notes: 1 },
      { words: ['Done', 'Fertig'], shade: 'green', notes: 0 },
    ], say, 840),
}

export const NAMES: Readonly<Record<Template, Words>> = {
  retro: ['Looking back', 'Rückblick'],
  plan: ['Plan', 'Plan'],
  mind: ['Mind map', 'Mindmap'],
  flow: ['Flow', 'Ablauf'],
  week: ['Week', 'Woche'],
  kanban: ['Tasks', 'Aufgaben'],
}

export const built = (name: Template, say: Speak): Thing[] => BUILD[name](say)
