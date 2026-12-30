import { vim } from '@replit/codemirror-vim'
import { Compartment, Prec, type Extension } from '@codemirror/state'
import { ViewPlugin } from '@codemirror/view'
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

export const vimKeys: Extension = [Prec.highest(place.of([])), looking]
