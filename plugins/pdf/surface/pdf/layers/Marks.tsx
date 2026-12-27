import { Copy, Highlighter, MessageSquarePlus, Strikethrough, Underline, type LucideIcon } from 'lucide-react'
import { useWords, type Words } from '../../core/words.ts'
import { IconButton } from '../../ui/Button.tsx'
import { openRail, takeTool, useFrame, useHost, useMay, useSession, type Host } from '../host.ts'
import type { Tool } from '../model.ts'
import { placedStyle } from '../Sheet.tsx'

type Mark = 'highlight' | 'underline' | 'strike'

const MARKS: readonly { kind: Mark; words: Words; icon: LucideIcon }[] = [
  { kind: 'highlight', words: ['Highlight', 'Hervorheben'], icon: Highlighter },
  { kind: 'underline', words: ['Underline', 'Unterstreichen'], icon: Underline },
  { kind: 'strike', words: ['Strike through', 'Durchstreichen'], icon: Strikethrough },
]

export async function markChosen({ session, frame }: Host, kind: Mark): Promise<boolean> {
  const { chosen } = session.store.get()
  if (!chosen) return false
  const acted = await session.act({ on: 'comment', do: 'mark', kind, parts: chosen.parts, look: frame.get().looks[kind] })
  return acted?.changed === true
}

const isMark = (tool: Tool): tool is Mark => MARKS.some(({ kind }) => kind === tool)

export function markOrTake(host: Host, tool: Tool, take = takeTool): void {
  if (isMark(tool) && host.session.store.get().chosen) return void markChosen(host, tool)
  take(host, tool)
}

export async function noteOnChosen(host: Host): Promise<void> {
  const page = host.session.store.get().chosen?.parts[0]?.page
  if (page === undefined || !(await markChosen(host, 'highlight'))) return
  const made = host.session.newest('Highlight', page)
  if (made) host.frame.set({ comment: made, writing: 'text' })
  openRail(host, 'comments')
}

function Choices() {
  const host = useHost()
  const say = useWords()
  const may = useMay('comment')
  const copy = useSession(({ view }) => view.state?.allows.copy ?? true)
  return (
    <div className="mini" role="toolbar" aria-label={say(['Selected text', 'Ausgewählter Text'])} onPointerDown={(event) => event.stopPropagation()}>
      {may ? MARKS.map(({ kind, words, icon }) => <IconButton key={kind} icon={icon} words={words} onPress={() => void markChosen(host, kind)} />) : null}
      {may ? <IconButton icon={MessageSquarePlus} words={['Comment', 'Kommentieren']} onPress={() => void noteOnChosen(host)} /> : null}
      {copy ? <IconButton icon={Copy} words={['Copy', 'Kopieren']} keys="Mod+C" onPress={() => document.execCommand('copy')} /> : null}
    </div>
  )
}

export function Marks({ page, scale }: { page: number; scale: number }) {
  const chosen = useSession((state) => state.chosen)
  const search = useFrame((frame) => frame.search)
  const tool = useFrame((frame) => frame.tool)
  const { panel, changes, change } = useFrame((frame) => frame)
  const own = chosen?.parts.find((part) => part.page === page)
  const last = own?.boxes.at(-1)
  const ends = chosen?.parts.at(-1)?.page === page
  return (
    <div className="marks">
      {search.open ? search.hits.flatMap((hit, at) => (hit.page === page ? hit.boxes.map((box, part) => <i key={`${at}.${part}`} className={at === search.at ? 'hit now' : 'hit'} style={placedStyle(box, scale)} />) : [])) : null}
      {panel === 'compare' ? changes.flatMap(({ page: on, boxes, kind }, at) => (on === page ? boxes.map((box, part) => <i key={`c${at}.${part}`} className={`difference ${kind} ${at === change ? 'now' : ''}`} style={placedStyle(box, scale)} />) : [])) : null}
      {own?.boxes.map((box, at) => <i key={at} className="chosen" style={placedStyle(box, scale)} />)}
      {ends && last && tool === 'select' && !search.open ? (
        <div className="mini-place" style={{ left: last[0] * scale, top: (last[1] + last[3]) * scale + 8 }}>
          <Choices />
        </div>
      ) : null}
    </div>
  )
}
