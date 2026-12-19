export function parseBibEntries(text) {
  const entries = []
  let i = 0
  const n = text.length
  while (i < n) {
    const at = text.indexOf('@', i)
    if (at === -1) break
    let j = at + 1
    while (j < n && /[a-zA-Z]/.test(text[j])) j++
    const type = text.slice(at + 1, j).toLowerCase()
    while (j < n && /\s/.test(text[j])) j++
    const open = text[j]
    if (open !== '{' && open !== '(') {
      i = j + 1
      continue
    }
    const close = open === '{' ? '}' : ')'
    let depth = 1
    let k = j + 1
    while (k < n && depth > 0) {
      const ch = text[k]
      if (ch === '\\') { k += 2; continue }
      if (ch === open) depth++
      else if (ch === close) depth--
      k++
    }
    const body = text.slice(j + 1, k - 1)
    i = k
    if (type === 'comment' || type === 'preamble' || type === 'string') continue
    const comma = body.indexOf(',')
    if (comma === -1) continue
    const key = body.slice(0, comma).trim()
    const fields = parseFields(body.slice(comma + 1))
    if (key) entries.push({ type, key, fields })
  }
  return entries
}

function parseFields(raw) {
  const fields = {}
  let i = 0
  const n = raw.length
  while (i < n) {
    while (i < n && /[\s,]/.test(raw[i])) i++
    const nameStart = i
    while (i < n && /[a-zA-Z0-9_-]/.test(raw[i])) i++
    const name = raw.slice(nameStart, i).toLowerCase()
    if (!name) break
    while (i < n && /\s/.test(raw[i])) i++
    if (raw[i] !== '=') {
      while (i < n && raw[i] !== ',') i++
      continue
    }
    i++
    while (i < n && /\s/.test(raw[i])) i++
    let value = ''
    if (raw[i] === '{') {
      let depth = 1
      const start = ++i
      while (i < n && depth > 0) {
        if (raw[i] === '\\') { i += 2; continue }
        if (raw[i] === '{') depth++
        else if (raw[i] === '}') depth--
        i++
      }
      value = raw.slice(start, i - 1)
    } else if (raw[i] === '"') {
      const start = ++i
      while (i < n && raw[i] !== '"') {
        if (raw[i] === '\\') { i += 2; continue }
        i++
      }
      value = raw.slice(start, i)
      i++
    } else {
      const start = i
      while (i < n && raw[i] !== ',') i++
      value = raw.slice(start, i).trim()
    }
    fields[name] = value.replace(/\s+/g, ' ').trim()
  }
  return fields
}

function stripBraces(value) {
  return (value || '').replace(/[{}]/g, '').trim()
}

function splitAuthors(raw) {
  if (!raw) return []
  return raw.split(/\s+and\s+/i).map(part => {
    const clean = stripBraces(part)
    if (clean.includes(',')) {
      const [last, first] = clean.split(',').map(s => s.trim())
      return { first: first || '', last: last || clean }
    }
    const words = clean.split(/\s+/)
    if (words.length === 1) return { first: '', last: words[0] }
    return { first: words.slice(0, -1).join(' '), last: words[words.length - 1] }
  })
}

function formatAuthors(raw, abbr) {
  const list = splitAuthors(raw)
  if (!list.length) return ''
  const formatted = list.map(person => {
    if (!person.first) return person.last
    if (!abbr) return `${person.first} ${person.last}`
    const initials = person.first.split(/\s+/).filter(Boolean).map(w => w[0].toUpperCase() + '.').join(' ')
    return `${initials} ${person.last}`
  })
  if (formatted.length === 1) return formatted[0]
  if (formatted.length === 2) return `${formatted[0]} and ${formatted[1]}`
  return `${formatted.slice(0, -1).join(', ')}, and ${formatted[formatted.length - 1]}`
}

function alphaLabel(entry, counts) {
  const authors = splitAuthors(entry.fields.author || entry.fields.editor)
  let letters = 'Ref'
  if (authors.length === 1) letters = authors[0].last.replace(/[^A-Za-z]/g, '').slice(0, 3) || 'Ref'
  else if (authors.length > 1) letters = authors.slice(0, 3).map(a => a.last.replace(/[^A-Za-z]/g, '')[0] || '').join('') + (authors.length > 3 ? '+' : '')
  const year = (entry.fields.year || '').replace(/[^0-9]/g, '').slice(-2)
  const base = letters + year
  const seen = counts.get(base) || 0
  counts.set(base, seen + 1)
  return seen === 0 ? base : base + String.fromCharCode(96 + seen)
}

function formatEntry(entry, style) {
  const f = entry.fields
  const abbr = style === 'abbrv' || style === 'ieee'
  const parts = []
  const author = formatAuthors(f.author || f.editor, abbr)
  if (author) parts.push(author + '.')
  if (f.title) parts.push(entry.type === 'book' ? `\\emph{${f.title}}.` : `${f.title}.`)
  if (f.journal) {
    let venue = `\\emph{${f.journal}}`
    if (f.volume) venue += `, ${f.volume}${f.number ? `(${f.number})` : ''}`
    if (f.pages) venue += `:${f.pages}`
    if (f.year) venue += `, ${f.year}`
    parts.push(venue + '.')
  } else if (f.booktitle) {
    let venue = `In \\emph{${f.booktitle}}`
    if (f.pages) venue += `, pages ${f.pages}`
    if (f.year) venue += `, ${f.year}`
    parts.push(venue + '.')
  } else if (f.publisher || f.school || f.institution) {
    const pub = f.publisher || f.school || f.institution
    parts.push(`${pub}${f.year ? `, ${f.year}` : ''}.`)
  } else if (f.year) {
    parts.push(`${f.year}.`)
  }
  if (f.doi) parts.push(`DOI: ${f.doi}.`)
  else if (f.url) parts.push(`${f.url}.`)
  return parts.join(' ')
}

export function buildBibliography(auxText, sources) {
  if (!auxText) return null
  const bibData = []
  for (const m of auxText.matchAll(/\\bibdata\{([^{}]+)\}/g)) {
    for (const item of m[1].split(',')) {
      const name = item.trim()
      if (name) bibData.push(name.endsWith('.bib') ? name : name + '.bib')
    }
  }
  if (!bibData.length) return null

  const styleMatch = auxText.match(/\\bibstyle\{([^{}]+)\}/)
  const style = (styleMatch?.[1] || 'plain').trim().toLowerCase()

  const cited = []
  let citeAll = false
  for (const m of auxText.matchAll(/\\citation\{([^{}]+)\}/g)) {
    for (const key of m[1].split(',')) {
      const trimmed = key.trim()
      if (trimmed === '*') citeAll = true
      else if (trimmed && !cited.includes(trimmed)) cited.push(trimmed)
    }
  }
  if (!cited.length && !citeAll) return null

  const byKey = new Map()
  const allEntries = []
  for (const [path, text] of sources) {
    const matchesTarget = bibData.some(name => path === name || path.endsWith('/' + name))
    if (!matchesTarget && !path.toLowerCase().endsWith('.bib')) continue
    for (const entry of parseBibEntries(text)) {
      if (!byKey.has(entry.key)) {
        byKey.set(entry.key, entry)
        allEntries.push(entry)
      }
    }
  }

  let selected = citeAll
    ? allEntries
    : cited.map(key => byKey.get(key)).filter(Boolean)

  if (!selected.length) return null

  if (style === 'plain' || style === 'alpha' || style === 'abbrv') {
    selected = [...selected].sort((a, b) => {
      const aAuth = splitAuthors(a.fields.author || a.fields.editor)[0]?.last || a.key
      const bAuth = splitAuthors(b.fields.author || b.fields.editor)[0]?.last || b.key
      const cmp = aAuth.localeCompare(bAuth)
      if (cmp !== 0) return cmp
      return (a.fields.year || '').localeCompare(b.fields.year || '')
    })
  }

  const labelCounts = new Map()
  const isAlpha = style === 'alpha'
  const widest = isAlpha ? 'MMM99' : String(selected.length)
  const lines = [`\\begin{thebibliography}{${widest}}`, '']
  for (const entry of selected) {
    const opt = isAlpha ? `[${alphaLabel(entry, labelCounts)}]` : ''
    lines.push(`\\bibitem${opt}{${entry.key}}`)
    lines.push(formatEntry(entry, style))
    lines.push('')
  }
  lines.push('\\end{thebibliography}', '')
  return lines.join('\n')
}
