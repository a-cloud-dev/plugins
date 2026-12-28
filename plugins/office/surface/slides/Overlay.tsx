import type { Lens } from './lens.ts'
import { onScreen } from './lens.ts'
import type { Item, Point, Quad, View } from './types.ts'

type Put = (at: Point) => Point

const joined = (points: Quad, put: Put): string => points.map((point) => put(point).map((value) => value.toFixed(1)).join()).join(' ')

function Turn({ at, put }: { at: Point; put: Put }) {
  const [x, y] = put(at)
  return (
    <g className="turn">
      <circle cx={x} cy={y} r={7} />
      <path d={`M ${x + 3.2} ${y - 1.6} A 3.6 3.6 0 1 0 ${x + 3.4} ${y + 1.4} M ${x + 3.8} ${y - 3.8} v 2.6 h -2.6`} />
    </g>
  )
}

function Points({ points, put }: { points: NonNullable<Item['points']>; put: Put }) {
  const { chosen } = points
  return (
    <g className="points">
      {chosen
        ? [chosen.in, chosen.out].map((end, index) => {
            if (!end) return null
            const [from, to] = [put(chosen.at), put(end)]
            return (
              <g key={index}>
                <line x1={from[0]} y1={from[1]} x2={to[0]} y2={to[1]} />
                <rect className="arm" x={to[0] - 3.5} y={to[1] - 3.5} width={7} height={7} />
              </g>
            )
          })
        : null}
      {points.vertices.flat().map((point, index) => {
        const [x, y] = put(point)
        return <rect key={index} className="vertex" x={x - 3.5} y={y - 3.5} width={7} height={7} />
      })}
    </g>
  )
}

function Frame({ item, put, edited, handles }: { item: Item; put: Put; edited: boolean; handles: boolean }) {
  if (item.points) return <Points points={item.points} put={put} />
  const outline = item.corners.filter((_, index) => item.line || index % 2 === 0)
  return (
    <g className={edited ? 'framed edited' : 'framed'} data-shape={item.id}>
      {item.line ? null : <polygon points={joined(outline, put)} />}
      {handles && !item.locked ? (
        <>
          {item.corners.map((corner, index) => {
            const [x, y] = put(corner)
            return <circle key={index} className="handle" cx={x} cy={y} r={4.5} />
          })}
          {item.line || edited || !item.rotate ? null : <Turn at={item.rotate} put={put} />}
          {item.adjust.map((point, index) => {
            const [x, y] = put(point)
            return <circle key={index} className="adjust" cx={x} cy={y} r={4.5} />
          })}
        </>
      ) : null}
    </g>
  )
}

function Drawing({ view, put, scale }: { view: View; put: Put; scale: number }) {
  const { drawing } = view
  const { marquee, preview } = drawing
  const from = marquee && put([marquee[0], marquee[1]])
  const at = preview && put([preview.x, preview.y])
  return (
    <>
      {marquee && from ? <rect className="marquee" x={from[0]} y={from[1]} width={(marquee[2] - marquee[0]) * scale} height={(marquee[3] - marquee[1]) * scale} /> : null}
      {preview && at ? <rect className="drawn" x={at[0]} y={at[1]} width={preview.w * scale} height={preview.h * scale} transform={preview.rot ? `rotate(${preview.rot} ${at[0] + (preview.w * scale) / 2} ${at[1] + (preview.h * scale) / 2})` : undefined} /> : null}
      {drawing.guides.map(({ vertical, pos, from: start, to }, index) => {
        const [a, b] = vertical ? [put([pos, start]), put([pos, to])] : [put([start, pos]), put([to, pos])]
        return <line key={index} className="snap" x1={a[0]} y1={a[1]} x2={b[0]} y2={b[1]} />
      })}
      {drawing.ink.length > 1 ? <polyline className="ink" points={joined(drawing.ink, put)} style={drawing.tool.kind === 'ink' ? { stroke: `rgb(${drawing.tool.color.r} ${drawing.tool.color.g} ${drawing.tool.color.b})`, strokeWidth: Math.max(1, drawing.tool.width * scale), opacity: drawing.tool.mode === 'highlighter' ? 0.5 : 1 } : undefined} /> : null}
      {drawing.path.length > 1 ? <polyline className="drawn" points={joined(drawing.path, put)} /> : null}
      {drawing.sites.map((site, index) => {
        const [x, y] = put(site)
        return <circle key={index} className={drawing.glue && drawing.glue[0] === site[0] && drawing.glue[1] === site[1] ? 'site on' : 'site'} cx={x} cy={y} r={4} />
      })}
    </>
  )
}

function Lines({ view, put, gridlines, guides }: { view: View; put: Put; gridlines: boolean; guides: boolean }) {
  const [width, height] = view.size
  const step = 72 / 2.54
  const [left, top] = put([0, 0])
  const [right, bottom] = put([width, height])
  const across = gridlines ? Array.from({ length: Math.floor(width / step) }, (_, at) => put([(at + 1) * step, 0])[0]) : []
  const downwards = gridlines ? Array.from({ length: Math.floor(height / step) }, (_, at) => put([0, (at + 1) * step])[1]) : []
  return (
    <>
      <path className="gridline" d={[...across.map((x) => `M${x} ${top}V${bottom}`), ...downwards.map((y) => `M${left} ${y}H${right}`)].join('')} />
      {guides ? view.guides.map(([vertical, at], index) => <path key={index} className="guide" d={vertical ? `M${put([at, 0])[0]} ${top - 12}V${bottom + 12}` : `M${left - 12} ${put([0, at])[1]}H${right + 12}`} />) : null}
    </>
  )
}

type Props = { view: View; lens: Lens; gridlines: boolean; guides: boolean; readOnly: boolean; onComment: (index: number) => void }

export function Overlay({ view, lens, gridlines, guides, readOnly, onComment }: Props) {
  const put: Put = (at) => onScreen(lens, at)
  const { text } = view
  const caret = text?.caret && !readOnly && text.empty && !text.notes ? text.caret.map(put) : null
  return (
    <svg className="overlay" width={lens.width} height={lens.height} aria-hidden>
      <Lines view={view} put={put} gridlines={gridlines} guides={guides} />
      {text?.notes ? null : text?.marked.map((quad, index) => <polygon key={index} className="mark" points={joined(quad, put)} />)}
      {view.cells.map((quad, index) => (
        <polygon key={index} className="mark" points={joined(quad, put)} />
      ))}
      {view.shapes.map((item) => (
        <Frame key={item.id} item={item} put={put} edited={text?.shape === item.id} handles={!readOnly} />
      ))}
      <Drawing view={view} put={put} scale={lens.scale} />
      {caret?.[0] && caret[1] ? <line key={`${view.revision}:${caret[0].join()}`} className="cursor" x1={caret[0][0]} y1={caret[0][1]} x2={caret[1][0]} y2={caret[1][1]} /> : null}
      {view.comments.map(([x, y, resolved], index) => {
        const [left, top] = put([x, y])
        return (
          <g key={index} className={resolved ? 'remark done' : 'remark'} transform={`translate(${left} ${top})`} onPointerDown={(event) => (event.stopPropagation(), onComment(index))}>
            <path d="M0 0 h18 a3 3 0 0 1 3 3 v10 a3 3 0 0 1 -3 3 h-10 l-5 5 v-5 a3 3 0 0 1 -3 -3 z" />
            <path className="lines" d="M5 6 h11 M5 10 h7" />
          </g>
        )
      })}
    </svg>
  )
}
