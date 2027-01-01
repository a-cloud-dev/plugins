import { Store } from '../core/store.ts'
import type { Area } from '../file/desk.ts'
import { isRecord, numberOf } from '../model/check.ts'
import { reading } from '../model/arrange.ts'
import type { Thing } from '../model/thing.ts'
import type { Editor } from './editor.ts'

export type Voting = { readonly id: number; readonly question: string; readonly each: number; readonly isOpen: boolean; readonly things: readonly string[]; readonly mine: ReadonlyMap<string, number>; readonly results: ReadonlyMap<string, number>; readonly people: number }
export type Clock = { readonly end: number; readonly left: number; readonly runs: boolean }
export type Held = { readonly voting: Voting | null; readonly clock: Clock | null }

const MOST = 400
const isIdea = ({ kind }: Thing): boolean => kind === 'note' || kind === 'picture'
const hasWords = ({ kind, text }: Thing): boolean => (kind === 'shape' || kind === 'text') && text !== ''

export function votable(all: readonly Thing[], chosen: readonly Thing[]): readonly string[] {
  const picked = chosen.filter((thing) => isIdea(thing) || hasWords(thing))
  const ideas = all.filter(isIdea)
  const things = picked.length > 0 ? picked : ideas.length > 0 ? ideas : all.filter(hasWords)
  return reading(things).map(({ id }) => id)
}

const countsOf = (raw: unknown): ReadonlyMap<string, number> => new Map(Array.isArray(raw) ? raw.slice(0, MOST).flatMap((one: unknown) => (isRecord(one) && typeof one.thing === 'string' ? [[one.thing, numberOf(one.count)] as const] : [])) : [])

export function votingOf(raw: unknown): Voting | null {
  if (!isRecord(raw)) return null
  const things = Array.isArray(raw.things) ? raw.things.filter((one: unknown) => typeof one === 'string').slice(0, MOST) : []
  return { id: numberOf(raw.id), question: String(raw.question ?? ''), each: numberOf(raw.each, 1), isOpen: typeof raw.ended !== 'string', things, mine: countsOf(raw.mine), results: countsOf(raw.results), people: numberOf(raw.people) }
}

export function clockOf(raw: unknown, now: number): Clock | null {
  if (!isRecord(raw)) return null
  const left = Math.max(0, numberOf(raw.left))
  return { left, end: now + left * 1000, runs: raw.runs === true }
}

export const leftOf = ({ end, left, runs }: Clock, now: number): number => (runs ? Math.max(0, Math.ceil((end - now) / 1000)) : left)

export const spent = ({ mine }: Voting): number => [...mine.values()].reduce((sum, count) => sum + count, 0)

export class Meeting {
  readonly store = new Store<Held>({ voting: null, clock: null })
  isSmall = false
  onMany: () => void = () => undefined

  constructor(private area: Area, private editor: Editor) {
    area.onMessage(({ type, data }) => {
      if (type === 'voting') this.store.set({ voting: votingOf(data) })
      if (type === 'clock') this.store.set({ clock: clockOf(data, Date.now()) })
      if (type === 'ask') this.ask(data)
    })
  }

  private ask(data: unknown): void {
    if (!isRecord(data)) return
    const things = votable(this.editor.board.all(), data.chosen === true ? this.editor.chosen : [])
    this.area.send('begin', { question: String(data.question ?? ''), each: numberOf(data.each, 3), things: things.slice(0, MOST) })
    if (things.length > MOST) this.onMany()
  }

  tapped(thing: string): boolean {
    const { voting } = this.store.get()
    if (!this.isSmall || !voting?.isOpen || !voting.things.includes(thing)) return false
    this.turn(thing)
    return true
  }

  turn(thing: string): void {
    const count = this.store.get().voting?.mine.get(thing) ?? 0
    this.give(thing, count > 0 ? -count : 1)
  }

  give(thing: string, by: number): void {
    const { voting } = this.store.get()
    if (!voting?.isOpen) return
    const count = (voting.mine.get(thing) ?? 0) + by
    if (count < 0 || spent(voting) + by > voting.each) return
    const mine = new Map(voting.mine)
    if (count === 0) mine.delete(thing)
    else mine.set(thing, count)
    this.store.set({ voting: { ...voting, mine } })
    this.area.send('vote', { id: voting.id, thing, count })
  }

  end(): void {
    this.area.send('end', this.store.get().voting?.id ?? null)
  }

  hide(): void {
    this.store.set({ voting: null })
    this.area.send('hide')
  }

  time(left: number, runs: boolean): void {
    this.area.send('time', { left, runs })
  }

  stop(): void {
    this.area.send('time', null)
  }
}
