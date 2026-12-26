import { useEffect, useState } from 'react'
import { debounced } from './debounce'

export function useDebouncedCallback<Args extends unknown[]>(run: (...args: Args) => void, ms: number): (...args: Args) => void {
  const [timer] = useState(() => debounced((pending: () => void) => pending(), ms))
  useEffect(() => timer.cancel, [timer])
  return (...args) => timer.call(() => run(...args))
}
