import { FindPane } from '../FindPane.tsx'
import type { Model, Pane } from '../model.ts'
import { useStore } from '../../core/store.ts'
import { AltText } from '../../ui/AltText.tsx'
import type { WordSession } from '../session.ts'
import { Accessibility } from './Accessibility.tsx'
import { Changes } from './Changes.tsx'
import { Comments } from './Comments.tsx'
import { Protect } from './Protect.tsx'
import { Spelling } from './Spelling.tsx'
import { StylePane } from './StylePane.tsx'

function Described({ session, readOnly, onClose }: { session: WordSession; readOnly: boolean; onClose: () => void }) {
  const object = useStore(session.store, (state) => state.view.object)
  const held = object && { key: 'chosen', text: object.alt, decorative: object.decorative }
  return <AltText held={held} readOnly={readOnly} onChange={(said) => session.run('object.altText', said)} onClose={onClose} />
}

export function Side({ model, dark, readOnly, onChange }: { model: Model; dark: boolean; readOnly: boolean; onChange: (pane: Pane | null) => void }) {
  const { pane } = model.frame
  const close = () => onChange(null)
  if (pane === 'find' || pane === 'replace') return <FindPane session={model.session} replacing={pane === 'replace'} readOnly={readOnly} onReplacing={() => onChange('replace')} onClose={close} />
  if (pane === 'comments') return <Comments model={model} readOnly={readOnly} onClose={close} />
  if (pane === 'changes') return <Changes model={model} readOnly={readOnly} onClose={close} />
  if (pane === 'accessibility') return <Accessibility model={model} readOnly={readOnly} onClose={close} />
  if (pane === 'spelling' && !readOnly) return <Spelling model={model} onClose={close} />
  if (pane === 'styles' && !readOnly) return <StylePane model={model} dark={dark} onClose={close} />
  if (pane === 'protect' && !readOnly) return <Protect model={model} onClose={close} />
  if (pane === 'altText') return <Described session={model.session} readOnly={readOnly} onClose={close} />
  return null
}
