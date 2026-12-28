import type { SurfaceArea } from '@a-cloud/ui/surface'
import type { ListData, ListRow, MenuEntry, Tell } from './types.ts'

const fits = (entry: MenuEntry, row: ListRow): boolean => entry.for === '' || (entry.for === 'unread' && row.unread) || (entry.for === 'seen' && !row.unread) || (entry.for === 'news' && row.leave) || (entry.for === 'muted' && row.muted) || (entry.for === 'heard' && !row.muted)

export function hearMenu(list: HTMLElement, surface: SurfaceArea<ListData>, rowOf: (id: string) => ListRow | undefined, tell: Tell): void {
  const show = async (event: MouseEvent | KeyboardEvent) => {
    const line = event.target instanceof Element ? event.target.closest<HTMLElement>('.row') : null
    const row = rowOf(line?.dataset.id ?? '')
    if (!row || !line || surface.data.menu.length === 0) return
    event.preventDefault()
    event.stopPropagation()
    if (event instanceof PointerEvent && event.pointerType === 'touch') return
    const entries = surface.data.menu.filter((entry) => fits(entry, row))
    const shown = entries.map(({ id, label, icon, keys, danger, group }, at) => ({ id, label, icon, keys, danger, separator: at > 0 && group !== entries[at - 1]?.group }))
    line.classList.add('asked')
    const act = await surface.menu(shown, { at: event instanceof KeyboardEvent ? line : event, label: row.subject })
    line.classList.remove('asked')
    if (act) return tell('menu', { id: row.id, act })
    if (event instanceof KeyboardEvent) line.querySelector<HTMLElement>('.main')?.focus({ preventScroll: true })
  }
  list.addEventListener('contextmenu', (event) => void show(event))
  list.addEventListener('keydown', (event) => {
    if (event.key === 'ContextMenu' || (event.key === 'F10' && event.shiftKey)) void show(event)
  })
}
