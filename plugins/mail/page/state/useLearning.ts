import { useCall, useEffect } from '@a-cloud/ui'
import { post } from '../generated.ts'

const FIRST = 2500
const PAUSE = 700
const MOST = 2000

export function useLearning(start: string): void {
  const call = useCall()
  useEffect(() => {
    let stopped = false
    let steps = 0
    let timer: ReturnType<typeof setTimeout>
    const step = async () => {
      const { data } = await call('post', post('/index'), {})
      const complete = (data as { complete?: boolean } | undefined)?.complete ?? true
      steps += 1
      if (!stopped && !complete && steps < MOST) timer = setTimeout(() => void step(), PAUSE)
    }
    timer = setTimeout(() => void step(), FIRST)
    return () => {
      stopped = true
      clearTimeout(timer)
    }
  }, [start])
}
