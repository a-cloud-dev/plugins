import type { SurfaceAnchor, SurfaceEntry } from '@a-cloud/ui/surface'
import { createContext, useContext, useEffect, useRef, type RefObject } from 'react'
import { withoutKeys } from './entries.ts'
import type { Link, MessageView } from './link.ts'

export const LinkContext = createContext<Link | null>(null)

export function useLink(): Link {
  const link = useContext(LinkContext)
  if (link === null) throw new Error('no link to the page')
  return link
}

export function useStartCall() {
  const { tell } = useLink()
  const run = useRun()
  return async (room: string): Promise<void> => {
    if (await run(`/call/${room}/enter`, { audio: true })) tell('go', `/call/${room}`)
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

export function useMenu() {
  const { menu } = useLink()
  return async (label: string, entries: readonly SurfaceEntry[], at: SurfaceAnchor, choose: (id: string) => void): Promise<void> => {
    const id = await menu(matchMedia('(pointer: coarse)').matches ? withoutKeys(entries) : entries, { at, label })
    if (id !== null) choose(id)
  }
}

export function useHold(place: RefObject<HTMLElement | null>, held: (event: PointerEvent) => void): void {
  const { onHold } = useLink()
  const latest = useRef(held)
  latest.current = held
  useEffect(() => (place.current ? onHold(place.current, (event) => latest.current(event)) : undefined), [])
}

export function useCopy() {
  const { tell, t } = useLink()
  return (text: string, done = 'message.copied'): Promise<boolean> =>
    navigator.clipboard.writeText(text).then(
      () => {
        tell('say', t(done))
        return true
      },
      () => {
        tell('say', t('message.copyRefused'))
        return false
      },
    )
}

export function useOpen() {
  const { open } = useLink()
  const copy = useCopy()
  return (address: string) => {
    open(address).catch(() => void copy(address, 'link.copied'))
  }
}

export function useSave() {
  const { files, download, tell } = useLink()
  return ({ id, file }: MessageView) => {
    const name = `d:${file?.address}`
    if (files.includes(name)) download(name).catch(() => tell('file', id))
    else tell('file', id)
  }
}
