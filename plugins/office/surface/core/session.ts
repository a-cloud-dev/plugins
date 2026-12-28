import type { Engine } from '../../../../kit/shared/surface/engine.ts'
import type { Wardrobe } from './fonts.ts'
import { Keymap, type Command } from './keys.ts'
import { Speller } from './speller.ts'
import { Store } from './store.ts'
import { speakerOf, type Words } from './words.ts'

export type Params = Record<string, unknown>
export type Order = readonly [id: string, params: Params]
export type Request = { open?: string; params?: Params } & Params
export type BaseView = { revision: number; edits?: number; undo: string | null; redo: string | null }
type BaseState<View extends BaseView = BaseView> = { view: View; disabled: ReadonlySet<string>; status: unknown; refused: string | null }

type Acted<View> = { value: unknown; requests?: readonly Request[]; view: View }

export type Near = { id: string; name: string; tone: string; place: unknown }

const REST_MS = 60

export abstract class Session<State extends BaseState = BaseState> {
  readonly store: Store<State>
  readonly near = new Store<{ others: readonly Near[]; toward: string | null }>({ others: [], toward: null })
  commands: ReadonlyMap<string, Command> = new Map()
  keys = new Keymap([])
  author = ''
  finish: () => Promise<unknown> = () => Promise.resolve()
  busy: () => boolean = () => false
  onHalf: (isHalf: boolean) => void = () => undefined
  isRead = false
  readonly speller: Speller
  readonly lock = new Store<{ word: string | null }>({ word: null })
  protected wardrobe: Wardrobe | null = null
  protected reads = false
  private listeners = new Set<() => void>()
  private last: Promise<unknown> = Promise.resolve()
  private resting: ReturnType<typeof setTimeout> | null = null

  constructor(
    readonly engine: Engine,
    private requested: (request: Request) => void,
    first: State,
  ) {
    this.store = new Store(first)
    this.speller = new Speller(engine)
  }

  async open(name: string, bytes: ArrayBuffer, password?: string, orders: readonly Order[] = []): Promise<void> {
    await this.engine.call('open', name, new Uint8Array(bytes), password)
    this.lock.set({ word: password ?? null })
    await this.greeted()
    await this.wardrobe?.fill()
    for (const [id, params] of orders) await this.engine.call('run', id, JSON.stringify(params))
    const list = await this.engine.call<Command[]>('commands')
    this.commands = new Map(list.map((command) => [command.id, command]))
    this.keys = new Keymap(list)
    this.show(await this.engine.call<State['view']>('view'))
    await this.rest()
  }

  onView(listener: (view: State['view']) => void): () => void {
    const told = () => listener(this.store.get().view)
    this.listeners.add(told)
    return () => void this.listeners.delete(told)
  }

  run(id: string, params: Params = {}): Promise<unknown> {
    return this.send(id, params)
  }

  async ask<T>(id: string, params: Params = {}): Promise<T | null> {
    try {
      return (await this.engine.call<Acted<State['view']>>('run', id, JSON.stringify(params))).value as T
    } catch {
      return null
    }
  }

  async tried(id: string, params: Params): Promise<string | null> {
    return (await this.attempt(id, params)).refused
  }

  async attempt<T>(id: string, params: Params): Promise<{ value: T | null; refused: string | null }> {
    this.set({ refused: null })
    const value = ((await this.run(id, params)) ?? null) as T | null
    const { refused } = this.store.get()
    this.set({ refused: null })
    return { value, refused }
  }

  async exact(id: string, params: Params = {}): Promise<unknown> {
    const { value, view } = await this.engine.call<Acted<State['view']>>('act', id, JSON.stringify(params))
    this.show(view)
    return value
  }

  async fresh(): Promise<void> {
    this.show(await this.engine.call<State['view']>('view'))
  }

  async reread(): Promise<void> {
    this.isRead = true
    await this.fresh().finally(() => (this.isRead = false))
  }

  protect(word: string | null): Promise<void> {
    return this.engine.call('lock', word ?? undefined)
  }

  sign(name: string): void {
    this.author = name
  }

  protected reason(text: string): Words {
    return [`That does not work here: ${text}`, 'Das geht an dieser Stelle nicht.']
  }

  protected async greeted(): Promise<void> {}

  protected async rest(): Promise<void> {
    const [off, status] = await Promise.all([this.engine.call<string[]>('disabled'), this.engine.call('status')])
    this.set({ disabled: new Set(off), status })
  }

  settled(): Promise<unknown> {
    return this.last
  }

  protected send(id: string, params: Params): Promise<unknown> {
    this.last = this.act(id, params)
    return this.last
  }

  private async act(id: string, params: Params): Promise<unknown> {
    try {
      const { value, requests, view } = await this.engine.call<Acted<State['view']>>('act', id, JSON.stringify(params))
      this.show(view)
      requests?.forEach(this.requested)
      return value
    } catch (cause) {
      this.set({ refused: speakerOf(document.documentElement.lang)(this.reason(cause instanceof Error ? cause.message : String(cause))) })
      return undefined
    }
  }

  protected show(view: State['view']): void {
    this.set({ view })
    for (const listener of this.listeners) listener()
    if (this.resting) clearTimeout(this.resting)
    this.resting = setTimeout(() => void this.rest().then(() => this.dressed()), REST_MS)
  }

  private async dressed(): Promise<void> {
    const dressed = await this.wardrobe?.fill()
    const taught = this.reads && (await this.speller.teach())
    if (dressed || taught) await this.fresh()
  }

  private set(part: Partial<BaseState>): void {
    this.store.set(part as Partial<State>)
  }
}
