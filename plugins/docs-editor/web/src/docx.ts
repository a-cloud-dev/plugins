import {
  escapeXml,
  packZip,
  parseXml,
  readZipText,
  unpackZip,
  writeZipText,
  type ZipEntries,
} from '@acloud/plugin-sdk'

export type DocBlock = {
  id: string
  style: 'Normal' | 'Heading1' | 'Heading2' | 'Heading3'
  text: string
  bold?: boolean
  italic?: boolean
  underline?: boolean
  align?: 'left' | 'center' | 'right'
}

export type DocxPackage = {
  entries: ZipEntries
  blocks: DocBlock[]
}

const CONTENT_TYPES = `<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
</Types>`

const ROOT_RELS = `<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>
</Relationships>`

export function readDocx(bytes: Uint8Array): DocxPackage {
  let entries: ZipEntries = {}
  try {
    entries = unpackZip(bytes)
  } catch {
    entries = {}
  }
  const docXml = readZipText(entries, 'word/document.xml')
  if (!docXml) {
    return {
      entries,
      blocks: [{ id: 'b-1', style: 'Normal', text: '' }],
    }
  }
  const xml = parseXml(docXml)
  const paragraphs = Array.from(xml.getElementsByTagNameNS('*', 'p'))
  const blocks: DocBlock[] = paragraphs.map((p, idx) => {
    const pStyle = p.getElementsByTagNameNS('*', 'pStyle')[0]?.getAttribute('w:val') ?? 'Normal'
    const style: DocBlock['style'] =
      pStyle === 'Heading1' || pStyle === 'Heading2' || pStyle === 'Heading3' ? pStyle : 'Normal'
    const jc = p.getElementsByTagNameNS('*', 'jc')[0]?.getAttribute('w:val')
    const align: DocBlock['align'] = jc === 'center' || jc === 'right' ? jc : 'left'
    const texts = Array.from(p.getElementsByTagNameNS('*', 't')).map((t) => t.textContent ?? '')
    const bold = p.getElementsByTagNameNS('*', 'b').length > 0
    const italic = p.getElementsByTagNameNS('*', 'i').length > 0
    const underline = p.getElementsByTagNameNS('*', 'u').length > 0
    return { id: `b-${idx + 1}`, style, text: texts.join(''), bold, italic, underline, align }
  })
  return {
    entries,
    blocks: blocks.length > 0 ? blocks : [{ id: 'b-1', style: 'Normal', text: '' }],
  }
}

export function writeDocx(pkg: DocxPackage): Uint8Array {
  const body = pkg.blocks
    .map((b) => {
      const pPrParts: string[] = []
      if (b.style !== 'Normal') pPrParts.push(`<w:pStyle w:val="${b.style}"/>`)
      if (b.align && b.align !== 'left') pPrParts.push(`<w:jc w:val="${b.align}"/>`)
      const pPr = pPrParts.length ? `<w:pPr>${pPrParts.join('')}</w:pPr>` : ''
      const rPrParts: string[] = []
      if (b.bold) rPrParts.push('<w:b/>')
      if (b.italic) rPrParts.push('<w:i/>')
      if (b.underline) rPrParts.push('<w:u w:val="single"/>')
      const rPr = rPrParts.length ? `<w:rPr>${rPrParts.join('')}</w:rPr>` : ''
      return `<w:p>${pPr}<w:r>${rPr}<w:t xml:space="preserve">${escapeXml(b.text)}</w:t></w:r></w:p>`
    })
    .join('')

  const xml = `<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body>${body}<w:sectPr/></w:body>
</w:document>`

  let entries = { ...pkg.entries }
  if (!entries['[Content_Types].xml']) {
    entries = writeZipText(entries, '[Content_Types].xml', CONTENT_TYPES)
  }
  if (!entries['_rels/.rels']) {
    entries = writeZipText(entries, '_rels/.rels', ROOT_RELS)
  }
  entries = writeZipText(entries, 'word/document.xml', xml)
  return packZip(entries)
}
