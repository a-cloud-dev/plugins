import type { LiveMember } from '@a-cloud/ui/surface'
import { StateEffect, StateField, type EditorState, type Range } from '@codemirror/state'
import { Decoration, EditorView, WidgetType, type DecorationSet } from '@codemirror/view'
import { isRecord, text } from '../core/fields.ts'

export type Other = { seat: string; person: string; name: string; colour: string; file: string; from: number; to: number }

const COLOURS = ['blue', 'pink', 'teal', 'orange', 'violet', 'green', 'indigo', 'red']

export function colourOf(person: string): string {
  let sum = 0
  for (const sign of person) sum = (sum * 31 + (sign.codePointAt(0) ?? 0)) % 9973
  return `var(--signal-${COLOURS[sum % COLOURS.length]})`
}

function stateOf(words: string | null): Record<string, unknown> {
  try {
    const held: unknown = JSON.parse(words ?? 'null')
    return isRecord(held) ? held : {}
  } catch {
    return {}
  }
}

export function othersIn(members: readonly LiveMember[]): Other[] {
  return members.map(({ person, name, state }) => {
    const { file, seat, from, to } = stateOf(state)
    const start = typeof from === 'number' ? Math.max(0, from) : 0
    return { seat: text(seat), person, name, colour: colourOf(person), file: text(file), from: start, to: typeof to === 'number' ? Math.max(start, to) : start }
  })
}

export const setOthers = StateEffect.define<readonly Other[]>()

class Cursor extends WidgetType {
  private readonly name: string
  private readonly colour: string
  private readonly at: number

  constructor({ name, colour, to }: Other) {
    super()
    this.name = name
    this.colour = colour
    this.at = to
  }

  override eq(other: Cursor): boolean {
    return other.name === this.name && other.colour === this.colour && other.at === this.at
  }

  toDOM(): HTMLElement {
    const line = document.createElement('span')
    line.className = 'other'
    line.style.setProperty('--other', this.colour)
    const name = document.createElement('span')
    name.className = 'other-name'
    name.textContent = this.name
    line.append(name)
    return line
  }

  override ignoreEvent(): boolean {
    return true
  }
}

const places = StateField.define<readonly Other[]>({
  create: () => [],
  update(before, { changes, effects, docChanged, newDoc }) {
    const moved = docChanged ? before.map((one) => ({ ...one, from: changes.mapPos(one.from, 1), to: changes.mapPos(one.to, 1) })) : before
    const given = effects.findLast((effect) => effect.is(setOthers))
    if (!given?.is(setOthers)) return moved
    return given.value.map((one) => ({ ...one, from: Math.min(one.from, newDoc.length), to: Math.min(one.to, newDoc.length) }))
  },
})

function drawn(state: EditorState): DecorationSet {
  const ranges = state.field(places).flatMap((one): Range<Decoration>[] => [
    ...(one.to > one.from ? [Decoration.mark({ class: 'other-choice', attributes: { style: `--other: ${one.colour}` } }).range(one.from, one.to)] : []),
    Decoration.widget({ widget: new Cursor(one), side: 1 }).range(one.to),
  ])
  return Decoration.set(ranges, true)
}

export const others = [places, EditorView.decorations.compute([places], drawn)]
