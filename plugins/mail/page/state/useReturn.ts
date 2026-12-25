import { useEffect, useRemember, useState } from '@a-cloud/ui'
import type { Frame } from '../shared/types.ts'
import type { Opener } from './useOpener.ts'
import type { Windows } from './windows.ts'

type Mark = { draft: string; line: string }

export function useReturn(frame: Frame, windows: Windows, inline: Mark, opener: Opener): boolean {
  const [left, leave] = useRemember('', 'windows.drafts')
  const [isBack] = useState(windows.last === 0 && left !== '')
  const drafts = [...windows.items, inline].filter((one) => one.draft !== '').map((one) => `${one.draft}.${one.line}`).join(',')
  useEffect(() => {
    if (isBack) for (const draft of left.split(',')) void opener.comeBack(frame, draft)
  }, [])
  useEffect(() => {
    if (drafts !== left && (drafts !== '' || windows.last > 0 || !isBack)) leave(drafts)
  }, [drafts, windows.last])
  return isBack
}
