export type Trouble = { level: 'error' | 'warning' | 'hint'; path: string; line: number; message: string; near: string }

const ERROR = /^(?:\.\/)?([^\s:()][^:()]*\.[A-Za-z0-9]+):(\d+): (.*)$/
const LOOSE = /^! (.*)$/
const AT = /^l\.(\d+) ?(.*)$/
const WARNING = /^(?:LaTeX|Package|Class|LaTeX3|pdfTeX)(?: ([\w-]+))? (?:Font )?[Ww]arning[^:]*: (.*)$/
const NAMELESS = /^(?:Package|Class) \S+ Error:\s*$/
const AGAIN = /^ ?==> Fatal error|not loadable: Metric \(TFM\) file or installed font not found/
const LINE = /on input line (\d+)/
const BOX = /^(Overfull|Underfull) \\([hv])box \((.*?)\).*?(?:at lines (\d+)|in alignment at lines (\d+)|detected at line (\d+))/
const FILE = /\(((?:\.\/|\/|[\w-])[^\s(){}"]*\.\w+)|\("([^"]+\.\w+)"|([()])/g
const MOST = 200

const isOwn = (path: string): boolean => !path.startsWith('/')
const plain = (path: string): string => path.replace(/^(?:\/w\/)?(?:\.\/)*/, '')

class Files {
  private readonly open: string[] = []

  read(row: string): void {
    for (const [, name, quoted, sign] of row.matchAll(FILE)) {
      if (sign === ')') this.open.pop()
      else this.open.push(plain(name ?? quoted ?? ''))
    }
  }

  get current(): string {
    return this.open.findLast((path) => path !== '' && isOwn(path)) ?? ''
  }
}

function whole(rows: readonly string[], at: number, first: string): string {
  if (!NAMELESS.test(first)) return first
  const more = rows.slice(at + 1, at + 6)
  const end = more.findIndex((row) => !row.startsWith('('))
  const said = more.slice(0, end < 0 ? more.length : end).map((row) => row.replace(/^\(\S*\)\s*/, ''))
  return [first.trim(), ...said].join(' ')
}

function errorAt(rows: readonly string[], at: number, path: string, line: number, first: string): Trouble {
  const message = whole(rows, at, first)
  for (const row of rows.slice(at + 1, at + 14)) {
    const found = AT.exec(row)
    if (found) return { level: 'error', path, line: line || Number(found[1]), message, near: (found[2] ?? '').slice(-80) }
  }
  return { level: 'error', path, line, message, near: '' }
}

function warningAt(rows: readonly string[], at: number, path: string, name: string, first: string): Trouble {
  let message = first
  for (const row of rows.slice(at + 1, at + 6)) {
    const more = name !== '' && row.startsWith(`(${name})`) ? row.slice(name.length + 2).trim() : ''
    if (more === '') break
    message += ` ${more}`
  }
  return { level: 'warning', path, line: Number(LINE.exec(message)?.[1] ?? 0), message: message.replace(/ ?on input line \d+\.?/, ''), near: '' }
}

function boxAt([, how = '', way, size, ...lines]: readonly string[], path: string): Trouble | null {
  if (how !== 'Overfull' || way !== 'h' || Number.parseFloat(size ?? '') < 5) return null
  return { level: 'hint', path, line: Number(lines.find(Boolean) ?? 0), message: `${how} (${size})`, near: '' }
}

function troubleAt(rows: readonly string[], at: number, files: Files): Trouble | null {
  const row = rows[at] ?? ''
  const error = ERROR.exec(row)
  if (error) return errorAt(rows, at, isOwn(error[1] ?? '') ? plain(error[1] ?? '') : files.current, isOwn(error[1] ?? '') ? Number(error[2]) : 0, error[3] ?? '')
  const loose = LOOSE.exec(row)
  if (loose) return errorAt(rows, at, files.current, 0, loose[1] ?? '')
  const warning = WARNING.exec(row)
  if (warning) return warningAt(rows, at, files.current, warning[1] ?? '', warning[2] ?? '')
  const box = BOX.exec(row)
  return box && boxAt(box, files.current)
}

export function troublesIn(log: string): Trouble[] {
  const rows = log.split('\n')
  const files = new Files()
  const seen = new Set<string>()
  const found: Trouble[] = []
  rows.forEach((row, at) => {
    const one = troubleAt(rows, at, files)
    if (one) {
      const key = `${one.level} ${one.path} ${one.line} ${one.message}`
      if (!seen.has(key) && found.length < MOST && !(AGAIN.test(one.message) && found.some(({ level }) => level === 'error'))) found.push(one)
      seen.add(key)
    } else files.read(row)
  })
  return found
}

export function troublesOf(helper: string, said: string): Trouble[] {
  const wrong = /^(ERROR|WARN(?:ING)?) - (.*)$/
  const rows = said.split('\n').flatMap((row): Trouble[] => {
    const found = wrong.exec(row)
    if (found) return [{ level: found[1] === 'ERROR' ? 'error' : 'warning', path: '', line: 0, message: found[2] ?? '', near: '' }]
    const place = /^(.*)---line (\d+) of file (.*)$/.exec(row)
    if (place) return [{ level: 'error', path: plain(place[3] ?? ''), line: Number(place[2]), message: place[1] ?? '', near: '' }]
    return []
  })
  return helper === 'makeindex' ? [] : rows.map((one) => ({ ...one, ...placed(one) }))
}

function placed({ message, path, line }: Trouble): { path: string; line: number } {
  const found = /'?([^\s']+\.bib)'?.*?line (\d+)/.exec(message)
  return found ? { path: plain((found[1] ?? '').replace(/^.*\/biber\//, '').replace(/_\d+\.utf8$/, '')), line: Number(found[2]) } : { path, line }
}
