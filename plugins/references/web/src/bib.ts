export type Field = { name: string; value: string; start: number; end: number }
export type Entry = {
  type: string
  key: string
  start: number
  end: number
  keyStart: number
  keyEnd: number
  fields: Field[]
}
export type Library = { entries: Entry[]; issues: string[] }

function closing(source: string, start: number, opener: string): number {
  let depth = 1
  let quoted = false
  let braces = 0
  for (let i = start + 1; i < source.length; i++) {
    const c = source[i]
    if (c === '\\') { i++; continue }
    if (opener === '{') {
      if (c === '{') depth++
      if (c === '}') { depth--; if (depth === 0) return i }
    } else {
      if (c === '"' && braces === 0) quoted = !quoted
      if (c === '{') braces++
      if (c === '}') braces--
      if (c === ')' && !quoted && braces === 0) return i
    }
  }
  return -1
}

function valueEnd(source: string, start: number, limit: number): number {
  let depth = 0
  let quoted = false
  let i = start
  for (; i < limit; i++) {
    const c = source[i]
    if (c === '\\') { i++; continue }
    if (c === '"' && depth === 0) quoted = !quoted
    if (c === '{') depth++
    if (c === '}') depth--
    if (c === ',' && depth === 0 && !quoted) break
  }
  while (i > start && /\s/.test(source[i - 1])) i--
  return i
}

export function parse(source: string): Library {
  const entries: Entry[] = []
  const issues: string[] = []
  const pattern = /@([a-zA-Z]+)\s*([{(])/g
  let match: RegExpExecArray | null
  const keys = new Set<string>()
  while ((match = pattern.exec(source))) {
    const lineStart = source.lastIndexOf('\n', match.index) + 1
    if (source.slice(lineStart, match.index).includes('%')) continue
    const open = pattern.lastIndex - 1
    const end = closing(source, open, match[2])
    if (end < 0) { issues.push('Unclosed entry near line ' + source.slice(0, match.index).split('\n').length); break }
    pattern.lastIndex = end + 1
    const type = match[1].toLowerCase()
    if (['comment', 'preamble', 'string'].includes(type)) continue
    const keyMatch = /^\s*([^\s,{}()]+)\s*,/.exec(source.slice(open + 1, end))
    if (!keyMatch) { issues.push('Missing citation key or comma near line ' + source.slice(0, match.index).split('\n').length); continue }
    const key = keyMatch[1]
    const keyStart = open + 1 + keyMatch[0].indexOf(key)
    if (keys.has(key)) issues.push('Duplicate citation key: ' + key)
    keys.add(key)
    const fields: Field[] = []
    let pos = open + 1 + keyMatch[0].length
    while (pos < end) {
      while (pos < end && /[\s,]/.test(source[pos])) pos++
      if (pos >= end) break
      const field = /^([\w-]+)\s*=\s*/.exec(source.slice(pos, end))
      if (!field) { issues.push('Unrecognized field in ' + key); break }
      const start = pos + field[0].length
      const stop = valueEnd(source, start, end)
      fields.push({ name: field[1].toLowerCase(), value: source.slice(start, stop), start, end: stop })
      pos = stop
      while (pos < end && /\s/.test(source[pos])) pos++
      if (pos < end && source[pos] !== ',') { issues.push('Missing field separator in ' + key); break }
    }
    const required = type === 'book' ? ['title', 'year'] : ['article', 'inproceedings', 'incollection'].includes(type) ? ['title', 'year'] : ['title']
    for (const name of required) if (!fields.some(f => f.name === name && plain(f.value))) issues.push(key + ': missing ' + name)
    entries.push({ type, key, start: match.index, end: end + 1, keyStart, keyEnd: keyStart + key.length, fields })
  }
  return { entries, issues }
}

export function plain(value: string): string {
  const trimmed = value.trim()
  if ((trimmed.startsWith('{') && trimmed.endsWith('}')) || (trimmed.startsWith('"') && trimmed.endsWith('"'))) {
    return trimmed.slice(1, -1)
  }
  return trimmed
}

export function fieldValue(entry: Entry, name: string): string {
  return plain(entry.fields.find(f => f.name === name)?.value ?? '')
}

export function updateField(source: string, entry: Entry, name: string, value: string): string {
  const field = entry.fields.find(f => f.name === name)
  const encoded = '{' + value + '}'
  if (field) return source.slice(0, field.start) + encoded + source.slice(field.end)
  const at = source.indexOf(',', entry.keyEnd) + 1
  const newline = source.includes('\r\n') ? '\r\n' : '\n'
  return source.slice(0, at) + newline + '  ' + name + ' = ' + encoded + ',' + source.slice(at)
}

export function updateKey(source: string, entry: Entry, key: string): string {
  return source.slice(0, entry.keyStart) + key + source.slice(entry.keyEnd)
}

export function newEntry(key: string, type: string, title: string, author: string, year: string): string {
  return '@' + type + '{' + key + ',\n  title = {' + title + '},\n  author = {' + author + '},\n  year = {' + year + '}\n}'
}

export function balancedBraces(value: string): boolean {
  let depth = 0
  for (let i = 0; i < value.length; i++) {
    if (value[i] === '\\') { if (i + 1 >= value.length) return false; i++; continue }
    if (value[i] === '{') depth++
    if (value[i] === '}' && --depth < 0) return false
  }
  return depth === 0
}
