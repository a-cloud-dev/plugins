import { Ahead, pairsIn } from '../editor/ahead.ts'
type Span = { from: number; to: number }
type Inner = Span & { inner: [number, number] }

export type Style = 'bold' | 'italic' | 'code' | 'under' | 'caps' | 'plain' | 'link'
export type Chip = 'cite' | 'ref' | 'label' | 'input' | 'web'
export type Part =
  | (Inner & { kind: 'heading'; level: number })
  | (Inner & { kind: 'mark'; style: Style })
  | (Inner & { kind: 'caption' })
  | (Inner & { kind: 'note' })
  | (Span & { kind: 'formula'; body: string; isBlock: boolean })
  | (Span & { kind: 'item'; depth: number; number: number | null })
  | (Span & { kind: 'picture'; path: string })
  | (Span & { kind: 'table' })
  | (Span & { kind: 'chip'; of: Chip; value: string })
  | (Span & { kind: 'sign'; shown: string })
  | (Span & { kind: 'frame'; name: string; opens: boolean })
  | (Span & { kind: 'aside' })
  | (Span & { kind: 'comment' })
  | (Span & { kind: 'front' })

const HEADINGS: Record<string, number> = { title: 0, part: 1, chapter: 1, section: 2, subsection: 3, subsubsection: 4, paragraph: 5, subparagraph: 5, frametitle: 3 }
const STYLES: Record<string, Style> = { textbf: 'bold', textit: 'italic', emph: 'italic', alert: 'bold', textsl: 'italic', texttt: 'code', underline: 'under', textsc: 'caps', textrm: 'plain', textsf: 'plain', enquote: 'plain', mbox: 'plain' }
const CHIPS: Record<string, Chip> = { label: 'label', input: 'input', include: 'input', url: 'web', href: 'web' }
const MATHS = /^(equation|align|gather|multline|eqnarray|displaymath|math|flalign|alignat)\*?$/
const RAW = /^(verbatim|lstlisting|minted|comment|filecontents|tikzpicture|Verbatim)\*?$/
const LISTS = /^(itemize|enumerate|description)$/
const TABLES = /^(tabular|tabularx|tabulary)\*?$/
const SIGNS: Record<string, string> = { '%': '%', '&': '&', $: '$', '#': '#', _: '_', '{': '{', '}': '}', ' ': ' ', ',': '\u2009', dots: '…', ldots: '…', textendash: '–', textemdash: '—', LaTeX: 'LaTeX', TeX: 'TeX', ss: 'ß', S: '§', textbackslash: '\\', '-': '', newline: '↵', '\\': '↵' }
const ASIDES = new Set(['centering', 'noindent', 'maketitle', 'titlepage', 'pause', 'tableofcontents', 'newpage', 'clearpage', 'bigskip', 'medskip', 'smallskip', 'appendix', 'printbibliography', 'toprule', 'hline', 'raggedright', 'small', 'par'])
const HIDDEN = /^(selectlanguage|vspace|hspace|bibliographystyle|pagestyle|thispagestyle|setcounter|addtocounter|setlength|addtolength)$/
const NAME = /[A-Za-z@]+\*?|[^A-Za-z@]/y
const DASH = /---|--|``|''/y

const MOST_IN_GROUP = 20_000

type Open = { name: string; count: number; list: Open | null; depth: number }

class Reader {
  readonly parts: Part[] = []
  private readonly source: string
  private readonly open: Open[] = []
  private readonly ahead: Ahead
  private readonly pairs: ReadonlyMap<number, number>
  private at = 0

  constructor(source: string) {
    this.source = source
    this.ahead = new Ahead(source)
    this.pairs = pairsIn(source)
  }

  all(): Part[] {
    const start = /^[^%\n]*\\begin\{document\}/m.exec(this.source)
    if (start) {
      this.at = start.index + start[0].length
      this.parts.push({ kind: 'front', from: 0, to: this.at })
    }
    while (this.at < this.source.length) this.step()
    return this.parts
  }

  private step(): void {
    const { source, at } = this
    const sign = source[at]
    if (sign === '\\') this.command()
    else if (sign === '%') {
      this.at = this.lineEnd(at)
      this.parts.push({ kind: 'comment', from: at, to: this.at })
    } else if (sign === '$') this.maths(source.startsWith('$$', at) ? '$$' : '$')
    else if (sign === '~') this.sign(1, '\u00a0')
    else if (sign === '-' || sign === '`' || sign === "'") this.dash()
    else this.at += 1
  }

  private lineEnd(from: number): number {
    return this.ahead.end('\n', from)
  }

  private sign(length: number, shown: string): void {
    this.parts.push({ kind: 'sign', from: this.at, to: this.at + length, shown })
    this.at += length
  }

  private dash(): void {
    DASH.lastIndex = this.at
    const [found = ''] = DASH.exec(this.source) ?? []
    if (found === '') this.at += 1
    else this.sign(found.length, { '---': '—', '--': '–', '``': '“', "''": '”' }[found] ?? found)
  }

  private maths(fence: string): void {
    const from = this.at + fence.length
    const end = this.closes(from, fence)
    if (end < 0) this.at = from
    else this.formula(from, end, end + fence.length, fence === '$$')
  }

  private closes(from: number, fence: string): number {
    const most = this.ahead.end('\n\n', from)
    for (let at = from; at < most; at += 1) {
      if (this.source.startsWith(fence, at) && at > from) return at
      if (this.source[at] === '\\') at += 1
    }
    return -1
  }

  private formula(from: number, end: number, to: number, isBlock: boolean): void {
    this.parts.push({ kind: 'formula', from: this.at, to, body: this.source.slice(from, end), isBlock })
    this.at = to
  }

  private command(): void {
    const from = this.at
    NAME.lastIndex = from + 1
    const [name = ''] = NAME.exec(this.source) ?? []
    const after = from + 1 + name.length
    const plain = name.replace(/\*$/, '')
    if (name === '(' || name === '[') return this.fenced(after, name === '(' ? '\\)' : '\\]')
    if (name === 'begin') return this.begin(from, after)
    if (name === 'end') return this.end(from, after)
    if (name === 'item') return this.item(from, after)
    if (plain === 'verb') return void (this.at = Math.max(after + 1, this.ahead.find(this.source[after] ?? '\n', after + 1) + 1))
    if (plain in SIGNS) return this.sign(after - from, SIGNS[plain] ?? '')
    if (ASIDES.has(plain)) {
      this.parts.push({ kind: 'aside', from, to: after })
      return void (this.at = after)
    }
    this.withArgument(plain, from, after)
  }

  private fenced(from: number, fence: string): void {
    const end = this.ahead.find(fence, from)
    if (end < 0) this.at = from
    else this.formula(from, end, end + fence.length, fence === '\\]')
  }

  private withArgument(name: string, from: number, after: number): void {
    const inner = this.argument(after)
    if (!inner) return void (this.at = after)
    if (HIDDEN.test(name)) return this.hidden(from, inner[1] + 1)
    const whole = { from, to: inner[1] + 1, inner }
    const value = this.source.slice(...inner)
    this.at = whole.to
    const words = name === 'href' ? this.argument(whole.to) : null
    if (words) {
      this.parts.push({ kind: 'mark', style: 'link', from, to: words[1] + 1, inner: words })
      return void (this.at = words[0])
    }
    const style = STYLES[name]
    const level = HEADINGS[name]
    if (level !== undefined) this.parts.push({ kind: 'heading', level, ...whole })
    else if (style) this.parts.push({ kind: 'mark', style, ...whole })
    else if (name === 'caption') this.parts.push({ kind: 'caption', ...whole })
    else if (name === 'footnote') this.parts.push({ kind: 'note', ...whole })
    else if (name === 'includegraphics') return void this.parts.push({ kind: 'picture', from, to: whole.to, path: value.trim() })
    else {
      const of = CHIPS[name] ?? (/cite/i.test(name) ? 'cite' : /ref$/i.test(name) ? 'ref' : null)
      if (of) this.parts.push({ kind: 'chip', from, to: whole.to, of, value })
      else this.at = after
      return
    }
    this.at = inner[0]
  }

  private hidden(from: number, to: number): void {
    const more = /^(?:\{[^{}\n]*\})/.exec(this.source.slice(to, to + 200))?.[0].length ?? 0
    this.at = to + more
    this.parts.push({ kind: 'aside', from, to: this.at })
  }

  private argument(from: number): [number, number] | null {
    let at = from + this.steps(from)
    for (let turn = 0; turn < 3 && this.source[at] === '['; turn += 1) {
      const end = this.ahead.find(']', at)
      if (end < 0) return null
      at = end + 1
    }
    if (this.source[at] !== '{') return null
    const end = this.pairs.get(at)
    return end === undefined ? null : [at + 1, end]
  }

  private steps(from: number): number {
    return this.source[from] === '<' ? (/^<[^<>\n]{1,40}>/.exec(this.source.slice(from, from + 42))?.[0].length ?? 0) : 0
  }

  private begin(from: number, after: number): void {
    const inner = this.argument(after)
    if (!inner) return void (this.at = after)
    const name = this.source.slice(...inner)
    const end = this.ahead.find(`\\end{${name}}`, inner[1])
    const to = end < 0 ? -1 : end + name.length + 6
    this.at = inner[1] + 1
    if (to >= 0 && (MATHS.test(name) || RAW.test(name) || TABLES.test(name))) {
      if (MATHS.test(name)) this.parts.push({ kind: 'formula', from, to, body: this.source.slice(from, to), isBlock: true })
      if (TABLES.test(name)) this.parts.push({ kind: 'table', from, to })
      return void (this.at = to)
    }
    const { list = null, depth = 0 } = this.open.at(-1) ?? {}
    const own: Open = { name, count: 0, list, depth }
    if (LISTS.test(name)) (own.list = own, own.depth += 1)
    this.open.push(own)
    this.at += this.steps(this.at)
    while (this.source[this.at] === '[') {
      const close = this.ahead.find(']', this.at)
      if (close < 0 || close > this.lineEnd(this.at)) break
      this.at = close + 1
    }
    this.parts.push({ kind: 'frame', from, to: this.at, name, opens: true })
    const title = /^(frame|block|alertblock|exampleblock)$/.test(name) && this.source[this.at] === '{' ? this.pairs.get(this.at) : undefined
    if (title === undefined) return
    this.parts.push({ kind: 'heading', level: name === 'frame' ? 3 : 4, from: this.at, to: title + 1, inner: [this.at + 1, title] })
    this.at += 1
  }

  private end(from: number, after: number): void {
    const inner = this.argument(after)
    if (!inner) return void (this.at = after)
    const name = this.source.slice(...inner)
    if (this.open.at(-1)?.name === name) this.open.pop()
    this.at = inner[1] + 1
    this.parts.push({ kind: 'frame', from, to: this.at, name, opens: false })
  }

  private item(from: number, after: number): void {
    const { list: own = null, depth = 0 } = this.open.at(-1) ?? {}
    this.at = after + this.steps(after)
    if (this.source[this.at] === ' ') this.at += 1
    if (own) own.count += 1
    this.parts.push({ kind: 'item', from, to: this.at, depth: Math.max(1, depth), number: own?.name === 'enumerate' ? own.count : null })
  }
}

export function closing(source: string, from: number): number {
  const last = Math.min(source.length, from + MOST_IN_GROUP)
  let depth = 1
  for (let at = from; at < last; at += 1) {
    const sign = source[at]
    if (sign === '\\') at += 1
    else if (sign === '{') depth += 1
    else if (sign === '}' && (depth -= 1) === 0) return at
    else if (sign === '\n' && source[at + 1] === '\n') return -1
  }
  return -1
}

export const read = (source: string): Part[] => new Reader(source).all()
