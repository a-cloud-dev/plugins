import { marksOf, numberOf, type Marks } from './numbers.ts'
import type { Grid } from './tables.ts'
import { zipOf, type Packed } from './zip.ts'

export type Sheet = { name: string; grid: Grid }

const HEAD = '<?xml version="1.0" encoding="UTF-8" standalone="yes"?>\n'
const MAIN = 'xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"'
const OFFICE = 'http://schemas.openxmlformats.org/officeDocument/2006/relationships'
const PACKAGE = 'http://schemas.openxmlformats.org/package/2006'
const KIND = 'application/vnd.openxmlformats-officedocument.spreadsheetml'
const FIRST_FORMAT = 164
const MOST_LETTERS = 32_767

const plain = (text: string): string =>
  text
    .replace(/[^\t\n\r\u0020-\ud7ff\ue000-\ufffd\u{10000}-\u{10ffff}]/gu, '')
    .replaceAll('&', '&amp;')
    .replaceAll('<', '&lt;')
    .replaceAll('>', '&gt;')
    .replaceAll('"', '&quot;')

export function columnName(at: number): string {
  return (at >= 26 ? columnName(Math.floor(at / 26) - 1) : '') + String.fromCharCode(65 + (at % 26))
}

class Styles {
  private formats = ['General']

  of(format: string, bold: boolean): number {
    if (!this.formats.includes(format)) this.formats.push(format)
    return this.formats.indexOf(format) * 2 + (bold ? 1 : 0)
  }

  written(): string {
    const own = this.formats.slice(1).map((format, at) => `<numFmt numFmtId="${FIRST_FORMAT + at}" formatCode="${plain(format)}"/>`)
    const uses = this.formats.flatMap((_, at) => [0, 1].map((font) => `<xf numFmtId="${at === 0 ? 0 : FIRST_FORMAT + at - 1}" fontId="${font}" fillId="0" borderId="0" xfId="0" applyNumberFormat="1" applyFont="1"/>`))
    const font = (bold: string) => `<font>${bold}<sz val="11"/><name val="Calibri"/></font>`
    return `${HEAD}<styleSheet ${MAIN}>${own.length > 0 ? `<numFmts count="${own.length}">${own.join('')}</numFmts>` : ''}<fonts count="2">${font('')}${font('<b/>')}</fonts><fills count="2"><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="gray125"/></fill></fills><borders count="1"><border/></borders><cellStyleXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs><cellXfs count="${uses.length}">${uses.join('')}</cellXfs><cellStyles count="1"><cellStyle name="Normal" xfId="0" builtinId="0"/></cellStyles></styleSheet>`
  }
}

function written({ rows, widths }: Grid, marks: Marks, styles: Styles): string {
  const cols = widths.map((width, at) => `<col min="${at + 1}" max="${at + 1}" width="${width}" customWidth="1"/>`).join('')
  const data = rows.map((cells, row) => {
    const inside = cells.map(({ column, text, bold }) => {
      const place = `${columnName(column)}${row + 1}`
      const number = numberOf(text, marks)
      if (number) return `<c r="${place}" s="${styles.of(number.format, bold)}"><v>${number.value}</v></c>`
      return `<c r="${place}" s="${styles.of('General', bold)}" t="inlineStr"><is><t xml:space="preserve">${plain(text.slice(0, MOST_LETTERS))}</t></is></c>`
    })
    return `<row r="${row + 1}">${inside.join('')}</row>`
  })
  return `${HEAD}<worksheet ${MAIN}>${cols ? `<cols>${cols}</cols>` : ''}<sheetData>${data.join('')}</sheetData></worksheet>`
}

export function workbookOf(sheets: readonly Sheet[]): Promise<Uint8Array<ArrayBuffer>> {
  const styles = new Styles()
  const marks = marksOf(sheets.flatMap(({ grid }) => grid.rows.flat().map(({ text }) => text)))
  const pages: Packed[] = sheets.map(({ grid }, at) => ({ name: `xl/worksheets/sheet${at + 1}.xml`, text: written(grid, marks, styles) }))
  const names = sheets.map(({ name }, at) => `<sheet name="${plain(name)}" sheetId="${at + 1}" r:id="rId${at + 1}"/>`).join('')
  const link = (id: number, type: string, target: string) => `<Relationship Id="rId${id}" Type="${OFFICE}/${type}" Target="${target}"/>`
  const links = [...sheets.map((_, at) => link(at + 1, 'worksheet', `worksheets/sheet${at + 1}.xml`)), link(sheets.length + 1, 'styles', 'styles.xml')].join('')
  const part = (name: string, kind: string) => `<Override PartName="/xl/${name}.xml" ContentType="${KIND}.${kind}+xml"/>`
  const kinds = [part('workbook', 'sheet.main'), part('styles', 'styles'), ...sheets.map((_, at) => part(`worksheets/sheet${at + 1}`, 'worksheet'))].join('')
  return zipOf([
    { name: '[Content_Types].xml', text: `${HEAD}<Types xmlns="${PACKAGE}/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/>${kinds}</Types>` },
    { name: '_rels/.rels', text: `${HEAD}<Relationships xmlns="${PACKAGE}/relationships">${link(1, 'officeDocument', 'xl/workbook.xml')}</Relationships>` },
    { name: 'xl/workbook.xml', text: `${HEAD}<workbook ${MAIN} xmlns:r="${OFFICE}"><sheets>${names}</sheets></workbook>` },
    { name: 'xl/_rels/workbook.xml.rels', text: `${HEAD}<Relationships xmlns="${PACKAGE}/relationships">${links}</Relationships>` },
    { name: 'xl/styles.xml', text: styles.written() },
    ...pages,
  ])
}
