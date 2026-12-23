import type { KeyboardEvent, MouseEvent } from 'react'

const MATCH = '[data-match]'

type Step = { kind: 'match'; index: number } | { kind: 'field' } | { kind: 'pick' } | { kind: 'nothing' } | null

export function stepOf(key: string, at: number, count: number, hasQuery: boolean): Step {
  if (key === 'ArrowDown') return count === 0 ? null : { kind: 'match', index: Math.min(at + 1, count - 1) }
  if (key === 'ArrowUp' && at >= 0) return at === 0 ? { kind: 'field' } : { kind: 'match', index: at - 1 }
  if (key === 'Enter' && at < 0 && hasQuery) return { kind: count > 0 ? 'pick' : 'nothing' }
  return null
}

function onKeyDown(event: KeyboardEvent<HTMLElement>): void {
  if (event.nativeEvent.isComposing || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return
  const field = event.currentTarget.querySelector('input')
  const matches = [...event.currentTarget.querySelectorAll<HTMLElement>(MATCH)]
  const at = matches.findIndex((match) => match === event.target)
  if (!field || (at < 0 && event.target !== field)) return
  const step = stepOf(event.key, at, matches.length, field.value.trim() !== '')
  if (!step) return
  event.preventDefault()
  if (step.kind === 'match') matches[step.index]?.focus()
  if (step.kind === 'field') field.focus()
  if (step.kind === 'pick') matches[0]?.click()
}

function onClick(event: MouseEvent<HTMLElement>): void {
  if (event.target instanceof Element && event.target.closest(MATCH)) event.currentTarget.querySelector('input')?.focus()
}

export const matchKeys = { onKeyDown, onClick }

export const FIRST_MATCH = 'not-has-[:focus]:[&>li:first-child>button]:bg-accent [&_button]:focus-visible:bg-accent'
