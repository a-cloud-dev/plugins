import { useEffect, useEffectEvent, useState } from 'react'
import type { EngineSession } from '@/ui/editor/engine/session'

export type EngineLoad<Extra> = { kind: 'loading' } | { kind: 'failed'; message: string } | { kind: 'ready'; session: EngineSession; extra: Extra }

export function useEngineSession<Extra>(key: number, start: () => Promise<{ session: EngineSession; extra: Extra }>): EngineLoad<Extra> {
  const [load, setLoad] = useState<EngineLoad<Extra>>({ kind: 'loading' })
  const open = useEffectEvent(start)
  useEffect(() => {
    let live = true
    open().then(
      (loaded) => live && setLoad({ kind: 'ready', ...loaded }),
      (cause: unknown) => live && setLoad({ kind: 'failed', message: String(cause) }),
    )
    return () => {
      live = false
    }
  }, [key])
  return load
}
