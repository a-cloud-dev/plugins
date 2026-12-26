import { FileText, Scissors, Sheet } from 'lucide-react'
import { useStore } from '../core/store.ts'
import { useWords } from '../core/words.ts'
import type { Model } from './model.ts'
import { LAST_COL, LAST_ROW } from './names.ts'

function sizeOf(model: Model): string | null {
  const [area] = model.state.view.ranges
  if (!area || model.state.view.ranges.length !== 1) return null
  const [rows, cols] = [area[2] - area[0], area[3] - area[1]]
  return (rows || cols) && rows < LAST_ROW && cols < LAST_COL ? `${rows + 1} × ${cols + 1}` : null
}

const VIEWS = [
  { id: 'view.normal', words: ['Normal', 'Normal'], icon: Sheet },
  { id: 'view.pageLayout', words: ['Page layout', 'Seitenlayout'], icon: FileText },
  { id: 'view.pageBreakPreview', words: ['Page break preview', 'Umbruchvorschau'], icon: Scissors },
] as const

function Views({ model }: { model: Model }) {
  const say = useWords()
  const { view } = model.state.status
  return (
    <span className="views">
      {VIEWS.map(({ id, words, icon: Icon }) => (
        <button key={id} type="button" title={say(words)} aria-label={say(words)} aria-pressed={id === `view.${view}`} onClick={() => model.run({ id, words })}>
          <Icon size={15} aria-hidden />
        </button>
      ))}
    </span>
  )
}

export function Status({ model, selected }: { model: Model; selected: string }) {
  const say = useWords()
  const { stats, filter, protected: guarded } = model.state.status
  const editing = useStore(model.editing.store, (held) => held.now)
  const error = useStore(model.editing.store, (held) => held.error)
  const numbers = stats.numeric > 0 && stats.count > 1
  const state = error ?? (model.frame.told && say(model.frame.told)) ?? (editing ? (editing.point ? say(['Point', 'Zeigen']) : editing.mode === 'enter' ? say(['Enter', 'Eingeben']) : say(['Edit', 'Bearbeiten'])) : model.frame.painter ? say(['Select the cells to format', 'Zellen zum Formatieren auswählen']) : model.state.view.copying ? say(['Copied. Choose where to paste', 'Kopiert. Ziel auswählen und einfügen']) : model.state.extending ? say(['Extend selection', 'Markierung erweitern']) : say(['Ready', 'Bereit']))
  const size = sizeOf(model)
  return (
    <>
      <span role={error ? 'alert' : 'status'}>{state}</span>
      {guarded ? <span className="wide-only">{say(['Sheet is protected', 'Blatt ist geschützt'])}</span> : null}
      {filter ? <span className="wide-only">{say(['Filter on', 'Filter aktiv'])}</span> : null}
      <span className="stats" role="group" aria-label={say([`Selection ${selected}`, `Auswahl ${selected}`])}>
        {size ? <span className="wide-only">{size}</span> : null}
        {numbers ? <span className="wide-only">{say([`Average: ${stats.average}`, `Mittelwert: ${stats.average}`])}</span> : null}
        {stats.count > 1 ? <span className="wide-only">{say([`Count: ${stats.count}`, `Anzahl: ${stats.count}`])}</span> : null}
        {numbers ? <span className="wide-only">{say([`Min: ${stats.least}`, `Min: ${stats.least}`])}</span> : null}
        {numbers ? <span className="wide-only">{say([`Max: ${stats.most}`, `Max: ${stats.most}`])}</span> : null}
        {numbers ? <span>{say([`Sum: ${stats.sum}`, `Summe: ${stats.sum}`])}</span> : null}
      </span>
      <Views model={model} />
    </>
  )
}
