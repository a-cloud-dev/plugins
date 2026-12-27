import './row.css'

export type RowWords = { back: string; on: string }

const SHARE_OF_A_PAGE = 0.8

const STEPS: Record<string, (at: number, last: number, across: number) => number> = {
  ArrowRight: (at) => at + 1,
  ArrowLeft: (at) => at - 1,
  ArrowDown: (at, _, across) => at + across,
  ArrowUp: (at, _, across) => at - across,
  Home: () => 0,
  End: (_, last) => last,
}

const calm = (): boolean => matchMedia('(prefers-reduced-motion: reduce)').matches

function arrows(row: HTMLElement) {
  const arrow = (way: 'back' | 'on') => {
    const button = document.createElement('button')
    button.type = 'button'
    button.className = `row-arrow ${way}`
    button.addEventListener('click', () => row.scrollBy({ left: (way === 'on' ? SHARE_OF_A_PAGE : -SHARE_OF_A_PAGE) * row.clientWidth, behavior: calm() ? 'auto' : 'smooth' }))
    return button
  }
  const [back, on] = [arrow('back'), arrow('on')]
  const reach = () => {
    const held = document.activeElement
    back.hidden = row.scrollLeft <= 1
    on.hidden = row.scrollLeft + row.clientWidth >= row.scrollWidth - 1
    if (held === back && back.hidden) on.focus()
    if (held === on && on.hidden) back.focus()
  }
  row.addEventListener('scroll', reach, { passive: true })
  row.after(back, on)
  const name = (words: RowWords) => {
    back.setAttribute('aria-label', words.back)
    on.setAttribute('aria-label', words.on)
  }
  return { reach, name }
}

const acrossOf = (tiles: readonly HTMLElement[]): number => tiles.filter(({ offsetTop }) => offsetTop === tiles[0]?.offsetTop).length

const mainOf = (tile: Element | undefined): HTMLElement | null => tile?.querySelector<HTMLElement>('button') ?? null

function walking(row: HTMLElement) {
  const stand = (at: number) => [...row.children].forEach((tile, one) => tile.querySelectorAll('button').forEach((button) => (button.tabIndex = one === at ? 0 : -1)))
  const holding = (target: EventTarget | null) => [...row.children].findIndex((tile) => tile.contains(target as Node))
  row.addEventListener('focusin', ({ target }) => stand(holding(target)))
  row.addEventListener('keydown', (event) => {
    const tiles = [...row.children] as HTMLElement[]
    const next = mainOf(tiles[STEPS[event.key]?.(holding(event.target), tiles.length - 1, acrossOf(tiles)) ?? -1])
    if (!next) return
    event.preventDefault()
    next.focus()
  })
  return { stand, holding }
}

export function rowOf(onHeight: (height: number) => void) {
  const row = document.createElement('ul')
  row.className = 'row'
  document.body.append(row)
  const pages = arrows(row)
  const walk = walking(row)
  const show = (tiles: readonly HTMLLIElement[], words: RowWords, isWhole = false) => {
    row.classList.toggle('whole', isWhole)
    pages.name(words)
    const held = walk.holding(document.activeElement)
    row.replaceChildren(...tiles)
    walk.stand(Math.max(0, Math.min(held, tiles.length - 1)))
    if (held >= 0) mainOf(row.children[Math.min(held, tiles.length - 1)])?.focus()
    pages.reach()
  }
  new ResizeObserver(() => {
    onHeight(Math.ceil(row.getBoundingClientRect().height))
    pages.reach()
  }).observe(row)
  return show
}
