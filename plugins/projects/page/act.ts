import { useCall, useState, useVisit } from '@a-cloud/ui'
import { useText } from './model.ts'
import { sameAnswer } from './underway.ts'

type Visit = ReturnType<typeof useVisit>
type Text = ReturnType<typeof useText>
type Call = ReturnType<typeof useCall>

const PAUSES_MS = [150, 400, 1000, 2500]

const pause = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms))

const SERVER_FAULT = 500

export const BESIDE = { only: ['panel'] }

function wordOf(error: string, t: Text): string {
  const status = /^failed (\d+)$/.exec(error)?.[1]
  if (status === undefined) return error === 'invalid' || error === 'busy' ? t('prj.refused') : error
  if (Number(status) === 0) return t('prj.refused.offline')
  return t(Number(status) >= SERVER_FAULT ? 'prj.refused.server' : 'prj.refused')
}

const worded = (errors: Record<string, string>, t: Text) => Object.fromEntries(Object.entries(errors).map(([field, error]) => [field, wordOf(error, t)]))

export function useTurn(): Visit {
  const visit = useVisit()
  const t = useText()
  const send = async (...asked: Parameters<Visit>) => {
    let errors = await visit(...asked)
    for (const ms of PAUSES_MS) {
      if (errors.visit !== 'busy') break
      await pause(ms)
      errors = await visit(...asked)
    }
    return worded(errors, t)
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
    return first === undefined ? undefined : wordOf(first, t)
  }
}
