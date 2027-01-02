import { useFormat, useT } from '@a-cloud/ui'
import type { Shelf } from '../generated.ts'
import type { By, Step } from './known.ts'
import { written } from './numbers.ts'
import { useOwn } from './own.ts'
import { CLASSES } from './said.ts'

const NAMES = { sender: 'sender', kind: 'kind', date: 'date', amount: 'amount', number: 'number', archive: 'archive.number', tags: 'tags', own: 'own.field', due: 'due' } as const

export function useSteps({ archive }: Pick<Shelf, 'archive'>) {
  const t = useT()
  const { fill, when } = useFormat()
  const { shown } = useOwn()
  const valueOf = ({ what, sort }: Step, text: string): string => {
    const sorted = (kind: Step['sort']) => shown({ id: 0, name: '', sort: kind ?? 'text', choices: [], is_column: false }, text)
    if (what === 'date' || what === 'due') return when(text, 'date')
    if (what === 'amount') return sorted('money')
    if (what === 'archive') return archive ? written(archive.prefix, Number(text)) : text
    if (what === 'own') return sort === 'choice' ? text : sorted(sort)
    const code = what === 'kind' ? CLASSES.find((one) => one === text) : undefined
    return code ? t(`class.${code}`) : text
  }
  const linesOf = (step: Step): string[] => {
    const { what } = step
    const isOn = step.now.length > 0
    if (what === 'sure') return [t(isOn ? 'story.sure' : 'story.open')]
    if (what === 'done') return [t(isOn ? 'story.done' : 'story.undone')]
    if (what === 'away') return [t(isOn ? 'story.away' : 'story.back')]
    if (what === 'tags') return [...step.now.map((tag) => fill('story.tag', { tag })), ...step.was.map((tag) => fill('story.untag', { tag }))]
    const name = step.name ?? t(NAMES[what])
    const [was, now] = [step.was, step.now].map((texts) => texts.map((text) => valueOf(step, text)).join(', '))
    if (!now) return [fill('story.emptied', { name, was: was ?? '' })]
    return [was ? fill('story.changed', { name, was, now }) : fill('story.set', { name, now })]
  }
  return { byOf: (by: By) => t(`by.${by}`), linesOf }
}
