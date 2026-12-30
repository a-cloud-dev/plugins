import type { Board } from './kinds.ts'
import { preorder } from '../../page/shared/chart.ts'

type Doing = { focus: (id: number) => void; toggle: (id: number) => void; press: (id: number) => void; openBeside: (id: number) => void; send: (type: string, id: number) => void; zoom: (by: number) => void; fit: () => void }

export function listenKeys(view: HTMLElement, board: Board, doing: Doing): void {
  const shown = () => preorder(board.tops, (seat) => board.open.has(seat.id))
  const walk = (key: string, id: number): boolean => {
    const all = shown()
    const index = all.findIndex((seat) => seat.id === id)
    const seat = all[index]
    if (!seat) return false
    const isOpen = seat.team.length > 0 && board.open.has(id)
    const steps: Record<string, () => number | undefined> = {
      ArrowDown: () => all[index + 1]?.id,
      ArrowUp: () => all[index - 1]?.id,
      Home: () => all[0]?.id,
      End: () => all.at(-1)?.id,
      ArrowRight: () => (isOpen ? all[index + 1]?.id : undefined),
      ArrowLeft: () => (isOpen ? undefined : seat.lead?.id),
    }
    const step = steps[key]
    if (!step) return false
    if ((key === 'ArrowRight' && !isOpen && seat.team.length > 0) || (key === 'ArrowLeft' && isOpen)) doing.toggle(id)
    const next = step()
    if (next !== undefined) doing.focus(next)
    return true
  }
  const act = (key: string, id: number): boolean => {
    if (key === 'Enter' || key === ' ') doing.press(id)
    else if (key === '*') doing.openBeside(id)
    else if (key === 'm') doing.send('moveTo', id)
    else if (key === 'n') doing.send('add', id)
    else if (key === 'e') doing.send('edit', id)
    else return false
    return true
  }
  const look = (key: string): boolean => {
    if (key === '+' || key === '=') doing.zoom(1.25)
    else if (key === '-') doing.zoom(0.8)
    else if (key === '0') doing.fit()
    else return false
    return true
  }
  view.addEventListener('keydown', (event) => {
    if (event.altKey || event.ctrlKey || event.metaKey) return
    const id = board.focus
    if ((id !== null && (walk(event.key, id) || act(event.key, id))) || look(event.key)) event.preventDefault()
  })
}
