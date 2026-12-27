import { Trash2, MessageSquare, Check } from 'lucide-react'
import type { KeyboardEvent } from 'react'
import { useWords } from '../../core/words.ts'
import { IconButton } from '../../ui/Button.tsx'
import { openRail, useFrame, useHost, useMay, useSession, type Host } from '../host.ts'
import { Colors } from '../LookPicker.tsx'
import { sameComment, type Comment } from '../model.ts'
import { placedStyle } from '../Sheet.tsx'
import { useBeside } from './beside.ts'
import { grown, shifted, useDragging } from './dragging.ts'

const STILL = new Set(['Highlight', 'Underline', 'StrikeOut', 'Squiggly', 'Redact'])
const SIZED = new Set(['Square', 'Circle', 'FreeText', 'Stamp', 'Ink'])
const HIDDEN = new Set(['Popup', 'Link', 'Widget'])

export const KINDS: Record<string, readonly [string, string]> = {
  Text: ['Note', 'Notiz'],
  Highlight: ['Highlight', 'Hervorhebung'],
  Underline: ['Underline', 'Unterstreichung'],
  StrikeOut: ['Struck text', 'Durchgestrichener Text'],
  Squiggly: ['Squiggly line', 'Wellenlinie'],
  FreeText: ['Text', 'Text'],
  PolyLine: ['Several lines', 'Linienzug'],
  Polygon: ['Polygon', 'Vieleck'],
  Ink: ['Drawing', 'Zeichnung'],
  Square: ['Rectangle', 'Rechteck'],
  Circle: ['Oval', 'Ellipse'],
  Line: ['Line', 'Linie'],
  Stamp: ['Stamp', 'Stempel'],
  FileAttachment: ['Attached file', 'Angehängte Datei'],
  Caret: ['Insertion', 'Einfügung'],
  Redact: ['Marked for redaction', 'Zum Schwärzen markiert'],
}

const MEASURED: Record<string, readonly [string, string]> = {
  LineDimension: ['Measured distance', 'Gemessene Strecke'],
  PolyLineDimension: ['Measured distances', 'Gemessene Strecken'],
  PolygonDimension: ['Measured area', 'Gemessene Fläche'],
}

export const kindOf = ({ kind, intent }: Pick<Comment, 'kind' | 'intent'>): readonly [string, string] => MEASURED[intent ?? ''] ?? KINDS[kind] ?? [kind, kind]

export function removeComment({ session, frame }: Host, { page, index }: Comment): void {
  frame.set({ comment: null })
  void session.act({ on: 'comment', do: 'remove', page, index })
}

function Bar({ comment, scale }: { comment: Comment; scale: number }) {
  const host = useHost()
  const say = useWords()
  const { page, index, box } = comment
  const beside = useBeside(page, box, scale)
  return (
    <div className="mini" role="toolbar" aria-label={say(['Comment', 'Kommentar'])} style={beside} onPointerDown={(event) => event.stopPropagation()}>
      {comment.kind === 'Stamp' || comment.kind === 'Redact' ? null : <Colors value={comment.color ?? undefined} onChange={(color) => void host.session.act({ on: 'comment', do: 'look', page, index, color })} />}
      <IconButton
        icon={MessageSquare}
        words={['Write a comment', 'Kommentar schreiben']}
        onPress={() => {
          openRail(host, 'comments')
          host.frame.set({ writing: 'text' })
        }}
      />
      <IconButton icon={Trash2} words={['Delete', 'Löschen']} keys="Delete" onPress={() => removeComment(host, comment)} />
    </div>
  )
}

function Spot({ comment, scale }: { comment: Comment; scale: number }) {
  const host = useHost()
  const say = useWords()
  const chosen = useFrame((frame) => sameComment(comment, frame.comment))
  const may = useMay('comment')
  const moves = may && !STILL.has(comment.kind)
  const { page, index, box } = comment
  const { shift, start } = useDragging(moves && !comment.locked, (by, size) => host.session.act(size ? { on: 'comment', do: 'size', page, index, area: grown(box, by, scale) } : { on: 'comment', do: 'move', page, index, by: [by.x / scale, by.y / scale] }))
  const step = (event: KeyboardEvent) => {
    const by = { ArrowLeft: [-2, 0], ArrowRight: [2, 0], ArrowUp: [0, -2], ArrowDown: [0, 2] }[event.key]
    if (!moves || !by || !chosen) return
    event.preventDefault()
    event.stopPropagation()
    void host.session.act({ on: 'comment', do: 'move', page: comment.page, index: comment.index, by })
  }
  const label = `${say(kindOf(comment))}${comment.author ? `, ${comment.author}` : ''}${comment.text ? `: ${comment.text}` : ''}`
  return (
    <div className={`spot ${chosen ? 'chosen' : ''} ${moves ? 'moves' : ''}`} style={shifted(comment.box, scale, shift)}>
      <button type="button" title={comment.text || undefined} aria-label={label} aria-pressed={chosen} onKeyDown={step} onPointerDown={chosen ? start(false) : undefined} onClick={() => host.frame.set({ comment: { page: comment.page, index: comment.index } })} />
      {comment.kind === 'Redact' ? comment.quads.map(([x, y, width, height], at) => <i key={at} className="cover" style={placedStyle([x - box[0], y - box[1], width, height], scale)} />) : null}
      {chosen && moves && SIZED.has(comment.kind) ? <i data-handle="" onPointerDown={start(true)} /> : null}
      {chosen && may && !shift ? <Bar comment={comment} scale={scale} /> : null}
      {comment.state === 'Completed' ? <Check className="done" size={14} aria-hidden /> : null}
    </div>
  )
}

export function Annotations({ page, scale, active }: { page: number; scale: number; active: boolean }) {
  const host = useHost()
  const say = useWords()
  const comments = useSession((state) => state.view.comments)
  const links = useSession((state) => state.view.links)
  if (!active) return null
  return (
    <div className="spots">
      {links
        .filter((link) => link.page === page)
        .flatMap((link) =>
          link.boxes.map((box, at) => (
            <button
              key={`${link.index}.${at}`}
              type="button"
              className="goal"
              style={placedStyle(box, scale)}
              title={'url' in link.to ? link.to.url : undefined}
              aria-label={'page' in link.to ? say([`Go to page ${link.to.page + 1}`, `Zu Seite ${link.to.page + 1}`]) : 'url' in link.to ? link.to.url : say(['Link', 'Verweis'])}
              onClick={() => host.follow(link.to)}
            />
          )),
        )}
      {comments.filter((comment) => comment.page === page && !comment.answers && !HIDDEN.has(comment.kind)).map((comment) => <Spot key={comment.index} comment={comment} scale={scale} />)}
    </div>
  )
}
