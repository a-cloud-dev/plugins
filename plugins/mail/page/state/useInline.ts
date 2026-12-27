import { useEffect, useRef } from '@a-cloud/ui'
import type { Frame } from '../shared/types.ts'
import type { Compose } from './useCompose.ts'
import { begun, type Windows } from './windows.ts'

type Uses = { frame: Frame; compose: Compose; windows: Windows; isBeside: boolean; open: string; refresh: () => Promise<void> }

export function useInline({ frame, compose, windows, isBeside, open, refresh }: Uses): () => void {
  const { writing, leave } = compose
  const isWriting = writing !== null
  const seen = useRef(windows.stirred)

  const toWindow = async () => {
    const { talk = '' } = writing?.below ?? {}
    const isLeft = talk !== '' && talk !== open
    const start = await leave()
    if (start && (start.isChanged || start.writing.draft !== '' || !isLeft)) windows.open(frame, start)
  }
  const last = useRef(compose)
  last.current = compose
  useEffect(
    () => () => {
      const { writing: typed, state } = last.current
      if (typed && state !== 'clean') windows.open(frame, { ...begun(typed), isChanged: state !== 'saved' })
    },
    [],
  )
  useEffect(() => {
    if (isWriting && !isBeside) void toWindow()
  }, [isWriting, isBeside])
  useEffect(() => {
    windows.setInline(isBeside)
    return () => windows.setInline(false)
  }, [isBeside])
  useEffect(() => {
    if (seen.current === windows.stirred) return
    seen.current = windows.stirred
    void refresh()
  }, [windows.stirred])
  return () => void toWindow()
}
