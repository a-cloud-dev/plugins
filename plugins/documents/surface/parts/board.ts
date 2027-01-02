import { type IconName, selectionBar, type SurfaceArea, type SurfaceBar, type SurfaceBarHandle } from '@a-cloud/ui/surface'
import { filled, Grid, type GridWords } from './grid.ts'
import { choosing, type Doing, dragging, keys } from './hands.ts'
import { Leaves } from './leaves.ts'
import { greyOf, isEmpty, isSeparator } from './marks.ts'
import { Papers } from './papers.ts'

type Word = keyof GridWords | Doing | 'whole' | 'loading' | 'unloaded' | 'looking' | 'none.empty' | 'none.marks' | 'found.empty' | 'found.marks' | 'nothing' | 'hint'
export type Way = 'empty' | 'marks'
export type Bind = { papers: { id: number; file: string; name: string }[]; isReplaced: boolean; words: Record<Word, string> }

const LOOKED_AT = 1600
const DOINGS: [Doing, IconName][] = [['left', 'undo'], ['right', 'redo'], ['back', 'arrow-left'], ['on', 'arrow-right'], ['cut', 'cut'], ['remove', 'trash']]

const made = (name: string, inside: HTMLElement = document.body): HTMLElement => {
  const element = document.createElement('div')
  element.className = name
  inside.append(element)
  return element
}

export class Board {
  readonly #surface: SurfaceArea<Bind>
  readonly #top = made('top')
  readonly #hint = made('hint', this.#top)
  readonly #choices = made('choices', this.#top)
  readonly #room = made('room')
  readonly #said = made('said')
  readonly #leaves = new Leaves()
  readonly #papers: Papers
  readonly #grid = new Grid(this.#room)
  readonly #tools: SurfaceBarHandle
  readonly #asked = new Set<number>()
  #isLooking = false

  constructor(surface: SurfaceArea<Bind>) {
    this.#surface = surface
    this.#papers = new Papers(surface.assets)
    this.#room.tabIndex = -1
    this.#room.setAttribute('role', 'group')
    this.#room.setAttribute('aria-label', this.#words.whole)
    this.#said.setAttribute('role', 'status')
    this.#hint.textContent = this.#words.hint
    this.#say('')
    this.#tools = selectionBar(surface, this.#choices, this.#bar())
    const given = { room: this.#room, leaves: this.#leaves, grid: this.#grid, act: (what: Doing) => this.act(what), undo: () => this.undo(), draw: () => this.show() }
    choosing(given)
    keys(given)
    dragging(given)
  }

  get #words(): Bind['words'] {
    return this.#surface.data.words
  }

  #say(text: string): void {
    this.#said.textContent = text
    this.#said.hidden = text === ''
  }

  #bar(): SurfaceBar {
    const { chosen, flat } = this.#leaves
    return {
      count: chosen.size,
      total: flat.length,
      actions: DOINGS.map(([id, look]) => ({ id, label: this.#words[id], icon: look, danger: id === 'remove' })),
      onPress: (id) => DOINGS.forEach(([one]) => (one === id ? this.act(one) : undefined)),
      onAll: () => this.#choose(flat.map(({ key }) => key)),
      onClear: () => this.#choose([]),
    }
  }

  #choose(chosen: string[]): void {
    this.#leaves.choose(chosen)
    this.show()
  }

  act(what: Doing): void {
    const [leaves, grid] = [this.#leaves, this.#grid]
    if (this.#isLooking || !grid.current) return
    const held = leaves.chosen.size > 0 ? leaves.chosen : new Set([grid.current])
    const at = leaves.flat.findIndex(({ key }) => held.has(key))
    const first = leaves.flat[at]?.key ?? ''
    if (what === 'left' || what === 'right') leaves.turn(held, what === 'left' ? -1 : 1)
    if (what === 'back' || what === 'on') leaves.move(held, what === 'back' ? -1 : 1)
    if (what === 'cut') leaves.cut(first)
    if (what === 'remove') {
      leaves.remove(held)
      grid.current = (leaves.flat[at] ?? leaves.flat.at(-1))?.key ?? ''
    }
    this.#say('')
    this.show()
  }

  undo(): void {
    if (this.#isLooking) return
    this.#leaves.undo()
    this.#say('')
    this.show()
  }

  each(): void {
    if (this.#isLooking) return
    this.#leaves.each()
    this.#say('')
    this.show()
  }

  larger(): void {
    this.#room.classList.toggle('large')
    this.#grid.lay()
  }

  focus(): void {
    this.#grid.focus()
  }

  show(): void {
    const { papers, isReplaced } = this.#surface.data
    const leaves = this.#leaves
    const names = new Map(papers.map(({ id, name }) => [id, name]))
    const onJoin = (at: number) => {
      leaves.join(at)
      this.show()
    }
    this.#grid.show({ leaves, papers: this.#papers, words: this.#words, names, isReplaced, onJoin }, papers[0]?.id ?? 0)
    this.#tools.update(this.#bar())
    this.#hint.hidden = leaves.chosen.size > 0
    const results = leaves.files.map((file) => file.map(({ source, page, turns }) => ({ source, page, turns })))
    this.#surface.send('plan', { results, isChanged: leaves.isChanged, dropped: leaves.dropped, canUndo: leaves.canUndo })
    if (leaves.canUndo && results.length === 0) this.#say(this.#words.nothing)
  }

  async open(): Promise<void> {
    const surface = this.#surface
    for (const { id, file } of surface.data.papers) {
      if (this.#asked.has(id) || !surface.files.includes(file)) continue
      this.#asked.add(id)
      this.#say(this.#words.loading)
      const bytes = await surface.read(file).catch(() => null)
      const sheets = bytes ? await this.#papers.add(id, bytes) : 'unloaded'
      this.#say(typeof sheets === 'string' ? this.#words.unloaded : '')
      if (typeof sheets === 'string') surface.send('refused', { id, why: sheets })
      else this.#leaves.add(id, sheets.length)
      this.show()
    }
  }

  async look(way: Way): Promise<void> {
    if (this.#isLooking) return
    this.#isLooking = true
    const found = new Set<string>()
    const { flat } = this.#leaves
    for (const [at, { key, source, page }] of flat.entries()) {
      this.#say(filled(this.#words.looking, { number: at + 1, all: flat.length }))
      const pixels = await this.#papers.pixels(source, page, LOOKED_AT)
      if (pixels && (way === 'empty' ? isEmpty : isSeparator)(greyOf(pixels))) found.add(key)
    }
    this.#isLooking = false
    this.#say(found.size === 0 ? this.#words[`none.${way}`] : filled(this.#words[`found.${way}`], { count: found.size }))
    if (found.size === 0) return
    this.#leaves.cutOut(found)
    this.show()
  }
}
