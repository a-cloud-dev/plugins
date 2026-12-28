import { DataGrid, dataOf, rowsOf, type Data } from './DataGrid.tsx'
import type { FormSpec } from './FormDialog.tsx'

export function chartForm(data: Data, keep: (data: Data) => Promise<string | null>): FormSpec {
  const start = JSON.stringify(rowsOf(data))
  return {
    words: ['Chart data', 'Diagrammdaten'],
    note: ['Cells copied from a spreadsheet can be pasted here.', 'Aus einer Tabelle kopierte Zellen lassen sich hier einfügen.'],
    start: { data: start },
    fields: [{ key: 'data', words: ['Data', 'Daten'], type: 'own', draw: (value, onChange) => <DataGrid rows={JSON.parse(String(value))} onChange={(rows) => onChange(JSON.stringify(rows))} /> }],
    done: ({ data: written }) => (written === start ? undefined : keep(dataOf(JSON.parse(String(written))))),
  }
}

export const swapped = ({ categories, series }: Data): Data => ({
  categories: series.map(({ name }) => name),
  series: categories.map((name, at) => ({ name, values: series.map(({ values }) => values[at] ?? null) })),
})
