import { useState, type Dispatch, type SetStateAction } from 'react'

export function useFollowed<Held>(source: unknown, first: Held, writing = false): [Held, Dispatch<SetStateAction<Held>>] {
  const [held, setHeld] = useState<Held>(first)
  const [seen, setSeen] = useState(source)
  if (!Object.is(seen, source)) {
    setSeen(source)
    if (!writing) setHeld(first)
  }
  return [held, setHeld]
}
