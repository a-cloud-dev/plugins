import { AlertTriangle, ArrowDownRight, ArrowUpRight, BookOpen, Calculator, CalendarClock, Eraser, Eye, FunctionSquare, Hash, History, Landmark, Search, Sigma, Tag, Tags, Type, Workflow } from 'lucide-react'
import type { LucideIcon } from 'lucide-react'
import type { Words } from '../../core/words.ts'
import { button, menu, type Control, type Entry, type Tab } from '../../ui/ribbon.ts'
import type { Known, Model } from '../model.ts'
import { SUMS } from './home.tsx'

const GROUPS: readonly (readonly [category: string, Words, LucideIcon])[] = [
  ['Financial', ['Financial', 'Finanzmathematik'], Landmark],
  ['Logical', ['Logical', 'Logisch'], Workflow],
  ['Text', ['Text', 'Text'], Type],
  ['DateTime', ['Date and time', 'Datum und Uhrzeit'], CalendarClock],
  ['Lookup', ['Lookup and reference', 'Nachschlagen und Verweisen'], Search],
  ['MathTrig', ['Maths and trigonometry', 'Mathematik und Trigonometrie'], Hash],
]

const entry = ({ name, signature }: Known): Entry => ({ id: 'ui.startFunction', params: { name }, words: [name, name], picture: <span title={signature}>ƒ</span> })

const more: Entry = { id: 'ui.functions', words: ['Insert function…', 'Funktion einfügen …'] }

export function formulas(model: Model): Tab {
  const { functions, recent, state } = model
  const known = new Set(GROUPS.map(([category]) => category))
  const inside = (category: string) => functions.filter((item) => item.category === category).map(entry)
  const library = ([category, words, icon]: (typeof GROUPS)[number]): Control => menu('ui.startFunction', words, icon, [...inside(category), { line: true }, more])
  const others = [...new Set(functions.map(({ category }) => category))].filter((category) => !known.has(category))
  return {
    key: 'formulas',
    words: ['Formulas', 'Formeln'],
    groups: [
      {
        key: 'library',
        words: ['Function library', 'Funktionsbibliothek'],
        icon: FunctionSquare,
        blocks: [
          { big: button('ui.functions', ['Insert function', 'Funktion einfügen'], FunctionSquare) },
          { big: menu('formulas.autoSum', ['AutoSum', 'AutoSumme'], Sigma, SUMS, { main: true }) },
          { stack: [menu('ui.startFunction', ['Recently used', 'Zuletzt verwendet'], History, [...recent.flatMap((name) => functions.filter((item) => item.name === name || item.english === name).map(entry)), { line: true }, more]), ...GROUPS.slice(0, 2).map(library)] },
          { stack: GROUPS.slice(2, 5).map(library) },
          { stack: [library(GROUPS[5] as (typeof GROUPS)[number]), menu('ui.startFunction', ['More functions', 'Mehr Funktionen'], BookOpen, others.flatMap((category) => [{ heading: categoryWords(category) }, ...inside(category)]))] },
        ],
      },
      {
        key: 'names',
        words: ['Defined names', 'Definierte Namen'],
        icon: Tags,
        blocks: [
          { big: button('ui.names', ['Name manager', 'Namens-Manager'], Tags) },
          { stack: [button('ui.defineName', ['Define name', 'Namen definieren'], Tag), button('ui.createNames', ['Create from selection', 'Aus Auswahl erstellen'], Tags)] },
        ],
      },
      {
        key: 'auditing',
        words: ['Formula auditing', 'Formelüberwachung'],
        icon: Workflow,
        blocks: [
          { stack: [button('ui.trace', ['Trace precedents', 'Spur zum Vorgänger'], ArrowUpRight, { params: { kind: 'precedents' } }), button('ui.trace', ['Trace dependents', 'Spur zum Nachfolger'], ArrowDownRight, { params: { kind: 'dependents' } }), button('ui.clearArrows', ['Remove arrows', 'Pfeile entfernen'], Eraser)] },
          { stack: [button('formulas.showFormulas', ['Show formulas', 'Formeln anzeigen'], FunctionSquare, { on: () => state.status.formulas }), menu('', ['Error checking', 'Fehlerüberprüfung'], AlertTriangle, [{ id: 'ui.errors', words: ['Next cell with an error', 'Nächste Zelle mit Fehler'] }, { id: 'ui.trace', params: { kind: 'error' }, words: ['Trace error', 'Spur zum Fehler'] }]), button('ui.evaluate', ['Evaluate formula', 'Formel auswerten'], Calculator)] },
          { big: button('ui.watched', ['Watch window', 'Überwachungs\u00ADfenster'], Eye, { on: () => model.frame.pane === 'watched' }) },
        ],
      },
      {
        key: 'calculation',
        words: ['Calculation', 'Berechnung'],
        icon: Calculator,
        blocks: [
          { big: button('ui.calculation', ['Calculation options', 'Berechnungs\u00ADoptionen'], Calculator) },
          { stack: [button('formulas.calculateNow', ['Calculate now', 'Neu berechnen'], Calculator), button('formulas.calculateSheet', ['Calculate sheet', 'Blatt berechnen'], Calculator)] },
        ],
      },
    ],
  }
}

const CATEGORIES: Readonly<Record<string, Words>> = {
  Statistical: ['Statistical', 'Statistisch'],
  Engineering: ['Engineering', 'Technisch'],
  Information: ['Information', 'Information'],
  Database: ['Database', 'Datenbank'],
  Compatibility: ['Compatibility', 'Kompatibilität'],
  Web: ['Web', 'Web'],
  AddIn: ['Add-in', 'Add-in'],
  Cube: ['Cube', 'Cube'],
}

export const categoryWords = (category: string): Words => GROUPS.find(([name]) => name === category)?.[1] ?? CATEGORIES[category] ?? [category, category]
