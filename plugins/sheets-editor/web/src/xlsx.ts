import {
  escapeXml,
  packZip,
  parseXml,
  readZipText,
  unpackZip,
  writeZipText,
  type ZipEntries,
} from '@acloud/plugin-sdk'

export type SheetData = {
  name: string
  path: string
  cells: Record<string, string>
}

export type XlsxPackage = {
  entries: ZipEntries
  sheets: SheetData[]
}

export function colLabel(index: number): string {
  let n = index + 1
  let out = ''
  while (n > 0) {
    const rem = (n - 1) % 26
    out = String.fromCharCode(65 + rem) + out
    n = Math.floor((n - 1) / 26)
  }
  return out
}

export function colIndex(label: string): number {
  let idx = 0
  for (const ch of label.toUpperCase()) {
    idx = idx * 26 + (ch.charCodeAt(0) - 64)
  }
  return idx - 1
}

export function cellId(row: number, col: number): string {
  return `${colLabel(col)}${row + 1}`
}

function parseRef(ref: string): { row: number; col: number } | null {
  const m = /^([A-Z]+)(\d+)$/i.exec(ref.trim())
  if (!m) return null
  return { col: colIndex(m[1]), row: Number(m[2]) - 1 }
}

function expandRange(range: string): string[] {
  const [startRef, endRef] = range.split(':')
  const a = parseRef(startRef)
  const b = parseRef(endRef)
  if (!a || !b) return []
  const refs: string[] = []
  for (let r = Math.min(a.row, b.row); r <= Math.max(a.row, b.row); r += 1) {
    for (let c = Math.min(a.col, b.col); c <= Math.max(a.col, b.col); c += 1) {
      refs.push(cellId(r, c))
    }
  }
  return refs
}

export function evaluateCell(ref: string, cells: Record<string, string>, depth = 0): string {
  const raw = cells[ref] ?? ''
  if (!raw.startsWith('=')) return raw
  if (depth > 16) return '#REF!'
  const expr = raw.slice(1).trim()
  const fnMatch = /^(SUM|AVERAGE|AVG|MIN|MAX|COUNT)\(([^)]+)\)$/i.exec(expr)
  if (fnMatch) {
    const fn = fnMatch[1].toUpperCase()
    const args = fnMatch[2].split(',').flatMap((part) => (part.includes(':') ? expandRange(part.trim()) : [part.trim()]))
    const nums = args
      .map((item) => {
        const val = /^[A-Z]+\d+$/i.test(item) ? evaluateCell(item.toUpperCase(), cells, depth + 1) : item
        return Number(val)
      })
      .filter((n) => Number.isFinite(n))
    if (fn === 'COUNT') return String(nums.length)
    if (nums.length === 0) return '0'
    if (fn === 'SUM') return String(nums.reduce((a, b) => a + b, 0))
    if (fn === 'AVERAGE' || fn === 'AVG') return String(Number((nums.reduce((a, b) => a + b, 0) / nums.length).toFixed(4)))
    if (fn === 'MIN') return String(Math.min(...nums))
    if (fn === 'MAX') return String(Math.max(...nums))
  }
  const substituted = expr.replace(/\b([A-Z]+\d+)\b/gi, (match) => {
    const num = Number(evaluateCell(match.toUpperCase(), cells, depth + 1))
    return Number.isFinite(num) ? String(num) : '0'
  })
  if (!/^[\d+\-*/().\s]+$/.test(substituted)) return '#ERR'
  try {
    const result = Function(`"use strict"; return (${substituted})`)() as unknown
    return typeof result === 'number' && Number.isFinite(result) ? String(Number(result.toFixed(6))) : '#ERR'
  } catch {
    return '#ERR'
  }
}

export function readXlsx(bytes: Uint8Array): XlsxPackage {
  let entries: ZipEntries = {}
  try {
    entries = unpackZip(bytes)
  } catch {
    entries = {}
  }

  const sharedStrings: string[] = []
  const sstXml = readZipText(entries, 'xl/sharedStrings.xml')
  if (sstXml) {
    const doc = parseXml(sstXml)
    for (const si of Array.from(doc.getElementsByTagNameNS('*', 'si'))) {
      const text = Array.from(si.getElementsByTagNameNS('*', 't'))
        .map((t) => t.textContent ?? '')
        .join('')
      sharedStrings.push(text)
    }
  }

  const sheetNames: string[] = []
  const wbXml = readZipText(entries, 'xl/workbook.xml')
  if (wbXml) {
    const doc = parseXml(wbXml)
    for (const sh of Array.from(doc.getElementsByTagNameNS('*', 'sheet'))) {
      sheetNames.push(sh.getAttribute('name') ?? `Sheet${sheetNames.length + 1}`)
    }
  }

  const sheetPaths = Object.keys(entries)
    .filter((k) => /^xl\/worksheets\/sheet\d+\.xml$/.test(k))
    .sort((a, b) => Number(a.replace(/\D+/g, '')) - Number(b.replace(/\D+/g, '')))

  if (sheetPaths.length === 0) {
    return {
      entries,
      sheets: [{ name: 'Sheet1', path: 'xl/worksheets/sheet1.xml', cells: {} }],
    }
  }

  const sheets: SheetData[] = sheetPaths.map((path, idx) => {
    const cells: Record<string, string> = {}
    const xmlStr = readZipText(entries, path)
    if (xmlStr) {
      const doc = parseXml(xmlStr)
      for (const c of Array.from(doc.getElementsByTagNameNS('*', 'c'))) {
        const ref = c.getAttribute('r')
        if (!ref) continue
        const formula = c.getElementsByTagNameNS('*', 'f')[0]?.textContent
        if (formula) {
          cells[ref] = `=${formula}`
          continue
        }
        const t = c.getAttribute('t')
        const v = c.getElementsByTagNameNS('*', 'v')[0]?.textContent ?? ''
        if (t === 's') {
          cells[ref] = sharedStrings[Number(v)] ?? ''
        } else if (t === 'inlineStr') {
          cells[ref] = Array.from(c.getElementsByTagNameNS('*', 't'))
            .map((node) => node.textContent ?? '')
            .join('')
        } else {
          cells[ref] = v
        }
      }
    }
    return { name: sheetNames[idx] ?? `Sheet${idx + 1}`, path, cells }
  })

  return { entries, sheets }
}

export function writeXlsx(pkg: XlsxPackage): Uint8Array {
  let entries: ZipEntries = { ...pkg.entries }

  const sheetOverrides = pkg.sheets
    .map(
      (s) =>
        `<Override PartName="/${s.path}" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>`,
    )
    .join('')

  entries = writeZipText(
    entries,
    '[Content_Types].xml',
    `<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>
  ${sheetOverrides}
</Types>`,
  )

  entries = writeZipText(
    entries,
    '_rels/.rels',
    `<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/>
</Relationships>`,
  )

  const sheetNodes = pkg.sheets
    .map(
      (s, i) =>
        `<sheet name="${escapeXml(s.name)}" sheetId="${i + 1}" r:id="rId${i + 1}"/>`,
    )
    .join('')
  entries = writeZipText(
    entries,
    'xl/workbook.xml',
    `<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
  <sheets>${sheetNodes}</sheets>
</workbook>`,
  )

  const relNodes = pkg.sheets
    .map(
      (s, i) =>
        `<Relationship Id="rId${i + 1}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="${s.path.replace(/^xl\//, '')}"/>`,
    )
    .join('')
  entries = writeZipText(
    entries,
    'xl/_rels/workbook.xml.rels',
    `<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">${relNodes}</Relationships>`,
  )

  for (const sheet of pkg.sheets) {
    const rowsMap = new Map<number, Array<{ ref: string; col: number; raw: string }>>()
    for (const [ref, raw] of Object.entries(sheet.cells)) {
      if (!raw) continue
      const parsed = parseRef(ref)
      if (!parsed) continue
      const list = rowsMap.get(parsed.row) ?? []
      list.push({ ref, col: parsed.col, raw })
      rowsMap.set(parsed.row, list)
    }
    const rowXml = Array.from(rowsMap.entries())
      .sort((a, b) => a[0] - b[0])
      .map(([rowIdx, list]) => {
        list.sort((a, b) => a.col - b.col)
        const cellsXml = list
          .map(({ ref, raw }) => {
            if (raw.startsWith('=')) {
              const val = evaluateCell(ref, sheet.cells)
              return `<c r="${ref}"><f>${escapeXml(raw.slice(1))}</f><v>${escapeXml(val)}</v></c>`
            }
            if (raw.trim() !== '' && Number.isFinite(Number(raw))) {
              return `<c r="${ref}"><v>${escapeXml(raw.trim())}</v></c>`
            }
            return `<c r="${ref}" t="inlineStr"><is><t>${escapeXml(raw)}</t></is></c>`
          })
          .join('')
        return `<row r="${rowIdx + 1}">${cellsXml}</row>`
      })
      .join('')
    entries = writeZipText(
      entries,
      sheet.path,
      `<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData>${rowXml}</sheetData></worksheet>`,
    )
  }

  return packZip(entries)
}
