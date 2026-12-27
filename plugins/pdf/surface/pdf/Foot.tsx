import { Ellipsis, LayoutGrid, Signature } from 'lucide-react'
import { useRef } from 'react'
import { choose, type Choice } from '../core/menu.ts'
import { useWords, type Words } from '../core/words.ts'
import { IconButton } from '../ui/Button.tsx'
import { turning } from './ContextMenu.tsx'
import { PageNumber } from './Controls.tsx'
import { mayNow, openPanel, openRail, takeTool, useFrame, useHost, useMay, type Host } from './host.ts'
import { markOrTake } from './layers/Marks.tsx'
import { stepped } from './layout.ts'
import { LookPicker } from './LookPicker.tsx'
import type { Tool } from './model.ts'
import { isTaken, QUICK, startSigning } from './Quick.tsx'
import { railsOf } from './Rail.tsx'
import { reading } from './Reading.tsx'

const AT_HAND: ReadonlySet<Tool> = new Set(['note', 'highlight', 'draw'])

function choicesOf(host: Host): Choice[][] {
  const { frame } = host
  const { rail, fit, zoom, page } = frame.get()
  const lists = railsOf(host).map(({ kind, words, sign }): Choice => ({ icon: sign, words, checked: rail === kind, run: () => openRail(host, rail === kind ? null : kind) }))
  return [
    lists,
    [
      { words: ['Fit width', 'Ganze Breite'], checked: fit === 'width', run: () => frame.set({ fit: 'width' }) },
      { words: ['Fit page', 'Ganze Seite'], checked: fit === 'page', run: () => frame.set({ fit: 'page' }) },
      { icon: 'zoom-in', words: ['Zoom in', 'Vergrößern'], run: () => frame.set({ fit: null, zoom: stepped(zoom, 1) }) },
      { icon: 'zoom-out', words: ['Zoom out', 'Verkleinern'], run: () => frame.set({ fit: null, zoom: stepped(zoom, -1) }) },
    ],
    [...(mayNow(host, 'arrange') ? [turning(host, page)] : []), reading(host)],
  ]
}

function More() {
  const host = useHost()
  const say = useWords()
  const button = useRef<HTMLButtonElement>(null)
  const words: Words = ['More', 'Mehr']
  const open = () => void (button.current && choose({ menu: host.surface.menu, say, at: button.current, words }, choicesOf(host)))
  return <IconButton ref={button} icon={Ellipsis} words={words} popup onPress={open} />
}

export function Foot() {
  const host = useHost()
  const say = useWords()
  const { tool, panel } = useFrame((frame) => frame)
  const may = useMay('comment')
  return (
    <div className="foot" role="toolbar" aria-label={say(['Tools', 'Werkzeuge'])}>
      <IconButton icon={LayoutGrid} words={['All tools', 'Alle Werkzeuge']} pressed={panel !== null} onPress={() => openPanel(host, panel ? null : 'all')} />
      {QUICK.filter((entry) => AT_HAND.has(entry.tool)).map((entry) => (
        <IconButton key={entry.tool} icon={entry.icon} words={entry.words} pressed={isTaken(entry, tool)} off={!may} onPress={() => (isTaken(entry, tool) ? takeTool(host, 'select') : markOrTake(host, entry.tool))} />
      ))}
      <IconButton icon={Signature} words={['Sign', 'Unterschreiben']} pressed={tool === 'sign'} off={!may} onPress={() => (tool === 'sign' ? takeTool(host, 'select') : startSigning(host))} />
      <LookPicker />
      <PageNumber />
      <More />
    </div>
  )
}
