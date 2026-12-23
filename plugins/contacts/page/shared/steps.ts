import { useEffect, useRef, useState, useVisit } from '@a-cloud/ui'

export function useSteps(path: string, place: number, done: boolean) {
  const visit = useVisit()
  const asked = useRef(-1)
  const [stopped, stop] = useState(false)
  const next = async () => {
    asked.current = place
    const errors = await visit('post', path, undefined, { background: true })
    if (Object.keys(errors).length > 0) stop(true)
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
