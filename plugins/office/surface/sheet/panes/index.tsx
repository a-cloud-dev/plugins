import type { Model, Pane } from '../model.ts'
import { Accessible } from './Accessible.tsx'
import { Described } from './Described.tsx'
import { Comments } from './Comments.tsx'
import { Fields } from './Fields.tsx'
import { Find } from './Find.tsx'
import { Format } from './Format.tsx'
import { Functions } from './Functions.tsx'
import { Names } from './Names.tsx'
import { Rules } from './Rules.tsx'
import { Spelling } from './Spelling.tsx'
import { Watched } from './Watched.tsx'

export function Side({ model, onChange }: { model: Model; onChange: (pane: Pane | null) => void }) {
  const { pane } = model.frame
  const close = () => onChange(null)
  if (pane === 'find' || pane === 'replace') return <Find model={model} replacing={pane === 'replace'} onReplacing={() => onChange('replace')} onClose={close} />
  if (pane === 'comments') return <Comments model={model} onClose={close} />
  if (pane === 'names') return <Names model={model} onClose={close} />
  if (pane === 'functions') return <Functions model={model} onClose={close} />
  if (pane === 'pivot') return <Fields model={model} onClose={close} />
  if (pane === 'rules') return <Rules model={model} onClose={close} />
  if (pane === 'watched') return <Watched model={model} onClose={close} />
  if (pane === 'spelling') return <Spelling model={model} onClose={close} />
  if (pane === 'accessibility') return <Accessible model={model} onClose={close} />
  if (pane === 'altText') return <Described model={model} onClose={close} />
  if (pane === 'format') return <Format model={model} onClose={close} />
  return null
}
