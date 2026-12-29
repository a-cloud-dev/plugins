import { useEffect, useRemember, useState } from '@a-cloud/ui'
import { boxOf } from '../shared/paths.ts'
import type { Frame } from '../shared/types.ts'
import type { Opener } from './useOpener.ts'
import type { Windows } from './windows.ts'

type Mark = { draft: string; line: string }

const markOf = ({ draft, line }: Mark, { person }: Frame) => `${draft}.${line}.${boxOf(person)}`

export function useReturn(frame: Frame, windows: Windows, inline: Mark, opener: Opener): boolean {
  const [left, leave] = useRemember('', 'windows.drafts')
  const [isBack] = useState(windows.last === 0 && left !== '')
  const drafts = [...windows.items, { ...inline, frame }].filter((one) => one.draft !== '').map((one) => markOf(one, one.frame)).join(',')
  useEffect(() => {
    if (isBack) for (const mark of left.split(',')) if ((mark.split('.')[2] ?? '') === boxOf(frame.person)) void opener.comeBack(frame, mark)
  }, [])
  useEffect(() => {
    if (drafts !== left && (drafts !== '' || windows.last > 0 || !isBack)) leave(drafts)
  }, [drafts, windows.last])
  return isBack
}
