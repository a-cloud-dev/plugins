import type { Words } from '../../core/words.ts'
import type { Entry } from '../../ui/ribbon.ts'
import { BarGrid, IconSets, ScaleGrid } from '../grids/Rules.tsx'
import type { Model } from '../model.ts'

const WORDS: Words = ['Conditional formatting', 'Bedingte Formatierung']

const asked = (rule: string, words: Words): Entry => ({ id: 'ui.rule', params: { rule }, words })

export function ruleEntries(model: Model): readonly Entry[] {
  const put = (close: () => void) => (rule: Record<string, unknown>) => {
    close()
    model.run({ id: 'home.conditionalFormat', params: { rule }, words: WORDS })
  }
  return [
    { heading: ['Highlight cells', 'Zellen hervorheben'] },
    asked('greater', ['Greater than…', 'Größer als …']),
    asked('less', ['Less than…', 'Kleiner als …']),
    asked('between', ['Between…', 'Zwischen …']),
    asked('equal', ['Equal to…', 'Gleich …']),
    asked('containsText', ['Text that contains…', 'Textinhalt …']),
    asked('timePeriod', ['A date occurring…', 'Datum …']),
    asked('duplicate', ['Duplicate values…', 'Doppelte Werte …']),
    asked('top10', ['Top or bottom values…', 'Obere oder untere Werte …']),
    asked('aboveAverage', ['Above or below average…', 'Über oder unter dem Durchschnitt …']),
    { heading: ['Data bars', 'Datenbalken'] },
    { key: 'bars', draw: (close) => <BarGrid onChoose={put(close)} /> },
    { heading: ['Colour scales', 'Farbskalen'] },
    { key: 'scales', draw: (close) => <ScaleGrid onChoose={put(close)} /> },
    { heading: ['Icon sets', 'Symbolsätze'] },
    { key: 'icons', draw: (close) => <IconSets onChoose={put(close)} /> },
    { line: true },
    asked('expression', ['New rule with a formula…', 'Neue Regel mit Formel …']),
    { id: 'home.clearRules', words: ['Clear rules from the selection', 'Regeln in der Auswahl löschen'] },
    { id: 'home.clearRules', params: { sheet: true }, words: ['Clear rules from the sheet', 'Regeln im Blatt löschen'] },
    { id: 'ui.rules', words: ['Manage rules…', 'Regeln verwalten …'] },
  ]
}
