export type TextPart = { text: string; href: string | null }

const LINK = /https?:\/\/[^\s<>"']+/g
const TRAILING = /[.,;:!?)\]]+$/

function safeHref(candidate: string): string | null {
  try {
    const url = new URL(candidate)
    return url.protocol === 'http:' || url.protocol === 'https:' ? url.href : null
  } catch {
    return null
  }
}

export function linkParts(text: string): TextPart[] {
  const parts: TextPart[] = []
  let last = 0
  for (const match of text.matchAll(LINK)) {
    const raw = match[0].replace(TRAILING, '')
    const href = safeHref(raw)
    if (!href) continue
    if (match.index > last) parts.push({ text: text.slice(last, match.index), href: null })
    parts.push({ text: raw, href })
    last = match.index + raw.length
  }
  if (last < text.length) parts.push({ text: text.slice(last), href: null })
  return parts
}
