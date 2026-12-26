import { useCall, useEffect, useRef, useState, useVisit } from '@a-cloud/ui'

export function useSteps(path: string, place: number, done: boolean) {
  const visit = useVisit()
  const call = useCall()
  const asked = useRef(-1)
  const [stopped, stop] = useState(false)
  const next = async () => {
    asked.current = place
    const { errors } = await call('post', path)
    if (Object.keys(errors).length > 0) return stop(true)
    await visit('get', path.replace(/\/next$/, ''), undefined, { background: true })
  }
  useEffect(() => {
    if (!done && !stopped && asked.current !== place) void next()
  }, [place, done, stopped])
  const again = () => {
    stop(false)
    void next()
  }
  return { stopped, again }
}
