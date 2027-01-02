import { type Act, useFormat, useShared, useState, useT, useVisit } from '@a-cloud/ui'
import { get, type PostPath, type Wanted } from '../generated.ts'
import { NOTHING, queryOf } from './wanted.ts'

export type Loss = { signature: boolean; files: string[]; bookmarks: boolean }
type Outcome = 'saved' | 'asks' | 'loses' | 'guarded' | 'locked' | 'changed' | 'large' | 'damaged' | 'partly' | 'short'
export type Done = { outcome: Outcome; replaced: boolean; made: string[]; loss: Loss | null }

export const useTold = () => useShared<string>('told', '')

export function usePlaceBefore() {
  const visit = useVisit()
  const [before, setBefore] = useShared<Wanted>('before', NOTHING)
  return {
    leaveFrom: setBefore,
    goBack: () => visit('get', get('/'), queryOf(before)),
  }
}

export function useGiving(act: Act, path: PostPath, onSaved: () => void) {
  const t = useT()
  const { fill } = useFormat()
  const [, setTold] = useTold()
  const [held, setHeld] = useState<Record<string, unknown>>({})
  const [asks, setAsks] = useState<'folder' | Loss | null>(null)

  const said = ({ replaced, made }: Done): string => [replaced ? t('saved.replaced') : '', made.length > 0 ? fill('saved.made', { names: made.join(', ') }) : ''].filter(Boolean).join(' ')
  const give = async (body: Record<string, unknown>): Promise<Outcome | undefined> => {
    setAsks(null)
    setHeld(body)
    const done = await act.ask<Done>('post', path, body)
    if (!done) return undefined
    const { outcome, made } = done
    if (outcome === 'asks') setAsks('folder')
    else if (done.loss) setAsks(done.loss)
    else if (outcome === 'saved') {
      setTold(said(done))
      onSaved()
    } else if (outcome !== 'locked' || !('password' in body)) {
      const why = t(`refused.${outcome === 'loses' ? 'damaged' : outcome}`)
      act.say(made.length > 0 ? `${why} ${fill('refused.made', { names: made.join(', ') })}` : why)
    }
    return outcome
  }
  return {
    give,
    loss: asks === 'folder' ? null : asks,
    asksFolder: asks === 'folder',
    leave: () => setAsks(null),
    into: (folder: string) => give({ ...held, folder }),
    anyway: () => give({ ...held, anyway: true }),
  }
}
