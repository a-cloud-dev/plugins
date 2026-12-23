import { BookOpen, ChevronDown, ChevronUp, Maximize, Minus, MoveHorizontal, Plus, RotateCw } from 'lucide-react'
import { useEffect, useRef, useState } from 'react'
import { useWords } from '../core/words.ts'
import { IconButton } from '../ui/Button.tsx'
import { turnTo, useFrame, useHost, useMay, useSession } from './host.ts'
import { stepped, type Fit } from './layout.ts'
import { Form } from '../ui/Form.tsx'
import { Popup } from '../ui/Popup.tsx'
import { DisplayItems } from './Reading.tsx'

function PageNumber() {
  const host = useHost()
  const say = useWords()
  const page = useFrame((frame) => frame.page)
  const pages = useSession((state) => state.view.pages)
  const [text, setText] = useState('1')
  useEffect(() => setText(String(page + 1)), [page])
  const go = () => {
    const wanted = Math.min(pages.length, Math.max(1, Number(text) || page + 1))
    setText(String(wanted))
    if (wanted - 1 !== page) host.go({ page: wanted - 1 })
  }
  return (
    <Form
      className="number"
      aria-label={say(['Go to a page', 'Zu einer Seite gehen'])}
      onSubmit={() => {
        go()
      }}
    >
      <input inputMode="numeric" aria-label={say([`Page, ${pages.length} in all`, `Seite, ${pages.length} insgesamt`])} value={text} onFocus={(event) => event.currentTarget.select()} onChange={(event) => setText(event.currentTarget.value)} onBlur={go} />
      <span>{pages.length}</span>
    </Form>
  )
}

function Display() {
  const say = useWords()
  const button = useRef<HTMLButtonElement>(null)
  const [open, setOpen] = useState(false)
  return (
    <>
      <IconButton ref={button} icon={BookOpen} words={['Page display', 'Seitenanzeige']} className="display" popup expanded={open} onPress={() => setOpen(!open)} />
      {open ? (
        <Popup anchor={button} label={say(['Page display', 'Seitenanzeige'])} onClose={() => setOpen(false)}>
          <DisplayItems onDone={() => setOpen(false)} />
        </Popup>
      ) : null}
    </>
  )
}

export function Controls() {
  const host = useHost()
  const say = useWords()
  const { zoom, fit, page } = useFrame((frame) => frame)
  const pages = useSession((state) => state.view.pages.length)
  const may = useMay('arrange')
  const by = (way: 1 | -1) => host.frame.set({ fit: null, zoom: stepped(zoom, way) })
  const fits = (to: Fit) => host.frame.set({ fit: fit === to ? null : to })
  return (
    <div className="controls" role="toolbar" aria-orientation="vertical" aria-label={say(['Page and zoom', 'Seite und Zoom'])}>
      <PageNumber />
      <IconButton icon={ChevronUp} words={['Previous page', 'Vorige Seite']} keys="PageUp" off={page === 0} onPress={() => turnTo(host, -1)} />
      <IconButton icon={ChevronDown} words={['Next page', 'Nächste Seite']} keys="PageDown" off={page >= pages - 1} onPress={() => turnTo(host, 1)} />
      <hr />
      <Display />
      <IconButton icon={RotateCw} words={['Turn this page', 'Diese Seite drehen']} off={!may} onPress={() => void host.session.act({ on: 'sheet', do: 'turn', pages: [page], by: 90 })} />
      <IconButton icon={MoveHorizontal} words={['Fit width', 'Ganze Breite']} keys="Mod+2" pressed={fit === 'width'} onPress={() => fits('width')} />
      <IconButton icon={Maximize} words={['Fit page', 'Ganze Seite']} keys="Mod+0" pressed={fit === 'page'} onPress={() => fits('page')} />
      <IconButton icon={Plus} words={['Zoom in', 'Vergrößern']} keys="Mod+Plus" onPress={() => by(1)} />
      <button type="button" className="percent" title={say(['Actual size', 'Originalgröße'])} onClick={() => host.frame.set({ fit: null, zoom: 1 })}>
        {Math.round(zoom * 100)} %
      </button>
      <IconButton icon={Minus} words={['Zoom out', 'Verkleinern']} keys="Mod+-" onPress={() => by(-1)} />
    </div>
  )
}
