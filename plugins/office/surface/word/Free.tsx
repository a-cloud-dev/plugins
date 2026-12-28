import { useEffect, useState, type CSSProperties } from 'react'
import type { Model } from './model.ts'
import type { Box } from './session.ts'

export type Guard = { protection: string | null; formatting: boolean; password: boolean; exceptions: number; marks: readonly Box[] }

const NONE: Guard = { protection: null, formatting: false, password: false, exceptions: 0, marks: [] }

export function useGuard({ session, state }: Model): Guard {
  const [guard, setGuard] = useState(NONE)
  const { revision } = state.view
  const { protection } = state.status
  useEffect(() => {
    let left = false
    void session.ask<Guard>('surface.guard').then((told) => told && !left && setGuard(told))
    return () => void (left = true)
  }, [session, revision, protection])
  return guard
}

export function Free({ model, styled }: { model: Model; styled: (box: Box) => CSSProperties | null | undefined | false }) {
  return useGuard(model).marks.map((box, index) => {
    const style = styled(box)
    return style ? <i key={index} className="free" style={style} /> : null
  })
}
