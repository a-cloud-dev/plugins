import { useT } from '@/i18n'
import { Frame } from '@/ui/Box'
import { Button } from '@/ui/Button'
import { cn } from '@/ui/cn'
import type { Draft } from './useGestures'
import type { Box, MatchBox, PdfAnnotation } from './types'

function place(box: Box, css: number) {
  return { left: box.x * css, top: box.y * css, width: box.w * css, height: box.h * css }
}

export function MatchLayer({ matches, css }: { matches: readonly MatchBox[]; css: number }) {
  return (
    <>
      {matches.map((match, index) => (
        <div key={index} data-testid={match.current ? 'pdf-match-current' : 'pdf-match'} className={cn('pointer-events-none absolute', match.current ? 'bg-signal-amber/60 ring-1 ring-signal-amber' : 'bg-signal-amber/30')} style={place(match, css)} />
      ))}
    </>
  )
}

export function DraftLayer({ draft, css, page }: { draft: Draft | null; css: number; page: number }) {
  if (!draft || draft.page !== page) return null
  if (draft.kind === 'ink') {
    const path = draft.points.map(([x, y], index) => `${index === 0 ? 'M' : 'L'}${x * css} ${y * css}`).join(' ')
    return (
      <svg className="pointer-events-none absolute inset-0 size-full overflow-visible" aria-hidden>
        <path d={path} fill="none" strokeWidth={2} className="stroke-primary" />
      </svg>
    )
  }
  if (draft.kind === 'line') {
    return (
      <svg className="pointer-events-none absolute inset-0 size-full overflow-visible" aria-hidden>
        <line x1={draft.from[0] * css} y1={draft.from[1] * css} x2={draft.to[0] * css} y2={draft.to[1] * css} strokeWidth={2} className="stroke-primary" />
      </svg>
    )
  }
  if (draft.kind === 'select') return null
  const box = { left: Math.min(draft.from[0], draft.to[0]) * css, top: Math.min(draft.from[1], draft.to[1]) * css, width: Math.abs(draft.to[0] - draft.from[0]) * css, height: Math.abs(draft.to[1] - draft.from[1]) * css }
  return <div className="pointer-events-none absolute border border-primary bg-primary/10" style={box} />
}

type AnnotationProps = { annotations: readonly PdfAnnotation[]; css: number; chosen: string | null; onChoose: (key: string | null) => void; onDelete: (annotation: PdfAnnotation) => void; readOnly: boolean }

export function AnnotationLayer({ annotations, css, chosen, onChoose, onDelete, readOnly }: AnnotationProps) {
  const t = useT()
  return (
    <>
      {annotations.map((annotation) => {
        const key = `${annotation.page}:${annotation.index}`
        const open = chosen === key
        return (
          <div key={key} data-pdf-control data-testid="pdf-annotation" data-subtype={annotation.subtype} className="absolute" style={place(annotation, css)}>
            <Button
              variant="quiet"
              compact
              aria-label={`${t('office.pdf.comment')}: ${annotation.contents || annotation.subtype}`}
              aria-pressed={open}
              className={cn('absolute inset-0 h-full min-h-0 w-full min-w-0 p-0', open ? 'ring-1 ring-primary' : 'hover:ring-1 hover:ring-border')}
              onClick={() => onChoose(open ? null : key)}
            />
            {open ? (
              <Frame tone="elevated" role="dialog" aria-label={t('office.pdf.comment')} className="absolute top-full left-0 z-10 mt-1 flex w-56 flex-col gap-1 p-2 text-sm">
                {annotation.author ? <span className="text-xs text-muted-foreground">{annotation.author}</span> : null}
                <span data-testid="pdf-annotation-text">{annotation.contents || annotation.subtype}</span>
                {readOnly ? null : (
                  <Button variant="text" compact data-testid="pdf-annotation-delete" className="self-end text-destructive" onClick={() => { onChoose(null); onDelete(annotation) }}>
                    {t('office.pdf.deleteComment')}
                  </Button>
                )}
              </Frame>
            ) : null}
          </div>
        )
      })}
    </>
  )
}
