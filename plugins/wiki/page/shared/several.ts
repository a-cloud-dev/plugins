import { useCall, useState, useT, useVisit, type Json } from '@a-cloud/ui'
import type { Act } from './act.ts'

export type Change = { action: 'move' | 'label' | 'unlabel' | 'archived' | 'trashed'; space?: number; parent?: number | null; labels?: string[] }
export type Several = { change: (change: Change) => Promise<boolean>; failure: string; busy: boolean }

export const merged = (before: string[], shown: string[], ticked: string[]): string[] => [...before.filter((id) => !shown.includes(id)), ...ticked]

export function useSeveral(pages: string[], act: Act, path: string, onDone: () => void): Several {
  const t = useT()
  const call = useCall()
  const visit = useVisit()
  const [busy, setBusy] = useState(false)
  const [failure, setFailure] = useState('')
  const refresh = () => visit('get', path, undefined, { only: ['frame', 'rows', 'part', 'filter'], background: true })
  const takeBack = async (steps: Record<string, Json>) => {
    const isBack = await act.run('post', '/several/back', steps)
    await refresh()
    return isBack
  }
  const change = async (input: Change) => {
    setBusy(true)
    const { data, errors } = await call('post', '/several', { ...input, pages: pages.map(Number) })
    setBusy(false)
    const reason = Object.values(errors)[0] ?? ''
    setFailure(reason)
    if (reason !== '') {
      act.say(reason)
      return false
    }
    const said = t(`several.${input.action}.done`)
    const back = data as Record<string, Json> | null | undefined
    if (back) act.offer(said, () => takeBack(back))
    else act.say(said)
    onDone()
    await refresh()
    return true
  }
  return { change, failure, busy }
}
