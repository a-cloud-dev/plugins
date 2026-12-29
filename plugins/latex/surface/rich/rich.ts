import { Prec, type Extension } from '@codemirror/state'
import { EditorView } from '@codemirror/view'
import { kin, type Kin } from './around.ts'
import { dress } from './formulas.ts'
import { richKeys } from './keys.ts'
import { shown } from './shown.ts'

export function rich(around: Kin): Extension {
  dress(around.assets)
  return [
    kin.of(around),
    shown,
    Prec.high(richKeys),
    EditorView.editorAttributes.of({ class: 'rich' }),
    EditorView.contentAttributes.of({ ...(around.tongue ? { lang: around.tongue } : {}), spellcheck: 'true', autocapitalize: 'sentences', autocorrect: 'on' }),
  ]
}
