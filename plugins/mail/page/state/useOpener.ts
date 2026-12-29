import { useCall, useT } from '@a-cloud/ui'
import { get, post, type GetPath } from '../generated.ts'
import { within, type Teller } from '../shared/act.ts'
import { inBoxOf } from '../shared/paths.ts'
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
    const { data } = await call('get', inBoxOf(frame, `/drafts/${id}?line=${line}`) as GetPath)
    if (data) windows.open(frame, begun(resumed(frame, data as Draft)))
  }
  const resume = async (frame: Frame, id: string) => {
    if (isRefused(frame)) return
    if (windows.show(id)) return
    const draft = await within(frame, teller).ask<Draft>('get', get(`/drafts/${id}`))
    if (draft !== null) windows.open(frame, begun(resumed(frame, draft)))
  }
  const callBack = async (frame: Frame, submission: string) => {
    const found = await within(frame, teller).ask<{ draft: string }>('post', post('/cancel'), { submission })
    if (found === null) return false
    await resume(frame, found.draft)
    return true
  }
  const begin = (frame: Frame, to = '') => {
    if (!isRefused(frame)) windows.open(frame, begun(fresh(frame, to)))
  }
  return { begin, comeBack, resume, callBack }
}
