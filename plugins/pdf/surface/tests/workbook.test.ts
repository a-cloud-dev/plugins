import { expect, test } from 'vitest'
import { columnName, workbookOf } from '../core/workbook.ts'
import { zipOf } from '../core/zip.ts'

async function unpacked(zip: Uint8Array): Promise<Map<string, string>> {
  const view = new DataView(zip.buffer)
  const files = new Map<string, string>()
  for (let at = 0; view.getUint32(at, true) === 0x04034b50;) {
    const [size, name] = [view.getUint32(at + 18, true), view.getUint16(at + 26, true)]
    const start = at + 30 + name
    const plain = new Blob([zip.slice(start, start + size)]).stream().pipeThrough(new DecompressionStream('deflate-raw'))
    files.set(new TextDecoder().decode(zip.slice(at + 30, start)), await new Response(plain).text())
    at = start + size
  }
  return files
}

test('numbers can be counted on, words are words, also when they look like a formula or markup', async () => {
  const cell = (column: number, text: string, bold = false) => ({ column, text, bold })
  const grid = { rows: [[cell(0, 'Work', true), cell(1, 'Cost', true)], [cell(0, '=1+1 <b>&'), cell(1, '1,250.50')]], widths: [12, 9] }
  const files = await unpacked(await workbookOf([{ name: 'Page 1', grid }]))
  const sheet = files.get('xl/worksheets/sheet1.xml')

  expect([...files.keys()]).toEqual(['[Content_Types].xml', '_rels/.rels', 'xl/workbook.xml', 'xl/_rels/workbook.xml.rels', 'xl/styles.xml', 'xl/worksheets/sheet1.xml'])
  expect(sheet).toContain('<c r="B2" s="2"><v>1250.5</v></c>')
  expect(sheet).toContain('t="inlineStr"><is><t xml:space="preserve">=1+1 &lt;b&gt;&amp;</t></is></c>')
  expect(files.get('xl/styles.xml')).toContain('formatCode="#,##0.00"')
})

test('the check sum is the one every program expects', async () => {
  const zip = await zipOf([{ name: 'a', text: '123456789' }])

  expect(new DataView(zip.buffer).getUint32(14, true)).toBe(0xcbf43926)
})

test('columns go on after Z', () => {
  expect([0, 25, 26, 701, 702].map(columnName)).toEqual(['A', 'Z', 'AA', 'ZZ', 'AAA'])
})
