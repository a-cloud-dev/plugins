import { useCall, useT } from '@a-cloud/ui'
import { get, post } from '../generated.ts'
import type { Teller } from '../shared/act.ts'
import type { Draft, Frame } from '../shared/types.ts'
import { begun, type Windows } from './windows.ts'
import { fresh, resumed } from './writing.ts'

export const hasAddress = (frame: Frame): boolean => frame.identities.length > 0

export const ownAddress = ({ identities }: Frame): string => (identities.find((one) => one.default) ?? identities[0])?.address ?? ''

export type Opener = { begin: (frame: Frame, to?: string) => void; comeBack: (frame: Frame, mark: string) => Promise<void>; resume: (frame: Frame, draft: string) => Promise<void>; callBack: (frame: Frame, submission: string) => Promise<boolean> }

export function useOpener(teller: Teller, windows: Windows): Opener {
  const t = useT()
  const call = useCall()
  const isRefused = (frame: Frame) => {
    if (hasAddress(frame)) return false
    teller.say(t('address.none'))
    return true
  }
  const comeBack = async (frame: Frame, mark: string) => {
    const [id = '', line = ''] = mark.split('.')
    const { data } = await call('get', get(`/drafts/${id}?line=${line}`))
    if (data) windows.open(frame, begun(resumed(frame, data as Draft)))
  }
  const resume = async (frame: Frame, id: string) => {
    if (isRefused(frame)) return
    if (windows.show(id)) return
    const draft = await teller.ask<Draft>('get', get(`/drafts/${id}`))
    if (draft !== null) windows.open(frame, begun(resumed(frame, draft)))
  }
  const callBack = async (frame: Frame, submission: string) => {
    const found = await teller.ask<{ draft: string }>('post', post('/cancel'), { submission })
    if (found === null) return false
    await resume(frame, found.draft)
    return true
  }
  const begin = (frame: Frame, to = '') => {
    if (!isRefused(frame)) windows.open(frame, begun(fresh(frame, to)))
  }
  return { begin, comeBack, resume, callBack }
}
