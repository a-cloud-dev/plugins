import { FlipHorizontal2, ImagePlus, RotateCw, Trash2 } from 'lucide-react'
import { useEffect, useRef, useState } from 'react'
import { useWords } from '../../core/words.ts'
import { IconButton } from '../../ui/Button.tsx'
import { useFrame, useHost, useMay, useSession } from '../host.ts'
import type { Content as Found, Picture, TextBlock } from '../model.ts'
import { pickedFiles } from '../picked.ts'
import { endsWriting, ownKeys, useDraft } from '../draft.ts'
import { useBeside } from './beside.ts'
import { grown, moved, shifted, useDragging } from './dragging.ts'

export const familyOf = (font: string): string => (/cour|mono|consol/i.test(font) ? 'Courier New, monospace' : /times|serif|roman|georgia|garamond|book|cambria|tinos/i.test(font) && !/sans/i.test(font) ? 'Times New Roman, serif' : 'Helvetica, Arial, sans-serif')

export function useContent(page: number, on: boolean): Found | null {
  const { session } = useHost()
  const stamp = useSession(() => session.stampOf(page))
  const editing = useSession((state) => state.editing)
  const [found, setFound] = useState<Found | null>(null)
  useEffect(() => {
    if (!on || editing !== 'yes') return
    let gone = false
    void session.ask<Found>({ ask: 'content', page }).then((answer) => !gone && setFound(answer))
    return () => void (gone = true)
  }, [session, page, stamp, on, editing])
  return on ? found : null
}

function Writing({ page, block, scale, onDone }: { page: number; block: TextBlock; scale: number; onDone: (byKey: boolean) => void }) {
  const { session } = useHost()
  const say = useWords()
  const { text, write, finish } = useDraft(block.text, (words) => session.act({ on: 'content', do: 'text', page, block: block.block, text: words }))
  const box = useRef<HTMLTextAreaElement>(null)
  const rows = (block.lines ?? block.text).split('\n').length
  const single = rows === 1
  const step = single ? undefined : `${Math.max(block.size, block.box[3] / rows) * scale}px`
  useEffect(() => {
    const element = box.current
    if (!element) return
    if (single) element.style.width = `${Math.max(block.box[2] * scale + 6, element.scrollWidth + 6)}px`
    element.style.height = `${Math.max(block.box[3] * scale, element.scrollHeight)}px`
  }, [text, block, scale, single])
  return (
    <textarea
      ref={box}
      autoFocus
      className="rewriting"
      aria-label={say(['Text on the page', 'Text auf der Seite'])}
      style={{ width: block.box[2] * scale + 6, fontSize: block.size * scale, fontFamily: familyOf(block.font), fontWeight: block.bold ? 700 : 400, fontStyle: block.italic ? 'italic' : 'normal', color: block.color, whiteSpace: single ? 'pre' : undefined, lineHeight: step }}
      value={text}
      onChange={(event) => write(event.currentTarget.value)}
      onBlur={() => (finish(), onDone(false))}
      onKeyDown={(event) => {
        ownKeys(event)
        if (!endsWriting(event)) return
        event.preventDefault()
        finish()
        onDone(true)
      }}
    />
  )
}

function Block({ page, block, scale }: { page: number; block: TextBlock; scale: number }) {
  const { session, frame } = useHost()
  const say = useWords()
  const chosen = useFrame(({ piece }) => piece?.kind === 'text' && piece.page === page && piece.at === block.block)
  const [writing, setWriting] = useState(false)
  const [back, setBack] = useState(false)
  const { shift, start } = useDragging(!block.fixed, (by) => session.act({ on: 'content', do: 'text', page, block: block.block, text: block.text, letters: { by: [by.x / scale, by.y / scale] } }))
  const choose = () => {
    if (chosen && !block.fixed) return setWriting(true)
    frame.set({ piece: { page, kind: 'text', at: block.block } })
  }
  return (
    <div className={`piece ${chosen ? 'chosen' : ''}`} style={shifted(block.box, scale, shift)}>
      {writing ? <Writing page={page} block={block} scale={scale} onDone={(byKey) => (setBack(byKey), setWriting(false))} /> : <button type="button" autoFocus={back} aria-label={block.text.slice(0, 120)} aria-pressed={chosen} title={chosen ? say(['Click again to write, drag to move', 'Noch einmal klicken zum Schreiben, ziehen zum Verschieben']) : undefined} onPointerDown={chosen ? start(false) : undefined} onClick={() => shift === null && choose()} onDoubleClick={() => !block.fixed && setWriting(true)} />}
    </div>
  )
}

function PicturePart({ page, picture, scale }: { page: number; picture: Picture; scale: number }) {
  const { session, frame } = useHost()
  const say = useWords()
  const { index, box } = picture
  const chosen = useFrame(({ piece }) => piece?.kind === 'picture' && piece.page === page && piece.at === index)
  const change = (what: Record<string, unknown>, payload?: Uint8Array<ArrayBuffer>) => session.act({ on: 'content', do: 'picture', page, index, change: what }, payload)
  const { shift, start } = useDragging(true, (by, size) => change({ do: 'place', area: size ? grown(box, by, scale) : moved(box, by, scale) }))
  const beside = useBeside(page, box, scale)
  const remove = () => {
    frame.set({ piece: null })
    void change({ do: 'remove' })
  }
  const swap = async () => {
    const [file] = await pickedFiles('image/png,image/jpeg')
    if (file) await change({ do: 'swap', name: file.name }, file.bytes)
  }
  return (
    <div className={`piece picture ${chosen ? 'chosen' : ''}`} style={shifted(box, scale, shift)}>
      <button type="button" aria-label={say(['Picture', 'Bild'])} aria-pressed={chosen} onPointerDown={chosen ? start(false) : undefined} onClick={() => frame.set({ piece: { page, kind: 'picture', at: index } })} onKeyDown={({ key }) => key === 'Delete' && chosen && remove()} />
      {chosen ? <i data-handle="" onPointerDown={start(true)} /> : null}
      {chosen && !shift ? (
        <div className="mini" role="toolbar" aria-label={say(['Picture', 'Bild'])} style={beside}>
          <IconButton icon={RotateCw} words={['Rotate right', 'Nach rechts drehen']} onPress={() => void change({ do: 'turn', by: 90 })} />
          <IconButton icon={FlipHorizontal2} words={['Mirror', 'Spiegeln']} onPress={() => void change({ do: 'flip', across: true })} />
          <IconButton icon={ImagePlus} words={['Replace picture', 'Bild ersetzen']} onPress={() => void swap()} />
          <IconButton icon={Trash2} words={['Delete', 'Löschen']} keys="Delete" onPress={remove} />
        </div>
      ) : null}
    </div>
  )
}

export function Content({ page, scale }: { page: number; scale: number }) {
  const on = useFrame(({ panel, tool }) => panel === 'edit' && tool === 'content')
  const may = useMay('change')
  const found = useContent(page, on && may)
  if (!found) return null
  return (
    <div className="pieces">
      {found.pictures.map((picture) => (
        <PicturePart key={`p${picture.index}`} page={page} picture={picture} scale={scale} />
      ))}
      {found.blocks.map((block) => (
        <Block key={`t${block.block}`} page={page} block={block} scale={scale} />
      ))}
    </div>
  )
}
