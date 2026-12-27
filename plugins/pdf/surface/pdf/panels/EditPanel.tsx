import { AlignCenter, AlignJustify, AlignLeft, AlignRight, Bold, Crop, Droplets, ImagePlus, Italic, Link, PanelTop, PenLine, Replace, RotateCw, Trash2, Type } from 'lucide-react'
import { useWords } from '../../core/words.ts'
import { IconButton } from '../../ui/Button.tsx'
import { useDraft } from '../draft.ts'
import { useFrame, useHost, useMay } from '../host.ts'
import { useContent } from '../layers/Content.tsx'
import { Colors } from '../LookPicker.tsx'
import type { Letters, TextBlock } from '../model.ts'
import { pickedFiles } from '../picked.ts'
import { addPicture } from '../placing.ts'
import { replaceIn } from '../replacing.ts'
import { PanelFrame } from './Panel.tsx'
import { ToolList, type Choice } from './ToolList.tsx'

const TOOLS: readonly Choice[] = [
  { tool: 'content', words: ['Change text and pictures', 'Text und Bilder ändern'], icon: PenLine },
  { tool: 'addText', words: ['Add text', 'Text hinzufügen'], icon: Type },
  { tool: 'link', words: ['Links', 'Verweise'], icon: Link },
  { tool: 'crop', words: ['Crop page', 'Seite zuschneiden'], icon: Crop },
]
const ALIGNS = [
  { align: 'left', words: ['Left', 'Links'], icon: AlignLeft },
  { align: 'center', words: ['Centre', 'Zentriert'], icon: AlignCenter },
  { align: 'right', words: ['Right', 'Rechts'], icon: AlignRight },
  { align: 'justify', words: ['Justified', 'Blocksatz'], icon: AlignJustify },
] as const

function Size({ size, onSize }: { size: number; onSize: (size: number) => void }) {
  const say = useWords()
  const { text, write, finish } = useDraft(String(Math.round(size * 10) / 10), (words) => Number(words) >= 1 && onSize(Number(words)))
  return <input type="number" min={4} max={200} step={0.5} aria-label={say(['Size', 'Größe'])} value={text} onChange={(event) => write(event.currentTarget.value)} onBlur={finish} onKeyDown={(event) => event.key === 'Enter' && finish()} />
}

function Format({ page, block }: { page: number; block: TextBlock }) {
  const { session, frame } = useHost()
  const say = useWords()
  const change = (letters: Letters, text = block.text) => void session.act({ on: 'content', do: 'text', page, block: block.block, text, letters })
  const remove = () => {
    frame.set({ piece: null })
    change({}, '')
  }
  if (block.fixed) return <p className="soft">{say(['This text is part of a clipping and cannot be changed.', 'Dieser Text gehört zu einem Ausschnitt und lässt sich nicht ändern.'])}</p>
  return (
    <div className="format" role="group" aria-label={say(['Chosen text', 'Gewählter Text'])}>
      <h3>{say(['Chosen text', 'Gewählter Text'])}</h3>
      <div className="tools">
        <select aria-label={say(['Font', 'Schrift'])} value="" onChange={(event) => change({ face: event.currentTarget.value as 'sans' })}>
          <option value="" disabled>
            {block.font}
          </option>
          <option value="sans">Helvetica</option>
          <option value="serif">Times</option>
          <option value="mono">Courier</option>
        </select>
        <Size key={block.size} size={block.size} onSize={(size) => change({ size })} />
      </div>
      <div className="tools">
        <IconButton icon={Bold} words={['Bold', 'Fett']} pressed={block.bold} onPress={() => change({ bold: !block.bold })} />
        <IconButton icon={Italic} words={['Italic', 'Kursiv']} pressed={block.italic} onPress={() => change({ italic: !block.italic })} />
        {ALIGNS.map(({ align, words, icon }) => (
          <IconButton key={align} icon={icon} words={words} onPress={() => change({ align })} />
        ))}
        <IconButton icon={Trash2} words={['Delete', 'Löschen']} onPress={remove} />
      </div>
      <Colors value={block.color} onChange={(color) => change({ color })} />
    </div>
  )
}

function Chosen() {
  const piece = useFrame((frame) => frame.piece)
  const content = useContent(piece?.page ?? 0, piece?.kind === 'text')
  const block = content?.blocks.find(({ block: at }) => at === piece?.at)
  return piece && block ? <Format page={piece.page} block={block} /> : null
}

function Cropping({ page }: { page: number }) {
  const { session, frame } = useHost()
  const say = useWords()
  const everywhere = useFrame((held) => held.everywhere)
  const whole = () => void session.act({ on: 'sheet', do: 'crop', pages: everywhere ? session.store.get().view.pages.map((_, at) => at) : [page], area: null })
  return (
    <div className="format">
      <label className="check">
        <input type="checkbox" checked={everywhere} onChange={(event) => frame.set({ everywhere: event.currentTarget.checked })} />
        {say(['All pages', 'Alle Seiten'])}
      </label>
      <button type="button" onClick={whole}>
        {say(['Show the whole page again', 'Wieder die ganze Seite zeigen'])}
      </button>
    </div>
  )
}

const HINTS = {
  content: ['Click a text or a picture. Click again to write.', 'Klicke auf einen Text oder ein Bild. Klicke noch einmal, um zu schreiben.'],
  addText: ['Draw a box for the text.', 'Zieh einen Rahmen für den Text auf.'],
  link: ['Draw a box over what should lead somewhere. Click a link to change it.', 'Zieh einen Rahmen über das, was irgendwohin führen soll. Klicke auf einen Verweis, um ihn zu ändern.'],
  crop: ['Draw a box around what should stay.', 'Zieh einen Rahmen um das, was bleiben soll.'],
} as const

export function EditPanel() {
  const host = useHost()
  const say = useWords()
  const may = useMay('change')
  const { tool, page } = useFrame((frame) => frame)
  const picture = async () => {
    const [file] = await pickedFiles('image/png,image/jpeg')
    if (file) await addPicture(host, file)
  }
  const more = [
    { words: ['Add a picture', 'Bild hinzufügen'], icon: ImagePlus, run: () => void picture() },
    { words: ['Find and replace', 'Suchen und ersetzen'], icon: Replace, run: () => replaceIn(host) },
    { words: ['Header and page numbers', 'Kopfzeile und Seitenzahlen'], icon: PanelTop, run: () => host.frame.set({ dialog: 'header' }) },
    { words: ['Watermark', 'Wasserzeichen'], icon: Droplets, run: () => host.frame.set({ dialog: 'watermark' }) },
    { words: ['Rotate this page', 'Diese Seite drehen'], icon: RotateCw, run: () => void host.session.act({ on: 'sheet', do: 'turn', pages: [page], by: 90 }) },
  ] as const
  const hint = tool in HINTS ? HINTS[tool as keyof typeof HINTS] : null
  return (
    <PanelFrame words={['Edit', 'Bearbeiten']}>
      {may ? null : <p className="soft">{say(['This file may not be changed.', 'Diese Datei darf nicht geändert werden.'])}</p>}
      <ToolList label={['On the page', 'Auf der Seite']} choices={TOOLS} off={!may} />
      {hint ? <p className="soft">{say(hint)}</p> : null}
      {tool === 'crop' ? <Cropping page={page} /> : null}
      <Chosen />
      <div className="tool-list" role="group" aria-label={say(['Add', 'Hinzufügen'])}>
        <h3>{say(['Add', 'Hinzufügen'])}</h3>
        {more.map(({ words, icon: Icon, run }) => (
          <button key={words[0]} type="button" disabled={!may} onClick={run}>
            <Icon size={18} strokeWidth={1.75} aria-hidden />
            {say(words)}
          </button>
        ))}
      </div>
    </PanelFrame>
  )
}
