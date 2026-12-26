const AREAS = ['.title', '.modes', '.side.left', '.quick', '.pages', '.search', '.side.right', '.edge', '.organise']
const FOCUSABLE = 'button:not(:disabled), input:not(:disabled), select:not(:disabled), textarea:not(:disabled)'

export function nextArea(way: 1 | -1): void {
  const areas = AREAS.flatMap((area) => [...document.querySelectorAll<HTMLElement>(area)]).filter((area) => area.offsetParent !== null || area.getClientRects().length > 0)
  const now = areas.findIndex((area) => area.contains(document.activeElement))
  const wanted = areas[(now + way + areas.length) % areas.length]
  if (wanted) (wanted.tabIndex >= 0 ? wanted : wanted.querySelector<HTMLElement>(FOCUSABLE))?.focus()
}
