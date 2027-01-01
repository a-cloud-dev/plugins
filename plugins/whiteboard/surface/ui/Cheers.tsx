import { useStore } from '../core/store.ts'
import type { Session } from '../tools/session.ts'

export function Cheers({ session: { cheers } }: { session: Session }) {
  const all = useStore(cheers.store, (state) => state.all)
  return (
    <div className="cheers" role="log" aria-live="polite">
      {all.map(({ nth, sign, name, x, y }) => (
        <span key={nth} className="cheer" style={{ left: x, top: y }}>
          <b>{sign}</b>
          <small>{name}</small>
        </span>
      ))}
    </div>
  )
}
