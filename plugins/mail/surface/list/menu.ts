import { made } from './parts.ts'
import type { ListData, ListRow, MenuEntry, Tell } from './types.ts'

const EDGE = 8
const BESIDE = 72

const fits = (entry: MenuEntry, row: ListRow): boolean => entry.for === '' || (entry.for === 'unread' && row.unread) || (entry.for === 'seen' && !row.unread) || (entry.for === 'muted' && row.muted) || (entry.for === 'heard' && !row.muted)

function drawMenu(row: ListRow, data: ListData, choose: (id: string) => void): HTMLElement {
  const menu = made('div', 'menu')
  menu.setAttribute('role', 'menu')
  menu.setAttribute('aria-label', row.subject)
  let group = data.menu[0]?.group
  for (const entry of data.menu.filter((one) => fits(one, row))) {
    if (entry.group !== group) menu.append(made('hr', ''))
    group = entry.group
    const button = made('button', '', entry.label)
    button.type = 'button'
    button.tabIndex = -1
    button.setAttribute('role', 'menuitem')
    button.addEventListener('click', () => choose(entry.id))
    menu.append(button)
  }
  return menu
}

function stepTo(menu: HTMLElement, key: string): void {
  const items = [...menu.querySelectorAll('button')]
  const at = items.findIndex((item) => item === document.activeElement)
  const wanted: Record<string, number> = { ArrowDown: at + 1, ArrowUp: at - 1, Home: 0, End: -1 }
  const next = wanted[key]
  if (next !== undefined) items.at(next % items.length)?.focus()
}

function place(menu: HTMLElement, x: number, y: number): void {
  const { offsetWidth, offsetHeight } = menu
  menu.style.left = `${Math.max(EDGE, Math.min(x, innerWidth - offsetWidth - EDGE))}px`
  menu.style.top = `${Math.max(EDGE, Math.min(y, innerHeight - offsetHeight - EDGE))}px`
}

export function hearMenu(list: HTMLElement, read: () => ListData, tell: Tell): void {
  let menu: HTMLElement | null = null
  let owner = ''
  const close = (back = false) => {
    const line = [...list.querySelectorAll<HTMLElement>('.row')].find((one) => one.dataset.id === owner)
    menu?.remove()
    menu = null
    line?.classList.remove('asked')
    if (back) line?.querySelector<HTMLElement>('.main')?.focus({ preventScroll: true })
  }
  const show = (row: ListRow, line: HTMLElement, x: number, y: number) => {
    close()
    owner = row.id
    line.classList.add('asked')
    menu = drawMenu(row, read(), (act) => {
      close(true)
      tell('menu', { id: row.id, act })
    })
    menu.addEventListener('keydown', (event) => {
      event.stopPropagation()
      if (event.key === 'Tab' || event.key.startsWith('Arrow') || event.key === 'Home' || event.key === 'End') event.preventDefault()
      if (event.key === 'Escape' || event.key === 'Tab') return close(true)
      if (menu) stepTo(menu, event.key)
    })
    document.body.append(menu)
    place(menu, x, y)
    menu.querySelector('button')?.focus()
  }
  const aimed = (event: Event) => {
    const line = event.target instanceof Element ? event.target.closest<HTMLElement>('.row') : null
    const row = read().rows.find((one) => one.id === line?.dataset.id)
    return row && line && read().menu.length > 0 ? { row, line } : null
  }
  list.addEventListener('keydown', (event) => {
    const at = event.key === 'ContextMenu' || (event.key === 'F10' && event.shiftKey) ? aimed(event) : null
    if (!at) return
    event.preventDefault()
    event.stopPropagation()
    const { left, bottom } = at.line.getBoundingClientRect()
    show(at.row, at.line, left + BESIDE, bottom)
  })
  list.addEventListener('contextmenu', (event) => {
    const at = aimed(event)
    if (!at) return
    const { row, line } = at
    event.preventDefault()
    if (event instanceof PointerEvent && event.pointerType === 'touch') return tell('choose', { id: row.id })
    show(row, line, event.clientX, event.clientY)
  })
  addEventListener('pointerdown', (event) => {
    if (menu && !(event.target instanceof Node && menu.contains(event.target))) close()
  })
  list.addEventListener('scroll', () => close(), { passive: true })
  addEventListener('blur', () => close())
  addEventListener('resize', () => close())
}
