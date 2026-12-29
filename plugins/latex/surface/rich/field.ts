const BARE = /^(?:[^\\$&%#_{}~^]|\\[&%#_{}$]|\\[\^~]\{\})*$/
const FORMULA = /\$[^\s$](?:[^$]*[^\s$])?\$/

export const isBare = (source: string): boolean => source === '~' || BARE.test(source)

export function shownWords(source: string): string {
  if (source === '~') return ''
  return isBare(source) ? source.replace(/\\([\^~])\{\}/g, '$1').replace(/\\([&%#_{}$])/g, '$1') : source
}

export function writtenWords(words: string, isRaw: boolean): string {
  const line = words.replace(/\s*\n\s*/g, ' ').trim()
  if (isRaw || line.includes('\\') || FORMULA.test(line)) return line.replace(/(\\[\s\S])|([&%])/g, (_, kept: string | undefined, sign: string) => kept ?? `\\${sign}`)
  return line.replace(/[&%#_{}$]/g, '\\$&').replace(/[\^~]/g, '\\$&{}')
}

export function mended(source: string): string {
  let depth = 0
  const kept = source.replace(/\\\\|\\$|\\[\s\S]|[{}]/g, (sign) => {
    if (sign === '\\\\') return ' '
    if (sign === '\\') return ''
    if (sign === '{') depth += 1
    if (sign !== '}') return sign
    if (depth === 0) return ''
    depth -= 1
    return sign
  })
  return kept + '}'.repeat(depth)
}

export const isWhole = (source: string): boolean => mended(source) === source

export class Field {
  readonly input = document.createElement('input')
  private source = ''
  private isRaw = false

  constructor(private readonly write: (insert: string) => void) {
    this.input.addEventListener('focus', () => (this.isRaw = !isBare(this.source)))
    this.input.addEventListener('input', () => {
      const insert = this.words
      if (insert !== this.source && isWhole(insert)) this.write(insert)
    })
    this.input.addEventListener('change', () => this.settle())
  }

  private get words(): string {
    return writtenWords(this.input.value, this.isRaw)
  }

  settle(): void {
    const insert = mended(this.words)
    if (this.input.isConnected && insert !== this.source && insert !== shownWords(this.source)) this.write(insert)
  }

  show(source: string): void {
    const isTyping = document.activeElement === this.input
    const isKept = isTyping && (source === this.source || source === this.words)
    this.source = source
    if (isKept) return
    const caret = this.input.selectionStart ?? 0
    this.input.value = shownWords(source)
    if (!isTyping) return
    this.isRaw = !isBare(source)
    this.input.setSelectionRange(caret, caret)
  }
}
