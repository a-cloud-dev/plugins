import {
  escapeXml,
  packZip,
  parseXml,
  readZipText,
  unpackZip,
  writeZipText,
  type ZipEntries,
} from '@acloud/plugin-sdk'

export type SlideModel = {
  id: string
  title: string
  body: string
}

export type PptxPackage = {
  entries: ZipEntries
  slides: SlideModel[]
}

export function readPptx(bytes: Uint8Array): PptxPackage {
  let entries: ZipEntries = {}
  try {
    entries = unpackZip(bytes)
  } catch {
    entries = {}
  }

  const slidePaths = Object.keys(entries)
    .filter((k) => /^ppt\/slides\/slide\d+\.xml$/.test(k))
    .sort((a, b) => Number(a.replace(/\D+/g, '')) - Number(b.replace(/\D+/g, '')))

  if (slidePaths.length === 0) {
    return {
      entries,
      slides: [{ id: 's-1', title: 'Presentation Title', body: 'Add your key points here...' }],
    }
  }

  const slides: SlideModel[] = slidePaths.map((path, idx) => {
    const xmlStr = readZipText(entries, path)
    if (!xmlStr) return { id: `s-${idx + 1}`, title: `Slide ${idx + 1}`, body: '' }
    const doc = parseXml(xmlStr)
    const shapes = Array.from(doc.getElementsByTagNameNS('*', 'sp'))
    const textBlocks = shapes
      .map((sp) =>
        Array.from(sp.getElementsByTagNameNS('*', 'p'))
          .map((p) =>
            Array.from(p.getElementsByTagNameNS('*', 't'))
              .map((t) => t.textContent ?? '')
              .join(''),
          )
          .filter(Boolean)
          .join('\n'),
      )
      .filter(Boolean)
    return {
      id: `s-${idx + 1}`,
      title: textBlocks[0] ?? `Slide ${idx + 1}`,
      body: textBlocks.slice(1).join('\n\n'),
    }
  })

  return { entries, slides }
}

function slideXml(slide: SlideModel): string {
  const bodyParas = (slide.body || '')
    .split('\n')
    .map((line) => `<a:p><a:r><a:rPr lang="en-US" sz="2000"/><a:t>${escapeXml(line)}</a:t></a:r></a:p>`)
    .join('')
  return `<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:sld xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main">
  <p:cSld>
    <p:spTree>
      <p:nvGrpSpPr><p:cNvPr id="1" name=""/><p:cNvGrpSpPr/><p:nvPr/></p:nvGrpSpPr>
      <p:grpSpPr/>
      <p:sp>
        <p:nvSpPr><p:cNvPr id="2" name="Title"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr>
        <p:spPr><a:xfrm><a:off x="685800" y="457200"/><a:ext cx="10820400" cy="1143000"/></a:xfrm></p:spPr>
        <p:txBody><a:bodyPr/><a:lstStyle/><a:p><a:r><a:rPr lang="en-US" sz="4000" b="1"/><a:t>${escapeXml(slide.title)}</a:t></a:r></a:p></p:txBody>
      </p:sp>
      <p:sp>
        <p:nvSpPr><p:cNvPr id="3" name="Body"/><p:cNvSpPr/><p:nvPr/></p:nvSpPr>
        <p:spPr><a:xfrm><a:off x="685800" y="1828800"/><a:ext cx="10820400" cy="4343400"/></a:xfrm></p:spPr>
        <p:txBody><a:bodyPr/><a:lstStyle/>${bodyParas}</p:txBody>
      </p:sp>
    </p:spTree>
  </p:cSld>
</p:sld>`
}

export function writePptx(pkg: PptxPackage): Uint8Array {
  let entries: ZipEntries = { ...pkg.entries }

  for (const key of Object.keys(entries)) {
    if (/^ppt\/slides\/slide\d+\.xml$/.test(key)) {
      delete entries[key]
    }
  }

  const slideOverrides = pkg.slides
    .map(
      (_, i) =>
        `<Override PartName="/ppt/slides/slide${i + 1}.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.slide+xml"/>`,
    )
    .join('')

  entries = writeZipText(
    entries,
    '[Content_Types].xml',
    `<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/ppt/presentation.xml" ContentType="application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml"/>
  ${slideOverrides}
</Types>`,
  )

  entries = writeZipText(
    entries,
    '_rels/.rels',
    `<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="ppt/presentation.xml"/>
</Relationships>`,
  )

  const sldIds = pkg.slides
    .map((_, i) => `<p:sldId id="${256 + i}" r:id="rId${i + 1}"/>`)
    .join('')
  entries = writeZipText(
    entries,
    'ppt/presentation.xml',
    `<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<p:presentation xmlns:p="http://schemas.openxmlformats.org/presentationml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
  <p:sldIdLst>${sldIds}</p:sldIdLst>
  <p:sldSz cx="12192000" cy="6858000"/>
</p:presentation>`,
  )

  const rels = pkg.slides
    .map(
      (_, i) =>
        `<Relationship Id="rId${i + 1}" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/slide" Target="slides/slide${i + 1}.xml"/>`,
    )
    .join('')
  entries = writeZipText(
    entries,
    'ppt/_rels/presentation.xml.rels',
    `<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">${rels}</Relationships>`,
  )

  pkg.slides.forEach((slide, i) => {
    entries = writeZipText(entries, `ppt/slides/slide${i + 1}.xml`, slideXml(slide))
  })

  return packZip(entries)
}
