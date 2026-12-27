import { ArrowDownAZ, ArrowUpAZ, CheckCheck, CircleAlert, Columns3, Combine, Eraser, FileInput, Filter, FilterX, FoldVertical, FlaskConical, ListChecks, ListX, RefreshCw, Rows3, Sigma, SlidersHorizontal, Table, TrendingUp, UnfoldVertical, Wand2 } from 'lucide-react'
import { button, menu, type Tab } from '../../ui/ribbon.ts'
import type { Model } from '../model.ts'

export const data = ({ state }: Model): Tab => ({
  key: 'data',
  words: ['Data', 'Daten'],
  groups: [
    {
      key: 'get',
      words: ['Get data', 'Daten abrufen'],
      icon: FileInput,
      blocks: [{ big: button('ui.importText', ['From text or CSV', 'Aus Text/CSV'], FileInput) }, { big: button('data.fromTableRange', ['From table or range', 'Aus Tabelle/ Bereich'], Table) }],
    },
    { key: 'queries', words: ['Queries and connections', 'Abfragen und Verbindungen'], icon: RefreshCw, blocks: [{ big: button('data.refreshAll', ['Refresh all', 'Alle aktualisieren'], RefreshCw) }] },
    {
      key: 'sort',
      words: ['Sort and filter', 'Sortieren und Filtern'],
      icon: Filter,
      blocks: [
        { rows: [[button('data.sortAscending', ['Sort ascending', 'Aufsteigend sortieren'], ArrowDownAZ)], [button('data.sortDescending', ['Sort descending', 'Absteigend sortieren'], ArrowUpAZ)]] },
        { big: button('ui.sort', ['Sort', 'Sortieren'], ArrowDownAZ) },
        { big: button('data.filter', ['Filter', 'Filtern'], Filter, { on: () => state.status.filter }) },
        { stack: [button('data.clearFilter', ['Clear', 'Löschen'], FilterX), button('data.reapply', ['Reapply', 'Erneut anwenden'], RefreshCw), button('ui.advancedFilter', ['Advanced', 'Erweitert'], SlidersHorizontal)] },
      ],
    },
    {
      key: 'tools',
      words: ['Data tools', 'Datentools'],
      icon: Wand2,
      blocks: [
        { big: button('ui.textToColumns', ['Text to columns', 'Text in Spalten'], Columns3) },
        {
          stack: [
            button('data.flashFill', ['Flash Fill', 'Blitzvorschau'], Wand2),
            button('ui.removeDuplicates', ['Remove duplicates', 'Duplikate entfernen'], ListX),
            menu('data.validation', ['Data validation', 'Datenüberprüfung'], ListChecks, [
              { id: 'ui.validation', words: ['Data validation…', 'Datenüberprüfung …'], icon: CheckCheck },
              { id: 'ui.circleInvalid', words: ['Circle invalid data', 'Ungültige Daten einkreisen'], icon: CircleAlert },
              { id: 'ui.clearArrows', words: ['Clear circles', 'Kreise löschen'], icon: Eraser },
            ]),
          ],
        },
        { stack: [button('ui.consolidate', ['Consolidate', 'Konsolidieren'], Combine)] },
      ],
    },
    {
      key: 'forecast',
      words: ['Forecast', 'Prognose'],
      icon: TrendingUp,
      blocks: [
        {
          big: menu('', ['What-if analysis', 'Was-wäre-wenn-Analyse'], FlaskConical, [
            { id: 'ui.scenarios', words: ['Scenario manager…', 'Szenario-Manager …'] },
            { id: 'ui.goalSeek', words: ['Goal seek…', 'Zielwertsuche …'] },
            { id: 'ui.dataTable', words: ['Data table…', 'Datentabelle …'] },
            { id: 'ui.solver', words: ['Solver…', 'Solver …'] },
          ]),
        },
        { big: button('ui.forecast', ['Forecast sheet', 'Prognose\u00ADblatt'], TrendingUp) },
      ],
    },
    {
      key: 'outline',
      words: ['Outline', 'Gliederung'],
      icon: Rows3,
      dialog: { id: 'ui.outline', words: ['Outline settings', 'Einstellungen der Gliederung'] },
      blocks: [
        {
          stack: [
            menu('data.group', ['Group', 'Gruppieren'], FoldVertical, [
              { id: 'data.group', params: { by: 'rows' }, words: ['Rows', 'Zeilen'] },
              { id: 'data.group', params: { by: 'cols' }, words: ['Columns', 'Spalten'] },
            ]),
            menu('data.ungroup', ['Ungroup', 'Gruppierung aufheben'], UnfoldVertical, [
              { id: 'data.ungroup', params: { by: 'rows' }, words: ['Rows', 'Zeilen'] },
              { id: 'data.ungroup', params: { by: 'cols' }, words: ['Columns', 'Spalten'] },
            ]),
            button('ui.subtotal', ['Subtotal', 'Teilergebnis'], Sigma),
          ],
        },
      ],
    },
  ],
})
