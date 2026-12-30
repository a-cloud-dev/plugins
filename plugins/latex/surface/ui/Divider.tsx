import type { KeyboardEvent, PointerEvent } from 'react'
import { useState } from 'react'
import { useWords, type Words } from '../core/words.ts'

type Props = { name: `--${string}`; words: Words; start: number; least: number; isBehind?: boolean }

const STEP = 24

export function Divider({ name, words, start, least, isBehind = false }: Props) {
  const say = useWords()
  const [width, setWidth] = useState(start)
  const set = (element: HTMLElement, wanted: number) => {
    const desk = element.parentElement
    if (!desk) return
    const next = Math.round(Math.max(least, Math.min(wanted, desk.clientWidth * 0.7)))
    desk.style.setProperty(name, `${next}px`)
    setWidth(next)
  }
  const beside = (element: HTMLElement): number => {
    const neighbour = isBehind ? element.nextElementSibling : element.previousElementSibling
    return neighbour?.getBoundingClientRect().width ?? width
  }
  const drag = (event: PointerEvent<HTMLElement>) => {
    const element = event.currentTarget
    if (!element.hasPointerCapture(event.pointerId) || !element.parentElement) return
    const box = element.parentElement.getBoundingClientRect()
    set(element, isBehind ? box.right - event.clientX : event.clientX - box.left)
  }
  const step = (event: KeyboardEvent<HTMLElement>) => {
    const way = { ArrowLeft: -1, ArrowRight: 1 }[event.key]
    if (way === undefined) return
    event.preventDefault()
    set(event.currentTarget, beside(event.currentTarget) + way * STEP * (isBehind ? -1 : 1))
  }
  return <div className="divider" data-of={name} role="separator" aria-orientation="vertical" aria-label={say(words)} aria-valuenow={width} tabIndex={0} onPointerDown={(event) => event.currentTarget.setPointerCapture(event.pointerId)} onPointerMove={drag} onKeyDown={step} />
}
