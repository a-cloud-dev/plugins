import type { Leaf, Leaves } from './leaves.ts'
import type { Papers } from './papers.ts'
import { Tile } from './tile.ts'

export type GridWords = Record<'page' | 'page.of' | 'turned' | 'file' | 'file.first' | 'file.new' | 'join' | 'pages' | 'one', string>
type Given = { leaves: Leaves; papers: Papers; words: GridWords; names: ReadonlyMap<number, string>; isReplaced: boolean; onJoin: (at: number) => void }

export const filled = (text: string, values: Record<string, string | number>): string => text.replace(/\{(\w+)\}/g, (_, name: string) => String(values[name] ?? ''))

export class Grid {
  current = ''
  readonly #room: HTMLElement
  readonly #tiles = new Map<string, Tile>()
  readonly #seen: IntersectionObserver

  constructor(room: HTMLElement) {
    this.#room = room
    this.#seen = new IntersectionObserver((entries) => this.#look(entries), { root: room, rootMargin: '300px' })
    new ResizeObserver(() => this.#tiles.forEach((tile) => tile.lay())).observe(room)
  }

  #look(entries: IntersectionObserverEntry[]): void {
    for (const { target, isIntersecting } of entries) {
      if (target instanceof HTMLElement) this.#tiles.get(target.dataset['key'] ?? '')?.near(isIntersecting)
    }
  }

  #tile(leaf: Leaf, papers: Papers): Tile {
    const known = this.#tiles.get(leaf.key)
    if (known) return known
    const tile = new Tile(leaf, papers)
    this.#tiles.set(leaf.key, tile)
    this.#seen.observe(tile.element)
    return tile
  }

  #title({ words, names, isReplaced, onJoin }: Given, file: readonly Leaf[], at: number, first: number): HTMLElement {
    const head = document.createElement('header')
    const title = document.createElement('h2')
    const isFirst = at === 0 && isReplaced
    title.textContent = filled(words[isFirst ? 'file.first' : 'file.new'], { number: at + 1, name: names.get(first) ?? '' })
    const count = document.createElement('span')
    count.textContent = file.length === 1 ? words.one : filled(words.pages, { count: file.length })
    head.append(title, count)
    if (at > 0) {
      const join = document.createElement('button')
      join.type = 'button'
      join.className = 'ac-button ac-text ac-compact'
      join.textContent = words.join
      join.onclick = () => onJoin(at)
      head.append(join)
    }
    return head
  }

  show(given: Given, first: number): void {
    const { leaves, papers, words, names } = given
    const { files, flat, chosen } = leaves
    if (!flat.some(({ key }) => key === this.current)) this.current = flat[0]?.key ?? ''
    const hadFocus = document.activeElement instanceof HTMLElement && this.#room.contains(document.activeElement)
    const top = this.#room.scrollTop
    const left = new Set(flat.map(({ key }) => key))
    for (const [key, { element }] of this.#tiles) {
      if (left.has(key)) continue
      this.#seen.unobserve(element)
      this.#tiles.delete(key)
    }
    const sections = files.map((file, at) => {
      const section = document.createElement('section')
      section.setAttribute('aria-label', filled(words.file, { number: at + 1 }))
      const sheets = document.createElement('div')
      sheets.className = 'sheets'
      sheets.append(...file.map((leaf) => this.#tile(leaf, papers).element))
      section.append(...(files.length > 1 ? [this.#title(given, file, at, first)] : []), sheets)
      return section
    })
    this.#room.replaceChildren(...sections)
    files.forEach((file) =>
      file.forEach((leaf, at) => {
        const turned = leaf.turns === 0 ? '' : `, ${filled(words.turned, { degrees: leaf.turns * 90 })}`
        const from = filled(names.size > 1 ? words['page.of'] : words.page, { number: leaf.page + 1, name: names.get(leaf.source) ?? '' })
        this.#tiles.get(leaf.key)?.show(leaf, { name: `${from}${turned}`, number: `${at + 1}`, isChosen: chosen.has(leaf.key), isCurrent: leaf.key === this.current })
      }),
    )
    this.#room.scrollTop = top
    if (hadFocus) this.focus()
  }

  focus(): void {
    const tile = this.#tiles.get(this.current)
    if (tile) tile.element.focus({ preventScroll: false })
    else this.#room.focus()
  }

  lay(): void {
    this.#tiles.forEach((tile) => tile.lay())
  }

  beside(way: 'left' | 'right' | 'up' | 'down'): string {
    const tiles = [...this.#room.querySelectorAll<HTMLElement>('.tile')]
    const at = tiles.findIndex(({ dataset }) => dataset['key'] === this.current)
    const here = tiles[at]?.getBoundingClientRect()
    if (!here) return this.current
    if (way === 'left' || way === 'right') return tiles[at + (way === 'right' ? 1 : -1)]?.dataset['key'] ?? this.current
    const boxes = tiles.map((tile) => ({ key: tile.dataset['key'] ?? '', box: tile.getBoundingClientRect() }))
    const beyond = boxes.filter(({ box }) => (way === 'down' ? box.top > here.top + 1 : box.top < here.top - 1))
    const row = way === 'down' ? Math.min(...beyond.map(({ box }) => box.top)) : Math.max(...beyond.map(({ box }) => box.top))
    const near = beyond.filter(({ box }) => Math.abs(box.top - row) < 2).sort((one, other) => Math.abs(one.box.left - here.left) - Math.abs(other.box.left - here.left))
    return near[0]?.key ?? this.current
  }
}
