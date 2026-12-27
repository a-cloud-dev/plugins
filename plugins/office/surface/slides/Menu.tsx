import { AlignCenter, AlignLeft, Bold, ClipboardPaste, Copy, Italic, Layers, Link2, MessageSquarePlus, PaintBucket, Scissors, SquarePlus, Subtitles, Trash2, Type } from 'lucide-react'
import { useEffect, useRef, useState, type ReactNode } from 'react'
import { useWords } from '../core/words.ts'
import { Combo } from '../ui/Combo.tsx'
import { ControlView, MenuList } from '../ui/Control.tsx'
import { SIZES } from '../ui/look.tsx'
import { Popup } from '../ui/Popup.tsx'
import { button, menu, type Entry } from '../ui/ribbon.ts'
import { deckColour } from './colours.tsx'
import type { Model } from './model.ts'
import { GROUPING, ORDER } from './tabs/common.ts'
import { DIAGRAMS } from './diagrams.ts'

export type Spot = { x: number; y: number; slide?: readonly [number, number] }
type Slip = { word: string; suggestions: readonly string[] }

const LINE: Entry = { line: true }

const CLIPBOARD: readonly Entry[] = [
  { id: 'ui.cut', words: ['Cut', 'Ausschneiden'], icon: Scissors },
  { id: 'ui.copy', words: ['Copy', 'Kopieren'], icon: Copy },
  { id: 'ui.paste', words: ['Paste', 'Einfügen'], icon: ClipboardPaste },
]

function At({ at, label, onClose, children }: { at: Spot; label: string; onClose: () => void; children: ReactNode }) {
  const anchor = useRef<HTMLElement>(null)
  return (
    <>
      <i ref={anchor} style={{ position: 'fixed', left: at.x, top: at.y, width: 0, height: 0 }} />
      <Popup anchor={anchor} label={label} role="dialog" onClose={onClose}>
        {children}
      </Popup>
    </>
  )
}

export function MiniBar({ model }: { model: Model }) {
  const { format } = model.state.status
  const typing = model.state.view.text !== null
  return (
    <div className="mini">
      <Combo words={['Font', 'Schriftart']} value={format.font} width={104} options={model.fonts.map((name) => ({ value: name, label: name, style: { fontFamily: `"${name}"` } }))} free={(text) => text !== ''} onChoose={(family) => model.run({ id: 'format.font', params: { family }, words: ['Font', 'Schriftart'] })} />
      <Combo words={['Font size', 'Schriftgrad']} value={format.size === null ? '' : String(Math.round(format.size))} width={52} options={SIZES.map((pt) => ({ value: String(pt), label: String(pt) }))} free={(text) => Number(text) > 0} onChoose={(size) => model.run({ id: 'format.size', params: { size: Number(size) }, words: ['Font size', 'Schriftgrad'] })} />
      {[
        button('format.bold', ['Bold', 'Fett'], Bold, { on: () => format.bold }),
        button('format.italic', ['Italic', 'Kursiv'], Italic, { on: () => format.italic }),
        button('format.alignLeft', ['Align left', 'Linksbündig'], AlignLeft, { on: () => format.align === 'l' }),
        button('format.alignCenter', ['Centre', 'Zentriert'], AlignCenter, { on: () => format.align === 'ctr' }),
        menu('', ['Font colour', 'Schriftfarbe'], Type, [deckColour(model, 'format.color', ['Font colour', 'Schriftfarbe'])]),
        ...(typing ? [] : [menu('', ['Fill', 'Fülleffekt'], PaintBucket, [deckColour(model, 'shape.fill', ['Fill', 'Fülleffekt'], { words: ['No fill', 'Keine Füllung'], params: { none: true } })])]),
      ].map((control, index) => (
        <ControlView key={index} control={control} size="small" />
      ))}
    </div>
  )
}

const TABLE: readonly Entry[] = [
  { id: 'table.insertRowAbove', words: ['Insert row above', 'Zeile oberhalb einfügen'] },
  { id: 'table.insertRowBelow', words: ['Insert row below', 'Zeile unterhalb einfügen'] },
  { id: 'table.insertColumnLeft', words: ['Insert column left', 'Spalte links einfügen'] },
  { id: 'table.insertColumnRight', words: ['Insert column right', 'Spalte rechts einfügen'] },
  { id: 'table.deleteRow', words: ['Delete row', 'Zeile löschen'] },
  { id: 'table.deleteColumn', words: ['Delete column', 'Spalte löschen'] },
  { id: 'ui.mergeCells', words: ['Merge cells', 'Zellen verbinden'] },
  { id: 'table.split', words: ['Split cells', 'Zellen teilen'] },
  LINE,
]

function objectEntries({ state }: Model): readonly Entry[] {
  const { shape } = state.status
  const own: readonly Entry[] =
    shape?.is === 'chart'
      ? [{ id: 'ui.chartData', words: ['Edit data…', 'Daten bearbeiten …'] }, { id: 'ui.chartTitle', words: ['Chart title…', 'Diagrammtitel …'] }, LINE]
      : shape?.is === 'table'
        ? TABLE
        : shape?.is === 'picture'
          ? [{ id: 'ui.crop', words: ['Crop', 'Zuschneiden'] }, { id: 'ui.changePicture', words: ['Change picture…', 'Bild ändern …'] }, LINE]
          : shape?.data.diagram
            ? [{ id: 'ui.diagramText', words: ['Edit text', 'Text bearbeiten'] }, LINE]
            : [{ id: 'shape.editPoints', words: ['Edit points', 'Punkte bearbeiten'] }, { id: 'shape.setDefault', words: ['Set as default shape', 'Als Standardform festlegen'] }, LINE]
  return [
    ...own,
    ...ORDER,
    ...GROUPING.slice(0, 2),
    LINE,
    { id: 'ui.link', words: ['Link…', 'Link …'], icon: Link2 },
    { id: 'ui.newComment', words: ['New comment…', 'Neuer Kommentar …'], icon: MessageSquarePlus },
    { id: 'ui.altText', words: ['Alt text…', 'Alternativtext …'], icon: Subtitles },
    { id: 'ui.sizePosition', words: ['Size and position…', 'Größe und Position …'] },
    { id: 'ui.format', params: { open: true }, words: ['Format…', 'Formatieren …'], icon: PaintBucket },
  ]
}

const TYPING: readonly Entry[] = [
  { id: 'ui.font', words: ['Font…', 'Schriftart …'], icon: Type },
  { id: 'ui.paragraph', words: ['Paragraph…', 'Absatz …'] },
  { id: 'ui.link', words: ['Link…', 'Link …'], icon: Link2 },
  LINE,
  ...DIAGRAMS.slice(0, 3).map(({ kind, words }): Entry => ({ id: 'smartArt.fromText', params: { kind }, words: [`As a diagram: ${words[0]}`, `Als Diagramm: ${words[1]}`] })),
]

const EMPTY = ({ frame }: Model): readonly Entry[] => [
  { id: 'slide.new', words: ['New slide', 'Neue Folie'], icon: SquarePlus },
  { id: 'slide.reset', words: ['Reset slide', 'Folie zurücksetzen'] },
  { id: 'ui.background', words: ['Format background…', 'Hintergrund formatieren …'], icon: PaintBucket },
  LINE,
  { id: 'ui.toggle', params: { key: 'ruler' }, words: ['Ruler', 'Lineal'], on: () => frame.ruler },
  { id: 'ui.toggle', params: { key: 'gridlines' }, words: ['Gridlines', 'Gitternetzlinien'], on: () => frame.gridlines },
  { id: 'ui.guides', params: { on: !frame.guides }, words: ['Guides', 'Führungslinien'], on: () => frame.guides },
]

function better(slip: Slip | null): readonly Entry[] {
  if (!slip) return []
  const { suggestions, ...place } = slip
  return [
    ...suggestions.slice(0, 5).map((to): Entry => ({ id: 'review.spellingChange', params: { ...place, to }, words: [to, to] })),
    { id: 'spell.ignore', params: { word: slip.word }, words: ['Ignore all', 'Alle ignorieren'] },
    { id: 'ui.learn', params: { word: slip.word }, words: ['Add to dictionary', 'Zum Wörterbuch hinzufügen'] },
    LINE,
  ]
}

export function Menu({ model, at, onClose }: { model: Model; at: Spot; onClose: () => void }) {
  const say = useWords()
  const { view, status } = model.state
  const [slip, setSlip] = useState<Slip | null | undefined>(undefined)
  useEffect(() => void model.session.ask<Slip>('spell.near', { at: at.slide }).then(setSlip), [model.session])
  if (slip === undefined) return null
  const typing = view.text !== null && status.shape?.is !== 'table'
  const own = typing ? TYPING : view.shapes.length ? objectEntries(model) : EMPTY(model)
  return (
    <At at={at} label={say(['Menu', 'Menü'])} onClose={onClose}>
      {view.shapes.length && !model.readOnly ? (
        <>
          <MiniBar model={model} />
          <hr />
        </>
      ) : null}
      <MenuList items={[...better(slip), ...(view.shapes.length ? CLIPBOARD : CLIPBOARD.slice(2)), LINE, ...own]} close={onClose} label={say(['Commands', 'Befehle'])} />
    </At>
  )
}

const SECTION = (section: number): readonly Entry[] => [
  { id: 'ui.renameSection', params: { section }, words: ['Rename section…', 'Abschnitt umbenennen …'] },
  { id: 'section.remove', params: { index: section }, words: ['Remove section', 'Abschnitt entfernen'] },
  { id: 'section.remove', params: { index: section, slides: true }, words: ['Remove section and slides', 'Abschnitt und Folien entfernen'], icon: Trash2 },
  { id: 'section.removeAll', words: ['Remove all sections', 'Alle Abschnitte entfernen'] },
  LINE,
  { id: 'section.move', params: { index: section, to: section - 1 }, words: ['Move section up', 'Abschnitt nach oben'] },
  { id: 'section.move', params: { index: section, to: section + 1 }, words: ['Move section down', 'Abschnitt nach unten'] },
]

export function SlideMenu({ model, at, section, onClose }: { model: Model; at: Spot; section: number | null; onClose: () => void }) {
  const say = useWords()
  const { hidden } = model.state.status
  const entries: readonly Entry[] = [
    { id: 'edit.cut', params: { scope: 'slides' }, words: ['Cut', 'Ausschneiden'], icon: Scissors },
    { id: 'edit.copy', params: { scope: 'slides' }, words: ['Copy', 'Kopieren'], icon: Copy },
    { id: 'edit.paste', params: { scope: 'slides' }, words: ['Paste', 'Einfügen'], icon: ClipboardPaste },
    LINE,
    { id: 'slide.new', words: ['New slide', 'Neue Folie'], icon: SquarePlus },
    { id: 'slide.duplicate', words: ['Duplicate slide', 'Folie duplizieren'] },
    { id: 'edit.delete', params: { scope: 'slides' }, words: ['Delete slide', 'Folie löschen'], icon: Trash2 },
    LINE,
    { id: 'ui.addSection', words: ['Add section…', 'Abschnitt hinzufügen …'], icon: Layers },
    { id: 'slide.reset', words: ['Reset slide', 'Folie zurücksetzen'] },
    { id: 'ui.background', words: ['Format background…', 'Hintergrund formatieren …'], icon: PaintBucket },
    { id: 'slide.hide', words: hidden ? ['Unhide slide', 'Folie einblenden'] : ['Hide slide', 'Folie ausblenden'], on: () => hidden },
  ]
  return (
    <At at={at} label={say(['Menu', 'Menü'])} onClose={onClose}>
      <MenuList items={section === null ? entries : SECTION(section)} close={onClose} label={say(['Commands', 'Befehle'])} />
    </At>
  )
}
