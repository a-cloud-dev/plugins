const PAIRS = new Map([
  ['de', '„“'], ['de-ch', '«»'], ['en', '“”'], ['fr', '«»'], ['es', '«»'], ['it', '«»'], ['nl', '“”'], ['pt', '“”'], ['pl', '„”'], ['sv', '””'], ['da', '„“'], ['cs', '„“'],
])
const BEFORE_OPENING = /[\s([{/=:'‘‚„\u2013\u2014-]/

export class Quotes {
  private readonly open: string
  private readonly close: string
  private last = ''

  constructor(language: string) {
    const code = language.toLowerCase()
    const [open = '“', close = '”'] = PAIRS.get(code) ?? PAIRS.get(code.slice(0, 2)) ?? '“”'
    this.open = code.startsWith('fr') ? `${open}\u00a0` : open
    this.close = code.startsWith('fr') ? `\u00a0${close}` : close
  }

  apart<Made>(make: () => Made): Made {
    const before = this.last
    this.last = ''
    const made = make()
    this.last = before
    return made
  }

  afterWord(): void {
    this.last = 'a'
  }

  afterBreak(): void {
    this.last = ''
  }

  turned(words: string): string {
    let made = ''
    for (const sign of words) {
      const isOpening = this.last === '' || BEFORE_OPENING.test(this.last)
      made += sign !== '"' ? sign : isOpening ? this.open : this.close
      this.last = sign !== '"' ? sign : isOpening ? '(' : ')'
    }
    return made
  }
}
