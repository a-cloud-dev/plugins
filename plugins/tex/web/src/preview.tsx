import katex from 'katex'
import type { ReactNode } from 'react'

export type Heading = { title: string; level: number; offset: number }

const levels: Record<string, number> = { chapter: 0, section: 1, subsection: 2, subsubsection: 3 }

export function outline(source: string): Heading[] {
  const pattern = /\\(chapter|section|subsection|subsubsection)\*?\{([^{}\n]*)\}/g
  return Array.from(source.matchAll(pattern), match => ({
    title: match[2], level: levels[match[1]], offset: match.index!,
  }))
}

function MathView({ value, display = false }: { value: string; display?: boolean }) {
  const html = katex.renderToString(value, { displayMode: display, throwOnError: false, trust: false, strict: 'ignore' })
  return <span dangerouslySetInnerHTML={{ __html: html }} />
}

function inline(text: string): ReactNode[] {
  const pattern = /(\$[^$\n]+\$|\\\([\s\S]*?\\\)|\\textbf\{[^{}]*\}|\\emph\{[^{}]*\}|\\textit\{[^{}]*\})/g
  const parts: ReactNode[] = []
  let end = 0
  for (const match of text.matchAll(pattern)) {
    const index = match.index!
    if (index > end) parts.push(text.slice(end, index))
    const token = match[0]
    if (token.startsWith('$')) parts.push(<MathView key={index} value={token.slice(1, -1)} />)
    else if (token.startsWith('\\(')) parts.push(<MathView key={index} value={token.slice(2, -2)} />)
    else if (token.startsWith('\\textbf')) parts.push(<strong key={index}>{token.slice(token.indexOf('{') + 1, -1)}</strong>)
    else parts.push(<em key={index}>{token.slice(token.indexOf('{') + 1, -1)}</em>)
    end = index + token.length
  }
  if (end < text.length) parts.push(text.slice(end))
  return parts
}

export function Preview({ source }: { source: string }) {
  const body = source.includes('\\begin{document}')
    ? source.split('\\begin{document}')[1].split('\\end{document}')[0]
    : source
  const cleaned = body.replace(/(?<!\\)%[^\n]*/g, '').trim()
  const blocks = cleaned.split(/(\\\[[\s\S]*?\\\]|\$\$[\s\S]*?\$\$|\\begin\{(?:equation\*?|align\*?|gather\*?)\}[\s\S]*?\\end\{(?:equation\*?|align\*?|gather\*?)\}|\\(?:chapter|section|subsection|subsubsection)\*?\{[^{}\n]*\})/g)
  return <article className="paper">
    {blocks.map((block, index) => {
      if (!block.trim()) return null
      const heading = block.match(/^\\(chapter|section|subsection|subsubsection)\*?\{([^{}]*)\}$/)
      if (heading) return <h2 className={'heading level-' + levels[heading[1]]} key={index}>{heading[2]}</h2>
      if (block.startsWith('\\[') || block.startsWith('$$')) return <div className="math-block" key={index}><MathView value={block.slice(2, -2)} display /></div>
      if (block.startsWith('\\begin{')) return <div className="math-block" key={index}><MathView value={block} display /></div>
      return block.split(/\n\s*\n/).filter(part => part.trim()).map((part, sub) =>
        <p key={index + '-' + sub}>{inline(part.trim())}</p>)
    })}
    {!cleaned && <p className="empty">Your document preview will appear here.</p>}
  </article>
}
