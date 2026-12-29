import { EditorView, WidgetType } from '@codemirror/view'
import { into, kin, openFront, steppedBack, type Kin } from './around.ts'
import { Field } from './field.ts'
import { put, type Macros } from './formulas.ts'
import type { Chip } from './reading.ts'

function made(name: string, className: string, words = ''): HTMLElement {
  const dom = document.createElement(name)
  dom.className = className
  dom.textContent = words
  return dom
}

const pressed = (dom: HTMLElement, act: () => void): HTMLElement => {
  dom.addEventListener('mousedown', (event) => {
    event.preventDefault()
    act()
  })
  return dom
}

export class Sign extends WidgetType {
  constructor(
    private readonly shown: string,
    private readonly look = 'rich-sign',
  ) {
    super()
  }

  override eq(other: Sign): boolean {
    return other.shown === this.shown && other.look === this.look
  }

  override toDOM(): HTMLElement {
    return made('span', this.look, this.shown)
  }

  override ignoreEvent(): boolean {
    return false
  }
}

export class Formula extends WidgetType {
  constructor(
    private readonly body: string,
    private readonly isBlock: boolean,
    private readonly macros: Macros,
  ) {
    super()
  }

  override eq(other: Formula): boolean {
    return other.body === this.body && other.isBlock === this.isBlock && other.macros === this.macros
  }

  override get estimatedHeight(): number {
    return this.isBlock ? 56 : -1
  }

  override toDOM(view: EditorView): HTMLElement {
    const dom = made(this.isBlock ? 'div' : 'span', this.isBlock ? 'rich-formula rich-formula-own' : 'rich-formula')
    if (!put(dom, this.body, this.isBlock, this.macros)) {
      dom.classList.add('rich-unread')
      dom.textContent = this.body.trim() || '…'
    }
    return pressed(dom, () => into(view, dom, 2))
  }
}

export class Tag extends WidgetType {
  constructor(
    private readonly of: Chip | 'frame' | 'aside',
    private readonly words: string,
    private readonly target = '',
  ) {
    super()
  }

  override eq(other: Tag): boolean {
    return other.of === this.of && other.words === this.words && other.target === this.target
  }

  override toDOM(view: EditorView): HTMLElement {
    const dom = made('span', `rich-tag rich-tag-${this.of}`, this.words)
    const around = view.state.facet(kin)
    if (this.of === 'input' && around) return pressed(dom, () => around.open(this.target))
    return pressed(dom, () => into(view, dom, 1))
  }
}

export class Picture extends WidgetType {
  constructor(private readonly path: string) {
    super()
  }

  override eq(other: Picture): boolean {
    return other.path === this.path
  }

  override get estimatedHeight(): number {
    return 160
  }

  override toDOM(view: EditorView): HTMLElement {
    const dom = made('span', 'rich-picture')
    const name = made('span', 'rich-tag', this.path)
    dom.append(name)
    void view.state.facet(kin)?.picture(this.path).then((found) => {
      if (!found || !dom.isConnected) return
      const image = document.createElement('img')
      image.alt = this.path
      image.src = found.address
      image.addEventListener('load', () => (dom.replaceChildren(image), view.requestMeasure()))
    })
    return pressed(dom, () => into(view, dom, 1))
  }
}

export type Front = { part: 'title' | 'author' | 'date'; from: number; to: number; words: string }

const cards = new WeakMap<HTMLElement, { count: number; now: readonly Front[]; fields: Map<Front['part'], Field> }>()

const NAMES = { title: ['Title', 'Titel'], author: ['Author', 'Autor'], date: ['Date', 'Datum'] } as const

export class FrontCard extends WidgetType {
  constructor(
    private readonly fields: readonly Front[],
    private readonly count: number,
  ) {
    super()
  }

  override eq(other: FrontCard): boolean {
    return other.count === this.count && JSON.stringify(other.fields) === JSON.stringify(this.fields)
  }

  override get estimatedHeight(): number {
    return 40 + this.fields.length * 36
  }

  private field(view: EditorView, dom: HTMLElement, around: Kin, { part }: Front): HTMLElement {
    const row = made('label', 'rich-front-field')
    const field = new Field((insert) => {
      const now = cards.get(dom)?.now.find((one) => one.part === part)
      if (now) view.dispatch({ changes: { from: now.from, to: now.to, insert: part === 'author' ? insert.split(/\s*;\s*/).join(' \\and ') : insert } })
    })
    field.input.className = 'ac-field'
    field.input.addEventListener('keydown', (event) => steppedBack(view, event))
    field.input.readOnly = !around.mayWrite
    cards.get(dom)?.fields.set(part, field)
    row.append(made('span', '', around.say(NAMES[part])), field.input)
    return row
  }

  private show(dom: HTMLElement): void {
    const card = cards.get(dom)
    if (!card) return
    card.now = this.fields
    for (const { part, words } of this.fields) card.fields.get(part)?.show(part === 'author' ? words.split(/\s*\\and\s*/).join('; ') : words)
  }

  override updateDOM(dom: HTMLElement): boolean {
    const card = cards.get(dom)
    if (card?.count !== this.count || card.now.map(({ part }) => part).join() !== this.fields.map(({ part }) => part).join()) return false
    this.show(dom)
    return true
  }

  override toDOM(view: EditorView): HTMLElement {
    const around = view.state.facet(kin)
    const dom = made('div', 'rich-front')
    if (!around) return dom
    cards.set(dom, { count: this.count, now: this.fields, fields: new Map() })
    dom.append(...this.fields.map((one) => this.field(view, dom, around, one)))
    this.show(dom)
    const more = made('button', 'ac-button ac-quiet', around.say([`Settings of the document, ${this.count} lines`, `Einstellungen des Dokuments, ${this.count} Zeilen`]))
    more.setAttribute('type', 'button')
    more.addEventListener('click', () => (view.dispatch({ selection: { anchor: 0 }, effects: openFront.of(true), scrollIntoView: true }), view.focus()))
    dom.append(more)
    return dom
  }

  override ignoreEvent(): boolean {
    return true
  }
}
