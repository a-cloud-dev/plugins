import { useEffect, useState } from 'react'
import type { SlidesSession } from '../session.ts'

export function useClip(session: SlidesSession, id: number, type: string): string | null {
  const [address, setAddress] = useState<string | null>(null)
  useEffect(() => {
    let made: string | null = null
    let left = false
    void session.engine.call<Uint8Array<ArrayBuffer> | undefined>('clip', id).then((bytes) => {
      if (!bytes || left) return
      made = URL.createObjectURL(new Blob([bytes], { type }))
      setAddress(made)
    })
    return () => {
      left = true
      if (made) URL.revokeObjectURL(made)
    }
  }, [session, id])
  return address
}
