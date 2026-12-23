import { useEffect, useState } from 'react'
import { tips } from './found.ts'

type Tip = { code: string; target: HTMLElement; left: number; top: number }

const TABS = '.ribbon nav .file, .ribbon [role=tab]'
const PANEL = '.ribbon .panel button:not(:disabled), .ribbon .panel input:not(:disabled), .ribbon .panel select:not(:disabled)'

function collect(selector: string): Tip[] {
  const targets = [...document.querySelectorAll<HTMLElement>(selector)].filter((target) => target.offsetWidth > 0)
  const codes = tips(targets.map((target) => target.getAttribute('aria-label') ?? (target.textContent || target.title)))
  return targets.map((target, index) => {
    const box = target.getBoundingClientRect()
    return { code: codes[index] ?? '', target, left: box.left + Math.min(box.width / 2, 16), top: box.bottom - 6 }
  })
}

function press({ target }: Tip, next: (shown: Tip[] | null) => void): void {
  const tab = target.getAttribute('role') === 'tab'
  if (target instanceof HTMLInputElement && target.type !== 'checkbox') target.focus()
  else target.click()
  if (tab) requestAnimationFrame(() => next(collect(PANEL)))
  else next(null)
}

export function KeyTips() {
  const [shown, setShown] = useState<Tip[] | null>(null)
  const [typed, setTyped] = useState('')
  useEffect(() => {
    let alone = false
    const next = (tips: Tip[] | null) => (setShown(tips), setTyped(''))
    const down = (event: KeyboardEvent) => {
      alone = event.key === 'Alt' && !event.repeat && !event.ctrlKey && !event.shiftKey
      if (event.key === 'Alt') return event.preventDefault()
      if (!shown) return
      event.preventDefault()
      event.stopImmediatePropagation()
      if (event.key === 'Escape') return next(null)
      const code = typed + event.key.toUpperCase()
      const hit = shown.find((tip) => tip.code === code)
      if (hit) return press(hit, next)
      if (shown.some((tip) => tip.code.startsWith(code))) setTyped(code)
      else if (event.key.length === 1) next(null)
    }
    const up = (event: KeyboardEvent) => {
      if (event.key !== 'Alt' || !alone) return
      event.preventDefault()
      next(shown ? null : collect(TABS))
    }
    const stop = () => ((alone = false), setShown(null))
    addEventListener('keydown', down, true)
    addEventListener('keyup', up, true)
    addEventListener('pointerdown', stop, true)
    return () => {
      removeEventListener('keydown', down, true)
      removeEventListener('keyup', up, true)
      removeEventListener('pointerdown', stop, true)
    }
  }, [shown, typed])
  return shown
    ?.filter((tip) => tip.code.startsWith(typed))
    .map((tip) => (
      <kbd key={tip.code} className="tip" style={{ left: tip.left, top: tip.top }}>
        {tip.code}
      </kbd>
    ))
}
