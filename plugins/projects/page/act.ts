import { useState, useVisit } from '@a-cloud/ui'

type Method = 'get' | 'post' | 'put' | 'patch' | 'delete'

export function useAct() {
  const visit = useVisit()
  const [error, setError] = useState('')
  const act = async (method: Method, path: string, data?: object) => {
    const errors = await visit(method, path, data)
    const first = Object.values(errors)[0] ?? ''
    setError(first)
    return first === ''
  }
  return { act, error }
}
