export type Span = { from: number; to: number }

export function joined(spans: readonly Span[]): Span[] {
  const sorted = spans.filter(({ from, to }) => to > from).sort((a, b) => a.from - b.from)
  return sorted.reduce<Span[]>((held, span) => {
    const last = held.at(-1)
    if (!last || span.from > last.to) return [...held, span]
    return [...held.slice(0, -1), { from: last.from, to: Math.max(last.to, span.to) }]
  }, [])
}

export function gapsIn(loaded: readonly Span[], wanted: Span): Span[] {
  const gaps: Span[] = []
  let from = wanted.from
  for (const span of joined(loaded)) {
    if (span.to <= from || span.from >= wanted.to) continue
    if (span.from > from) gaps.push({ from, to: span.from })
    from = span.to
  }
  return from < wanted.to ? [...gaps, { from, to: wanted.to }] : gaps
}

export const holds = (loaded: readonly Span[], wanted: Span): boolean => gapsIn(loaded, wanted).length === 0

export const widened = ({ from, to }: Span, by: number): Span => ({ from: from - by, to: to + by })
