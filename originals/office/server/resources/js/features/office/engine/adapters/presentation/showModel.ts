import type { DeckSlide } from './types'

export function stepSlide(slides: readonly DeckSlide[], from: number, step: 1 | -1): number {
  for (let at = from + step; at >= 0 && at < slides.length; at += step) if (!slides[at]?.hidden) return at
  return from
}

export function firstShown(slides: readonly DeckSlide[], from: number): number {
  return slides[from]?.hidden ? stepSlide(slides, from, 1) : from
}

export function showKey(key: string): 'next' | 'previous' | 'exit' | null {
  if (['ArrowRight', 'ArrowDown', 'PageDown', ' ', 'Enter'].includes(key)) return 'next'
  if (['ArrowLeft', 'ArrowUp', 'PageUp', 'Backspace'].includes(key)) return 'previous'
  return key === 'Escape' ? 'exit' : null
}
