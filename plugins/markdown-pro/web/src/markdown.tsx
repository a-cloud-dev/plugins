import type { ReactNode } from 'react'

export type HeadingItem = {
  level: number
  text: string
  line: number
}

export function extractOutline(source: string): HeadingItem[] {
  const headings: HeadingItem[] = []
  const lines = source.split('\n')
  let inFence = false
  lines.forEach((line, index) => {
    if (line.trim().startsWith('```')) {
      inFence = !inFence
      return
    }
    if (inFence) return
    const match = /^(#{1,6})\s+(.+)$/.exec(line)
    if (match) {
      headings.push({ level: match[1].length, text: match[2].trim(), line: index })
    }
  })
  return headings
}

export function renderInline(text: string): ReactNode[] {
  const nodes: ReactNode[] = []
  const pattern = /(\*\*[^*]+\*\*|\*[^*]+\*|`[^`]+`|~~[^~]+~~|\[[^\]]+\]\([^)]+\))/g
  let lastIndex = 0
  let match: RegExpExecArray | null
  let key = 0

  while ((match = pattern.exec(text)) !== null) {
    if (match.index > lastIndex) {
      nodes.push(text.slice(lastIndex, match.index))
    }
    const token = match[0]
    if (token.startsWith('**') && token.endsWith('**')) {
      nodes.push(<strong key={key++}>{token.slice(2, -2)}</strong>)
    } else if (token.startsWith('*') && token.endsWith('*')) {
      nodes.push(<em key={key++}>{token.slice(1, -1)}</em>)
    } else if (token.startsWith('`') && token.endsWith('`')) {
      nodes.push(
        <code
          key={key++}
          style={{
            background: 'var(--color-muted)',
            padding: '1px 5px',
            borderRadius: 4,
            fontFamily: 'ui-monospace, SFMono-Regular, Menlo, monospace',
            fontSize: '0.9em',
          }}
        >
          {token.slice(1, -1)}
        </code>,
      )
    } else if (token.startsWith('~~') && token.endsWith('~~')) {
      nodes.push(<del key={key++}>{token.slice(2, -2)}</del>)
    } else {
      const linkMatch = /^\[([^\]]+)\]\(([^)]+)\)$/.exec(token)
      if (linkMatch) {
        const href = linkMatch[2]
        const safe = href.startsWith('https://') || href.startsWith('http://') || href.startsWith('/') || href.startsWith('#')
        nodes.push(
          <a
            key={key++}
            href={safe ? href : '#'}
            target={href.startsWith('http') ? '_blank' : undefined}
            rel="noreferrer"
            style={{ color: 'var(--color-primary)', textDecoration: 'underline' }}
          >
            {linkMatch[1]}
          </a>,
        )
      }
    }
    lastIndex = pattern.lastIndex
  }
  if (lastIndex < text.length) {
    nodes.push(text.slice(lastIndex))
  }
  return nodes
}

export function MarkdownView({
  source,
  onToggleTask,
}: {
  source: string
  onToggleTask?: (lineIndex: number) => void
}) {
  const lines = source.split('\n')
  const blocks: ReactNode[] = []
  let i = 0

  while (i < lines.length) {
    const line = lines[i]
    if (!line.trim()) {
      i += 1
      continue
    }

    if (line.trim().startsWith('```')) {
      const lang = line.trim().slice(3).trim()
      const codeLines: string[] = []
      i += 1
      while (i < lines.length && !lines[i].trim().startsWith('```')) {
        codeLines.push(lines[i])
        i += 1
      }
      i += 1
      blocks.push(
        <pre
          key={`code-${i}`}
          style={{
            background: 'var(--color-muted)',
            border: '1px solid var(--color-border)',
            borderRadius: 8,
            padding: '12px 14px',
            overflow: 'auto',
            fontFamily: 'ui-monospace, SFMono-Regular, Menlo, monospace',
            fontSize: 13,
            margin: '12px 0',
          }}
        >
          {lang ? <div style={{ fontSize: 11, opacity: 0.6, marginBottom: 6 }}>{lang}</div> : null}
          <code>{codeLines.join('\n')}</code>
        </pre>,
      )
      continue
    }

    if (/^---+$/.test(line.trim())) {
      blocks.push(<hr key={`hr-${i}`} style={{ border: 0, borderTop: '1px solid var(--color-border)', margin: '18px 0' }} />)
      i += 1
      continue
    }

    const heading = /^(#{1,6})\s+(.+)$/.exec(line)
    if (heading) {
      const level = heading[1].length
      const sizes = [28, 22, 18, 16, 14, 13]
      blocks.push(
        <div
          key={`h-${i}`}
          style={{
            fontSize: sizes[level - 1],
            fontWeight: 600,
            margin: level <= 2 ? '20px 0 8px' : '14px 0 6px',
            paddingBottom: level <= 2 ? 6 : 0,
            borderBottom: level === 1 ? '1px solid var(--color-border)' : undefined,
          }}
        >
          {renderInline(heading[2])}
        </div>,
      )
      i += 1
      continue
    }

    if (line.startsWith('> ')) {
      const quotes: string[] = []
      while (i < lines.length && lines[i].startsWith('> ')) {
        quotes.push(lines[i].slice(2))
        i += 1
      }
      blocks.push(
        <blockquote
          key={`q-${i}`}
          style={{
            borderLeft: '3px solid var(--color-primary)',
            margin: '12px 0',
            padding: '4px 14px',
            color: 'var(--color-muted-foreground)',
          }}
        >
          {renderInline(quotes.join(' '))}
        </blockquote>,
      )
      continue
    }

    if (line.includes('|') && i + 1 < lines.length && /^\|?[\s:-]+\|[\s|:-]*$/.test(lines[i + 1].trim())) {
      const parseRow = (row: string) =>
        row
          .trim()
          .replace(/^\|/, '')
          .replace(/\|$/, '')
          .split('|')
          .map((c) => c.trim())
      const header = parseRow(line)
      i += 2
      const rows: string[][] = []
      while (i < lines.length && lines[i].includes('|') && lines[i].trim()) {
        rows.push(parseRow(lines[i]))
        i += 1
      }
      blocks.push(
        <div key={`tbl-${i}`} style={{ overflowX: 'auto', margin: '12px 0' }}>
          <table style={{ width: '100%', borderCollapse: 'collapse', fontSize: 13 }}>
            <thead>
              <tr>
                {header.map((cell, c) => (
                  <th
                    key={c}
                    style={{
                      textAlign: 'left',
                      padding: '8px 10px',
                      background: 'var(--color-muted)',
                      border: '1px solid var(--color-border)',
                    }}
                  >
                    {renderInline(cell)}
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              {rows.map((row, r) => (
                <tr key={r}>
                  {row.map((cell, c) => (
                    <td key={c} style={{ padding: '7px 10px', border: '1px solid var(--color-border)' }}>
                      {renderInline(cell)}
                    </td>
                  ))}
                </tr>
              ))}
            </tbody>
          </table>
        </div>,
      )
      continue
    }

    if (/^[-*+]\s+/.test(line)) {
      const items: Array<{ lineIdx: number; text: string; checked?: boolean }> = []
      while (i < lines.length && /^[-*+]\s+/.test(lines[i])) {
        const raw = lines[i].replace(/^[-*+]\s+/, '')
        const task = /^\[([ xX])\]\s+(.*)$/.exec(raw)
        if (task) {
          items.push({ lineIdx: i, text: task[2], checked: task[1].toLowerCase() === 'x' })
        } else {
          items.push({ lineIdx: i, text: raw })
        }
        i += 1
      }
      blocks.push(
        <ul key={`ul-${i}`} style={{ margin: '8px 0', paddingLeft: 22 }}>
          {items.map((item) => (
            <li key={item.lineIdx} style={{ margin: '4px 0', listStyle: item.checked !== undefined ? 'none' : undefined }}>
              {item.checked !== undefined ? (
                <label style={{ display: 'inline-flex', alignItems: 'center', gap: 8, cursor: onToggleTask ? 'pointer' : 'default' }}>
                  <input
                    type="checkbox"
                    checked={item.checked}
                    onChange={() => onToggleTask?.(item.lineIdx)}
                    disabled={!onToggleTask}
                  />
                  <span style={{ textDecoration: item.checked ? 'line-through' : undefined, opacity: item.checked ? 0.65 : 1 }}>
                    {renderInline(item.text)}
                  </span>
                </label>
              ) : (
                renderInline(item.text)
              )}
            </li>
          ))}
        </ul>,
      )
      continue
    }

    const para: string[] = []
    while (
      i < lines.length &&
      lines[i].trim() &&
      !lines[i].startsWith('#') &&
      !lines[i].startsWith('>') &&
      !lines[i].trim().startsWith('```') &&
      !/^[-*+]\s+/.test(lines[i])
    ) {
      para.push(lines[i])
      i += 1
    }
    blocks.push(
      <p key={`p-${i}`} style={{ margin: '8px 0', lineHeight: 1.7 }}>
        {renderInline(para.join(' '))}
      </p>,
    )
  }

  return <div>{blocks}</div>
}
