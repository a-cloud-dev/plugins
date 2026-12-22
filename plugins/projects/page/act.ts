import { useState, useVisit } from '@a-cloud/ui'

type Visit = ReturnType<typeof useVisit>

const PAUSES_MS = [150, 400, 1000, 2500]

const pause = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms))

export function useTurn(): Visit {
  const visit = useVisit()
  return async (...asked) => {
    let errors = await visit(...asked)
    for (const ms of PAUSES_MS) {
      if (errors.visit !== 'busy') break
      await pause(ms)
      errors = await visit(...asked)
    }
    return errors
  }
}

export function useAct() {
  const visit = useTurn()
  const [error, setError] = useState('')
  const act = async (method: Parameters<Visit>[0], path: string, data?: object) => {
    const errors = await visit(method, path, data)
    const first = Object.values(errors)[0] ?? ''
    setError(first)
    return first === ''
  }
  return { act, error }
}
