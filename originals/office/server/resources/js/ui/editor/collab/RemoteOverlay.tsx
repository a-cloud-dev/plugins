export type Box = { x: number; y: number; width: number; height: number }
export type RemoteView = {
  connection: string
  name: string
  color: string
  caret: Box | null
  selection: readonly Box[]
}

export function RemoteCaret({ view }: { view: RemoteView }) {
  const { caret } = view
  const moved = caret ? `${caret.x}:${caret.y}` : ''
  if (!caret) return null
  return (
    <div data-slot="remote-caret" aria-hidden className="pointer-events-none absolute" style={{ left: caret.x, top: caret.y, height: caret.height }}>
      <span className="absolute inset-y-0 w-0.5 -translate-x-px" style={{ backgroundColor: view.color }} />
      <span
        key={moved}
        className="absolute bottom-full left-0 mb-px max-w-40 animate-out fill-mode-forwards fade-out duration-500 delay-3000 truncate rounded-sm px-1 text-xs leading-4 font-medium whitespace-nowrap text-white"
        style={{ backgroundColor: view.color }}
      >
        {view.name}
      </span>
    </div>
  )
}

export function RemoteSelection({ view }: { view: RemoteView }) {
  return (
    <div data-slot="remote-selection" aria-hidden className="pointer-events-none absolute inset-0">
      {view.selection.map((box, index) => (
        <span
          key={index}
          className="absolute opacity-20"
          style={{
            left: box.x,
            top: box.y,
            width: box.width,
            height: box.height,
            backgroundColor: view.color,
          }}
        />
      ))}
    </div>
  )
}

export function RemoteOverlay({ views }: { views: readonly RemoteView[] }) {
  return (
    <div data-slot="remote-overlay" className="pointer-events-none absolute inset-0 overflow-hidden">
      {views.map((view) => (
        <div key={view.connection}>
          <RemoteSelection view={view} />
          <RemoteCaret view={view} />
        </div>
      ))}
    </div>
  )
}
