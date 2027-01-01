import { Marked, type TokenizerAndRendererExtension } from 'marked'
import { Quotes } from './quotes.ts'
import { written } from './signs.ts'
import { CLOSE, OPEN, withoutOurs, Writing, type Formula, type Text } from './writing.ts'

const FRONT = /^---[ \t]*\n(.*?)\n(?:---|\.\.\.)[ \t]*(?:\n|$)/s
const NOTE = /^\[\^([^\]\s]{1,100})\]/
const NOTES = /^\[\^([^\]\s]{1,100})\]:[ \t]*(.*(?:\n(?!\[\^|\s*\n).+)*(?:\n[ \t]*\n(?: {4}|\t).+)*)$/gm

function frontOf(source: string): { front: Record<string, string>; rest: string } {
  const found = FRONT.exec(source)
  if (!found) return { front: {}, rest: source }
  const lines = [...(found[1] ?? '').matchAll(/^(\w+):[ \t]*(.*(?:\n[ \t]*-[ \t].*)*)$/gm)]
  const front = Object.fromEntries(lines.map(([, name = '', value = '']) => [name.toLowerCase(), value.split(/\n[ \t]*-[ \t]/).map((one) => one.trim().replace(/^(["'])(.*)\1$/, '$2')).filter(Boolean).join('\n')]))
  return { front, rest: source.slice(found[0].length) }
}

export function markdownText(source: string, isPart: boolean, pathOf: (address: string) => string | null, usual = ''): { text: Text; language: string } {
  const { front, rest } = frontOf(withoutOurs(source.replace(/\r\n?/g, '\n')))
  const language = front.lang || usual
  const quotes = new Quotes(language)
  const formulas: Formula[] = []
  const pictures = new Map<string, string>()
  const token = (formula: Formula) => `${OPEN}${formulas.push(formula) - 1}${CLOSE}`
  const own = (name: string, level: 'inline' | 'block', start: RegExp, whole: RegExp, isOwn: boolean): TokenizerAndRendererExtension => ({
    name,
    level,
    start: (words) => start.exec(words)?.index,
    tokenizer: (words) => {
      const found = whole.exec(words)
      return found ? { type: name, raw: found[0], text: (found[1] ?? '').trim() } : undefined
    },
    renderer: ({ text }) => (isOwn ? `<p>${token({ words: String(text), isOwn })}</p>\n` : token({ words: String(text), isOwn })),
  })
  const notes = new Map<string, string>()
  const body = rest.replace(NOTES, (_, name: string, words: string) => (notes.set(name, words), ''))
  const marked = new Marked({ gfm: true, async: false })
  marked.use({
    extensions: [
      own('shownFormula', 'block', /\$\$|\\\[/, /^(?:\$\$|\\\[)(.+?)(?:\$\$|\\\])[ \t]*(?:\n|$)/s, true),
      own('lineFormula', 'inline', /\$|\\\(/, /^\$(?![\s$])((?:\\.|[^$\\\n])+?)(?<!\s)\$(?!\d)/, false),
      own('otherFormula', 'inline', /\\\(/, /^\\\((.+?)\\\)/, false),
      { name: 'note', level: 'inline', start: (words) => words.indexOf('[^'), tokenizer: (words) => {
        const found = NOTE.exec(words)
        return found && notes.has(found[1] ?? '') ? { type: 'note', raw: found[0], text: found[1] ?? '' } : undefined
      }, renderer: ({ text }) => `<sup><a href="#footnote-${encodeURIComponent(String(text))}">1</a></sup>` },
      { name: 'cited', level: 'inline', start: (words) => words.indexOf('[@'), tokenizer: (words) => {
        const found = /^\[(@[\w:.+/-]+(?:\s*;\s*@[\w:.+/-]+)*)(?:,\s*([^\]@;]{1,200}))?\]/.exec(words)
        return found ? { type: 'cited', raw: found[0], text: (found[1] ?? '').replace(/[@\s]/g, '').replace(/;/g, ','), after: found[2] ?? '' } : undefined
      }, renderer: ({ text, after }) => token({ words: `\\cite${after ? `[${written(quotes.apart(() => quotes.turned(String(after)))).trim()}]` : ''}{${String(text)}}`, isOwn: false, isPlain: true }) },
    ],
    walkTokens: (one) => {
      if (one.type !== 'image' || !('href' in one) || typeof one.href !== 'string') return
      const path = pathOf(one.href)
      if (path !== null) pictures.set(one.href, path)
    },
  })
  const listed = [...notes].map(([name, words]) => `<li id="footnote-${encodeURIComponent(name)}">${marked.parse(words.replace(/\n(?: {4}|\t)/g, '\n'), { async: false })}</li>`)
  const html = `${marked.parse(body, { async: false })}${listed.length > 0 ? `<ol>${listed.join('')}</ol>` : ''}`
  const isShifted = isPart && Boolean(front.title)
  const text = new Writing({ formulas, pictures, isShifted, language }).read(html)
  const [title = '', author = '', date = ''] = [front.title, front.author, front.date].map((words) => (words ?? '').split('\n').map((one) => written(quotes.apart(() => quotes.turned(one))).trim()).join(' \\and '))
  const named = isShifted ? `\\section{${title}}\n\n` : ''
  return { text: { ...text, body: `${named}${text.body}`, title: title || text.title, author: author || text.author, date }, language }
}
