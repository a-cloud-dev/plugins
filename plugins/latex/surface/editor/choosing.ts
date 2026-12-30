import { StateField, type EditorState, type Extension } from '@codemirror/state'
import { keymap, showTooltip, type Tooltip } from '@codemirror/view'
import { said, type Words } from '../core/words.ts'

export type Asked = 'comment' | 'change'
type Offer = { kind: Asked; words: Words }

const OFFERS: Offer[] = [
  { kind: 'comment', words: ['Comment', 'Kommentieren'] },
  { kind: 'change', words: ['Suggest a change', 'Änderung vorschlagen'] },
]

function tooltip(state: EditorState, locale: string, onAsk: (kind: Asked) => void): Tooltip | null {
  const { main } = state.selection
  if (main.empty) return null
  return {
    pos: main.head,
    above: main.head < main.anchor,
    create: () => {
      const dom = document.createElement('div')
      dom.className = 'offers'
      for (const { kind, words } of OFFERS) {
        const button = document.createElement('button')
        button.type = 'button'
        button.textContent = said(words, locale)
        button.addEventListener('mousedown', (event) => event.preventDefault())
        button.addEventListener('click', () => onAsk(kind))
        dom.append(button)
      }
      return { dom }
    },
  }
}

export function remarking(locale: string, onAsk: (kind: Asked) => void): Extension {
  const ask = (kind: Asked) => ({ state }: { state: EditorState }) => !state.selection.main.empty && (onAsk(kind), true)
  const field = StateField.define<Tooltip | null>({
    create: (state) => tooltip(state, locale, onAsk),
    update: (before, { selection, docChanged, state }) => (selection || docChanged ? tooltip(state, locale, onAsk) : before),
    provide: (held) => showTooltip.from(held),
  })
  return [field, keymap.of([{ key: 'Mod-Alt-m', run: ask('comment') }, { key: 'Mod-Alt-s', run: ask('change') }])]
}
