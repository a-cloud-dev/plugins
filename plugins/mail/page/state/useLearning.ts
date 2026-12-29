import { useCall, useEffect, useRef, useState } from '@a-cloud/ui'
import { post } from '../generated.ts'
import { boxed } from '../shared/paths.ts'

const FIRST = 2500
const PAUSE = 700
const MOST = 2000

export function useLearning(start: string, isSearch: boolean, onRead: () => void): boolean {
  const call = useCall()
  const [isReading, setReading] = useState(false)
  const read = useRef(onRead)
  read.current = onRead
  useEffect(() => {
    let stopped = false
    let steps = 0
    let wasReading = false
    let timer: ReturnType<typeof setTimeout>
    const step = async () => {
      const { data } = await call('post', boxed(post('/index')), {})
      if (stopped) return
      const complete = (data as { complete?: boolean } | undefined)?.complete ?? !wasReading
      steps += 1
      if (complete && wasReading) read.current()
      wasReading = !complete
      setReading(!complete)
      if (!complete && steps < MOST) timer = setTimeout(() => void step(), PAUSE)
    }
    timer = setTimeout(() => void step(), isSearch ? 0 : FIRST)
    return () => {
      stopped = true
      clearTimeout(timer)
    }
  }, [start])
  return isReading
}
