import { FindPane } from '../FindPane.tsx'
import type { Model, Pane } from '../model.ts'
import { Accessibility } from './Accessibility.tsx'
import { Changes } from './Changes.tsx'
import { Comments } from './Comments.tsx'
import { Spelling } from './Spelling.tsx'

export function Side({ model, readOnly, onChange }: { model: Model; readOnly: boolean; onChange: (pane: Pane | null) => void }) {
  const { pane } = model.frame
  const close = () => onChange(null)
  if (pane === 'find' || pane === 'replace') return <FindPane session={model.session} replacing={pane === 'replace'} readOnly={readOnly} onReplacing={() => onChange('replace')} onClose={close} />
  if (pane === 'comments') return <Comments model={model} readOnly={readOnly} onClose={close} />
  if (pane === 'changes') return <Changes model={model} readOnly={readOnly} onClose={close} />
  if (pane === 'accessibility') return <Accessibility model={model} readOnly={readOnly} onClose={close} />
  if (pane === 'spelling' && !readOnly) return <Spelling model={model} onClose={close} />
  return null
}
