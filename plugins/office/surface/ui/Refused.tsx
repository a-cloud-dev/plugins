import { useEffect } from 'react'
import { useStore, type Store } from '../core/store.ts'

export function Refused<State extends { refused: string | null }>({ store }: { store: Store<State> }) {
  const refused = useStore(store, (state) => state.refused)
  useEffect(() => {
    if (!refused) return
    const timer = setTimeout(() => store.set({ refused: null } as Partial<State>), 5000)
    return () => clearTimeout(timer)
  }, [refused, store])
  return refused ? (
    <div className="toast" role="status">
      {refused}
    </div>
  ) : null
}
