import { useEffect, useRemember, useState } from '@a-cloud/ui'
import type { Frame } from '../shared/types.ts'
import type { Opener } from './useOpener.ts'
import type { Windows } from './windows.ts'

export function useReturn(frame: Frame, windows: Windows, inline: string, opener: Opener): boolean {
  const [left, leave] = useRemember('', 'windows.drafts')
  const [isBack] = useState(windows.last === 0 && left !== '')
  const drafts = [...windows.items.map((one) => one.draft), inline].filter((draft) => draft !== '').join(',')
  useEffect(() => {
    if (isBack) for (const draft of left.split(',')) void opener.comeBack(frame, draft)
  }, [])
  useEffect(() => {
    if (drafts !== left && (drafts !== '' || windows.last > 0 || !isBack)) leave(drafts)
  }, [drafts, windows.last])
  return isBack
}
