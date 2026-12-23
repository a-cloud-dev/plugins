import { createContext, useContext } from 'react'
import type { Link } from './link.ts'

export const LinkContext = createContext<Link | null>(null)

export function useLink(): Link {
  const link = useContext(LinkContext)
  if (link === null) throw new Error('no link to the page')
  return link
}

export function useStartCall() {
  const { tell } = useLink()
  const run = useRun()
  return async (room: string, audio: boolean): Promise<void> => {
    if (await run(`/call/${room}/enter`, { audio })) tell('go', `/call/${room}${audio ? '?audio=true' : ''}`)
  }
}

export function useRun() {
  const { call, tell, t } = useLink()
  return async (path: string, input: object, done = ''): Promise<boolean> => {
    const { ok, reason } = await call(path, input)
    if (!ok) tell('say', reason)
    else if (done !== '') tell('say', t(done))
    return ok
  }
}
