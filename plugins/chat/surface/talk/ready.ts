import { beforeCaret, caretToEnd } from './editor.ts'

const FIELDS = ['.thread .composer .rich', '.main .composer .rich']

export function writeIn(field: HTMLElement | null | undefined): void {
  if (!field) return
  const before = beforeCaret(field)
  field.focus()
  if (field.isContentEditable && before === '') caretToEnd(field)
}

export function readyToType(): void {
  if (!matchMedia('(pointer:fine)').matches || !document.hasFocus()) return
  writeIn(FIELDS.map((place) => document.querySelector<HTMLElement>(place)).find((field) => field !== null))
}

export function keepFocus(event: Pick<Event, 'preventDefault'>): void {
  if (document.hasFocus()) event.preventDefault()
}
