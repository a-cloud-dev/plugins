import { vim } from '@replit/codemirror-vim'
import { Compartment, Prec, type Extension } from '@codemirror/state'
import { EditorView, ViewPlugin } from '@codemirror/view'
import { Store } from '../core/store.ts'

export const isVim = new Store(false)

const place = new Compartment()
const keysNow = (): Extension => (isVim.get() ? vim({ status: true }) : [])

const looking = ViewPlugin.define((view) => {
  const turn = () => view.dispatch({ effects: place.reconfigure(keysNow()) })
  const timer = setTimeout(turn)
  const forget = isVim.subscribe(turn)
  return { destroy: () => (clearTimeout(timer), forget()) }
})

const LEAVING_MS = 2000

const leaving = EditorView.domEventObservers({
  keydown(event, view) {
    if (isVim.get() && event.key === 'Escape' && !event.isComposing) view.setTabFocusMode(LEAVING_MS)
  },
})

export const vimKeys: Extension = [leaving, Prec.highest(place.of([])), looking]
