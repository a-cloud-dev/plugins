import type { ProjectSource } from '@acloud/plugin-sdk'

export type LogSeverity = 'error' | 'warning'

export type LogIssue = {
  id: string
  severity: LogSeverity
  message: string
  file: string
  line: number | null
  detail: string
}

function normalizePath(raw: string, known: Set<string>, fallback: string): string {
  const cleaned = raw.trim().replace(/^\.\//, '').replace(/^\/+/, '')
  if (known.has(cleaned)) return cleaned
  if (known.has(cleaned + '.tex')) return cleaned + '.tex'
  for (const path of known) {
    if (cleaned.endsWith('/' + path) || cleaned === path) return path
  }
  return fallback
}

export function parseCompileLog(log: string, files: ProjectSource[], mainFile: string): LogIssue[] {
  if (!log.trim()) return []
  const known = new Set(files.map(file => file.path))
  const lines = log.split('\n')
  const issues: LogIssue[] = []
  const fileStack: { file: string; depth: number }[] = [{ file: mainFile, depth: 0 }]
  let parenDepth = 0

  const updateStack = (line: string) => {
    for (let idx = 0; idx < line.length; idx++) {
      const ch = line[idx]
      if (ch === '(') {
        parenDepth++
        const rest = line.slice(idx + 1)
        const token = rest.match(/^([^\s()]+)/)?.[1]
        if (token) {
          const resolved = normalizePath(token, known, '')
          if (resolved) fileStack.push({ file: resolved, depth: parenDepth })
        }
      } else if (ch === ')') {
        while (fileStack.length > 1 && fileStack[fileStack.length - 1].depth >= parenDepth) {
          fileStack.pop()
        }
        if (parenDepth > 0) parenDepth--
      }
    }
  }

  for (let i = 0; i < lines.length; i++) {
    const line = lines[i]
    updateStack(line)
    const currentFile = fileStack[fileStack.length - 1]?.file ?? mainFile

    if (line.startsWith('! ')) {
      const message = line.slice(2).trim()
      let lineNum: number | null = null
      const context: string[] = []
      for (let j = i + 1; j < Math.min(lines.length, i + 8); j++) {
        const next = lines[j]
        const match = next.match(/^l\.(\d+)\s*(.*)$/)
        if (match) {
          lineNum = Number(match[1])
          if (match[2]) context.push(match[2].trim())
          break
        }
        if (next.trim()) context.push(next.trim())
      }
      issues.push({
        id: `err-${i}-${lineNum ?? 0}`,
        severity: 'error',
        message,
        file: currentFile,
        line: lineNum,
        detail: context.join(' '),
      })
      continue
    }

    const warningMatch = line.match(/^(?:LaTeX|Package\s+\S+|Class\s+\S+)\s+Warning:\s*(.+)$/)
    if (warningMatch) {
      let body = warningMatch[1].trim()
      if (i + 1 < lines.length && /^\s+/.test(lines[i + 1]) && lines[i + 1].trim()) {
        body += ' ' + lines[i + 1].trim()
      }
      const lineMatch = body.match(/on input line (\d+)/i)
      issues.push({
        id: `warn-${i}-${lineMatch?.[1] ?? 0}`,
        severity: 'warning',
        message: body.replace(/\.?\s*on input line \d+\.?/i, '').trim(),
        file: currentFile,
        line: lineMatch ? Number(lineMatch[1]) : null,
        detail: '',
      })
      continue
    }

    const boxMatch = line.match(/^((?:Overfull|Underfull)\s+\\[hv]box\s+.+?)\s+(?:at lines?\s+(\d+)|in paragraph at lines\s+(\d+))/)
    if (boxMatch) {
      const lineNum = Number(boxMatch[2] || boxMatch[3] || 0) || null
      issues.push({
        id: `box-${i}-${lineNum ?? 0}`,
        severity: 'warning',
        message: boxMatch[1].trim(),
        file: currentFile,
        line: lineNum,
        detail: '',
      })
    }
  }

  return issues
}

export function countTexWords(source: string): number {
  const body = source.includes('\\begin{document}')
    ? source.split('\\begin{document}')[1].split('\\end{document}')[0]
    : source
  const cleaned = body
    .replace(/(?<!\\)%[^\n]*/g, ' ')
    .replace(/\\(?:usepackage|documentclass|input|include|label|ref|cite|bibliography|bibliographystyle)(?:\[[^\]]*\])?\{[^}]*\}/g, ' ')
    .replace(/\\(?:begin|end)\{[^}]*\}/g, ' ')
    .replace(/\\[a-zA-Z]+\*?/g, ' ')
    .replace(/[{}[\]$&~^_\\]/g, ' ')
  const tokens = cleaned.match(/[A-Za-z0-9\u00C0-\u024F]+(?:['’-][A-Za-z0-9\u00C0-\u024F]+)*/g)
  return tokens ? tokens.length : 0
}

export function countProjectWords(files: ProjectSource[]): number {
  return files
    .filter(file => /\.(?:tex|ltx)$/i.test(file.path))
    .reduce((total, file) => total + countTexWords(file.text), 0)
}
