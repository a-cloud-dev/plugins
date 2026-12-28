import { useShared } from '@a-cloud/ui'
import type { Frame, Sent } from '../shared/types.ts'
import type { Writing } from './writing.ts'

export type Size = 'small' | 'normal' | 'large'
export type Begun = { writing: Writing; files: string[]; drive: string[]; isChanged: boolean }
export type Item = Begun & { id: number; frame: Frame; draft: string; line: string; size: Size }
export type Gone = { answer: Sent; frame: Frame } | null

export type Thrown = { start: Begun; frame: Frame } | null

export const begun = (writing: Writing): Begun => ({ writing, files: [], drive: [], isChanged: false })

export function useWindows() {
  const [items, setItems] = useShared<Item[]>('windows', [])
  const [last, setLast] = useShared('windows.last', 0)
  const [inline, setInline] = useShared('windows.inline', false)
  const [stirred, setStirred] = useShared('windows.stirred', 0)
  const [here, setHere] = useShared('windows.here', '/')
  const [gone, setGone] = useShared<Gone>('windows.gone', null)
  const [thrown, setThrown] = useShared<Thrown>('windows.thrown', null)

  const change = (id: number, changes: Partial<Item>) => setItems((held) => held.map((one) => (one.id === id ? { ...one, ...changes } : one)))
  const open = (frame: Frame, start: Begun) => {
    let id = 0
    setLast((before) => (id = before + 1))
    setItems((held) => [...held, { ...start, id, frame, draft: start.writing.draft, line: start.writing.line, size: 'normal' }])
  }
  const show = (draft: string): boolean => {
    let isOpen = false
    setItems((held) => held.map((one) => (one.draft === draft ? ((isOpen = true), { ...one, size: one.size === 'small' ? 'normal' : one.size }) : one)))
    return isOpen
  }
  const count = items.filter((one) => one.size !== 'small').length + (inline ? 1 : 0)
  return {
    items,
    last,
    stirred,
    gone,
    thrown,
    here,
    isWriting: count > 0,
    isAlone: count === 1,
    setInline,
    setHere,
    open,
    show,
    change,
    close: (id: number) => setItems((held) => held.filter((one) => one.id !== id)),
    forget: (drafts: string[]) => setItems((held) => held.filter((one) => !drafts.includes(one.draft))),
    stir: () => setStirred((count) => count + 1),
    sent: setGone,
    threw: setThrown,
  }
}

export type Windows = ReturnType<typeof useWindows>
