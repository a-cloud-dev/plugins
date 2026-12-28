import { AltText } from '../../ui/AltText.tsx'
import type { Model } from '../model.ts'

export function Described({ model, onClose }: { model: Model; onClose: () => void }) {
  const { session, state, readOnly } = model
  const { chosen, window } = state
  const thing = window?.objects.find(({ kind, id, shape }) => kind === chosen?.kind && id === chosen.id && shape !== 'Equation')
  const held = thing ? { key: `${thing.kind}${thing.id}`, ...thing.alt } : null
  return <AltText held={held} readOnly={readOnly} onChange={(said) => session.run('object.altText', { kind: thing?.kind, id: thing?.id, ...said })} onClose={onClose} />
}
