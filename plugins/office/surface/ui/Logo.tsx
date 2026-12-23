import type { OpenFile } from '../core/file.ts'

const SHAPES: Record<OpenFile['kind'], string> = {
  document: 'M7 8h10M7 12h10M7 16h6',
  sheet: 'M6.5 9.5h11M6.5 14.5h11M12 6.5v11',
  slides: 'M8 17v-4M12 17V8M16 17v-7',
}

export function Logo({ kind }: { kind: OpenFile['kind'] }) {
  return (
    <svg className={`logo of-${kind}`} viewBox="0 0 24 24" width="20" height="20" aria-hidden>
      <rect x="1.5" y="1.5" width="21" height="21" rx="6" />
      <path d={SHAPES[kind]} />
    </svg>
  )
}
