import { Pencil, Trash2 } from 'lucide-react'
import { useWords } from '../../core/words.ts'
import { IconButton } from '../../ui/Button.tsx'
import { useFrame, useHost, useMay, useSession } from '../host.ts'
import type { Box, Link } from '../model.ts'
import { useBeside } from './beside.ts'
import { grown, moved, shifted, useDragging } from './dragging.ts'

function Part({ link, box, scale }: { link: Link; box: Box; scale: number }) {
  const { session, frame } = useHost()
  const say = useWords()
  const { page, index, to } = link
  const chosen = useFrame(({ piece }) => piece?.kind === 'link' && piece.page === page && piece.at === index)
  const single = link.boxes.length === 1
  const { shift, start } = useDragging(single, (by, size) => session.act({ on: 'content', do: 'changeLink', page, index, area: size ? grown(box, by, scale) : moved(box, by, scale) }))
  const beside = useBeside(page, box, scale)
  const change = () => frame.set({ writer: { tool: 'link', page, box, link } })
  const remove = () => {
    frame.set({ piece: null })
    void session.act({ on: 'content', do: 'removeLink', page, index })
  }
  const goal = 'page' in to ? say([`Link to page ${to.page + 1}`, `Verweis auf Seite ${to.page + 1}`]) : 'url' in to ? to.url : say(['Link', 'Verweis'])
  return (
    <div className={`piece planned ${chosen ? 'chosen' : ''}`} style={shifted(box, scale, shift)}>
      <button type="button" aria-label={goal} title={goal} aria-pressed={chosen} onPointerDown={chosen ? start(false) : undefined} onClick={() => frame.set({ piece: { page, kind: 'link', at: index } })} onDoubleClick={change} onKeyDown={({ key }) => key === 'Delete' && chosen && remove()} />
      {chosen && single ? <i data-handle="" onPointerDown={start(true)} /> : null}
      {chosen && !shift ? (
        <div className="mini" role="toolbar" aria-label={goal} style={beside}>
          <IconButton icon={Pencil} words={['Change where it leads', 'Ziel ändern']} onPress={change} />
          <IconButton icon={Trash2} words={['Delete', 'Löschen']} keys="Delete" onPress={remove} />
        </div>
      ) : null}
    </div>
  )
}

export function Links({ page, scale }: { page: number; scale: number }) {
  const on = useFrame(({ panel, tool }) => panel === 'edit' && tool === 'link')
  const links = useSession((state) => state.view.links)
  const may = useMay('change')
  if (!on || !may) return null
  return <div className="pieces">{links.filter((link) => link.page === page).flatMap((link) => link.boxes.map((box, at) => <Part key={`${link.index}.${at}`} link={link} box={box} scale={scale} />))}</div>
}
