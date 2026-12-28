import type { Model, Pane } from '../model.ts'
import { AltText } from '../../ui/AltText.tsx'
import { Animations } from './Animations.tsx'
import { Background } from './Background.tsx'
import { Comments } from './Comments.tsx'
import { Find } from './Find.tsx'
import { Format } from './Format.tsx'
import { Accessible, DiagramText, Ideas, Reuse } from './Helpers.tsx'
import { Selection } from './Selection.tsx'
import { Spelling } from './Spelling.tsx'

function Described({ model, onClose }: { model: Model; onClose: () => void }) {
  const data = model.state.status.shape?.data
  const held = data ? { key: data.id, text: data.descr, decorative: data.decorative } : null
  return <AltText held={held} readOnly={model.readOnly} onChange={(said) => model.session.run('shape.altText', { ids: [data?.id], ...said })} onClose={onClose} />
}

const SIMPLE = { format: Format, selection: Selection, animations: Animations, comments: Comments, ideas: Ideas, accessibility: Accessible, spelling: Spelling, reuse: Reuse, background: Background, diagram: DiagramText, altText: Described }

export function Side({ model, onChange }: { model: Model; onChange: (pane: Pane | null) => void }) {
  const { pane } = model.frame
  if (!pane) return null
  const close = () => onChange(null)
  if (pane === 'find' || pane === 'replace') return <Find model={model} replacing={pane === 'replace'} onReplacing={() => onChange('replace')} onClose={close} />
  const Shown = SIMPLE[pane]
  return <Shown model={model} onClose={close} />
}
