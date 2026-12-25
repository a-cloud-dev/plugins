import { useCall, useState, useVisit } from '@a-cloud/ui'
import { useText } from './model.ts'
import { sameAnswer } from './underway.ts'

type Visit = ReturnType<typeof useVisit>
type Call = ReturnType<typeof useCall>

const PAUSES_MS = [150, 400, 1000, 2500]

const pause = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms))

export function useTurn(): Visit {
  const visit = useVisit()
  const send = async (...asked: Parameters<Visit>) => {
    let errors = await visit(...asked)
    for (const ms of PAUSES_MS) {
      if (errors.visit !== 'busy') break
      await pause(ms)
      errors = await visit(...asked)
    }
    return errors
  }
  return (...asked) => (asked[0] === 'get' ? send(...asked) : sameAnswer(asked, () => send(...asked)))
}

export function useOneCall(): Call {
  const call = useCall()
  return (...asked) => sameAnswer(asked, () => call(...asked))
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

export function useRefusal() {
  const t = useText()
  return (errors: Record<string, string>): string | undefined => {
    const first = Object.values(errors)[0]
    return first === 'invalid' || first?.startsWith('failed ') ? t('prj.refused') : first
  }
}
