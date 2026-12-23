import { get, post } from '../generated.ts'
import type { Teller } from '../shared/act.ts'
import type { Draft, Frame } from '../shared/types.ts'
import { begun, type Windows } from './windows.ts'
import { fresh, resumed } from './writing.ts'

export type Opener = { begin: (frame: Frame, to?: string) => void; resume: (frame: Frame, draft: string) => Promise<void>; callBack: (frame: Frame, submission: string) => Promise<boolean> }

export function useOpener(teller: Teller, windows: Windows): Opener {
  const resume = async (frame: Frame, id: string) => {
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
  return { begin: (frame, to = '') => windows.open(frame, begun(fresh(frame, to))), resume, callBack }
}
