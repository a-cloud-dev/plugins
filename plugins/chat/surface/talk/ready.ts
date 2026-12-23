const FIELDS = ['.thread .composer .rich', '.main .composer .rich']

export function readyToType(): void {
  if (!matchMedia('(pointer:fine)').matches || !document.hasFocus()) return
  FIELDS.map((place) => document.querySelector<HTMLElement>(place)).find((field) => field !== null)?.focus()
}
