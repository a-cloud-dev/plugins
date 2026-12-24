import type { Model, Pane } from '../model.ts'
import { Animations } from './Animations.tsx'
import { Background } from './Background.tsx'
import { Comments } from './Comments.tsx'
import { Find } from './Find.tsx'
import { Format } from './Format.tsx'
import { Accessible, DiagramText, Ideas, Reuse } from './Helpers.tsx'
import { Selection } from './Selection.tsx'
import { Spelling } from './Spelling.tsx'

const SIMPLE = { format: Format, selection: Selection, animations: Animations, comments: Comments, ideas: Ideas, accessibility: Accessible, spelling: Spelling, reuse: Reuse, background: Background, diagram: DiagramText }

export function Side({ model, onChange }: { model: Model; onChange: (pane: Pane | null) => void }) {
  const { pane } = model.frame
  if (!pane) return null
  const close = () => onChange(null)
  if (pane === 'find' || pane === 'replace') return <Find model={model} replacing={pane === 'replace'} onReplacing={() => onChange('replace')} onClose={close} />
  const Shown = SIMPLE[pane]
  return <Shown model={model} onClose={close} />
}
