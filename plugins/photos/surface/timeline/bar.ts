import type { Dates } from './dates.ts'
import type { Layout } from './layout.ts'
import { marksOf, monthAt, monthsOf, type Month } from './months.ts'
import { make, type Words } from './types.ts'

const LEAST_SPACE = 22
const KEYS: Readonly<Record<string, number>> = { ArrowDown: 1, ArrowUp: -1, PageDown: 12, PageUp: -12 }

export type Bar = { lay: (layout: Layout) => void; follow: () => void }

type Wiring = { root: HTMLElement; scroller: HTMLElement; dates: () => Dates; words: () => Words }

export function barOf({ root, scroller, dates, words }: Wiring): Bar {
  let months: readonly Month[] = []
  let height = 0
  let isHeld = false
  const thumb = make('div', 'thumb')
  const label = make('span', 'month')
  const years = make('div', 'years')
  thumb.append(label)
  root.append(years, thumb)
  root.tabIndex = 0
  root.setAttribute('role', 'slider')
  root.setAttribute('aria-orientation', 'vertical')
  root.setAttribute('aria-valuemin', '0')

  const room = () => root.clientHeight
  const longest = () => Math.max(1, height - scroller.clientHeight)

  const follow = () => {
    const at = monthAt(months, scroller.scrollTop + 1)
    const month = months[at]
    const text = month ? dates().month(month.year, month.month) : ''
    thumb.style.transform = `translateY(${Math.min(1, scroller.scrollTop / longest()) * room()}px)`
    label.textContent = text
    root.setAttribute('aria-valuenow', String(Math.max(0, at)))
    root.setAttribute('aria-valuetext', text)
  }

  const jump = (clientY: number) => {
    const part = Math.min(1, Math.max(0, (clientY - root.getBoundingClientRect().top) / room()))
    scroller.scrollTop = part * longest()
  }

  root.addEventListener('pointerdown', (event) => {
    isHeld = true
    root.classList.add('held')
    root.setPointerCapture(event.pointerId)
    jump(event.clientY)
  })
  root.addEventListener('pointermove', (event) => isHeld && jump(event.clientY))
  const leave = () => {
    isHeld = false
    root.classList.remove('held')
  }
  root.addEventListener('pointerup', leave)
  root.addEventListener('pointercancel', leave)
  root.addEventListener('keydown', (event) => {
    const by = KEYS[event.key]
    const now = monthAt(months, scroller.scrollTop + 1)
    const last = months.length - 1
    const next = event.key === 'Home' ? 0 : event.key === 'End' ? last : by === undefined ? undefined : Math.min(last, Math.max(0, now + by))
    const month = next === undefined ? undefined : months[next]
    if (!month) return
    event.preventDefault()
    scroller.scrollTop = month.top
  })

  return {
    follow,
    lay: (layout) => {
      months = monthsOf(layout)
      height = layout.height
      root.hidden = layout.height <= scroller.clientHeight * 1.5
      root.setAttribute('aria-label', words().months)
      root.setAttribute('aria-valuemax', String(Math.max(0, months.length - 1)))
      years.replaceChildren(
        ...marksOf(months, height, room(), LEAST_SPACE).map(({ year, at }) => {
          const mark = make('span', 'year', String(year))
          mark.style.transform = `translateY(${at}px)`
          return mark
        }),
      )
      follow()
    },
  }
}
