import { AlignCenter, AlignCenterVertical, AlignEndHorizontal, AlignEndVertical, AlignHorizontalSpaceAround, AlignStartHorizontal, AlignStartVertical, AlignVerticalSpaceAround, BringToFront, ChevronsDown, ChevronsUp, Combine, Eye, FlipHorizontal2, FlipVertical2, Group as GroupSign, Layers, ListTree, RotateCcw, RotateCw, SendToBack, SplitSquareHorizontal, Subtitles } from 'lucide-react'
import { button, menu, type Control, type Entry, type Group } from '../../ui/ribbon.ts'

export const ORDER: readonly Entry[] = [
  { id: 'arrange.bringToFront', words: ['Bring to front', 'In den Vordergrund'], icon: BringToFront },
  { id: 'arrange.bringForward', words: ['Bring forward', 'Eine Ebene nach vorne'], icon: ChevronsUp },
  { id: 'arrange.sendBackward', words: ['Send backward', 'Eine Ebene nach hinten'], icon: ChevronsDown },
  { id: 'arrange.sendToBack', words: ['Send to back', 'In den Hintergrund'], icon: SendToBack },
]

export const GROUPING: readonly Entry[] = [
  { id: 'arrange.group', words: ['Group', 'Gruppieren'], icon: Combine },
  { id: 'arrange.ungroup', words: ['Ungroup', 'Gruppierung aufheben'], icon: SplitSquareHorizontal },
  { id: 'arrange.regroup', words: ['Regroup', 'Gruppierung wiederherstellen'], icon: GroupSign },
]

const edge = (value: string, words: readonly [string, string], icon: typeof AlignCenter): Entry => ({ id: 'arrange.align', params: { edge: value }, words, icon })

const ALIGNING: readonly Entry[] = [
  edge('left', ['Align left', 'Linksbündig'], AlignStartVertical),
  edge('center', ['Align centre', 'Horizontal zentrieren'], AlignCenterVertical),
  edge('right', ['Align right', 'Rechtsbündig'], AlignEndVertical),
  { line: true },
  edge('top', ['Align top', 'Oben ausrichten'], AlignStartHorizontal),
  edge('middle', ['Align middle', 'Vertikal zentrieren'], AlignCenter),
  edge('bottom', ['Align bottom', 'Unten ausrichten'], AlignEndHorizontal),
  { line: true },
  { id: 'arrange.distribute', params: { dir: 'horizontal' }, words: ['Distribute horizontally', 'Horizontal verteilen'], icon: AlignHorizontalSpaceAround },
  { id: 'arrange.distribute', params: { dir: 'vertical' }, words: ['Distribute vertically', 'Vertikal verteilen'], icon: AlignVerticalSpaceAround },
  { line: true },
  { id: 'arrange.align', params: { edge: 'center', to: 'slide' }, words: ['Centre on the slide', 'Auf der Folie zentrieren'] },
]

const TURNING: readonly Entry[] = [
  { id: 'arrange.rotateRight', words: ['Rotate right 90°', 'Rechtsdrehung 90 Grad'], icon: RotateCw },
  { id: 'arrange.rotateLeft', words: ['Rotate left 90°', 'Linksdrehung 90 Grad'], icon: RotateCcw },
  { id: 'arrange.flipVertical', words: ['Flip vertical', 'Vertikal spiegeln'], icon: FlipVertical2 },
  { id: 'arrange.flipHorizontal', words: ['Flip horizontal', 'Horizontal spiegeln'], icon: FlipHorizontal2 },
  { id: 'ui.sizePosition', words: ['More rotation options…', 'Weitere Drehungsoptionen …'] },
]

export const arrangeMenu: Control = menu('', ['Arrange', 'Anordnen'], Layers, [
  { heading: ['Order', 'Reihenfolge'] },
  ...ORDER,
  { heading: ['Groups', 'Gruppen'] },
  ...GROUPING,
  { heading: ['Align', 'Ausrichten'] },
  ...ALIGNING,
  { heading: ['Rotate', 'Drehen'] },
  ...TURNING,
  { line: true },
  { id: 'ui.selection', params: { open: true }, words: ['Selection pane', 'Auswahlbereich'], icon: ListTree },
])

const arranging = (turning: readonly Control[]): Group => ({
  key: 'arrange',
  words: ['Arrange', 'Anordnen'],
  icon: Layers,
  blocks: [
    {
      stack: [
        menu('arrange.bringForward', ['Bring forward', 'Ebene nach vorne'], BringToFront, ORDER.slice(0, 2), { main: true }),
        menu('arrange.sendBackward', ['Send backward', 'Ebene nach hinten'], SendToBack, ORDER.slice(2), { main: true }),
        button('ui.selection', ['Selection pane', 'Auswahlbereich'], Eye),
      ],
    },
    { stack: [menu('', ['Align', 'Ausrichten'], AlignCenter, ALIGNING), menu('', ['Group', 'Gruppieren'], Combine, GROUPING), ...turning] },
  ],
})

export const arrange = arranging([menu('', ['Rotate', 'Drehen'], RotateCw, TURNING)])
export const arrangeFrame = arranging([])
export const described: Group = { key: 'accessibility', words: ['Accessibility', 'Barrierefreiheit'], icon: Subtitles, blocks: [{ big: button('ui.altText', ['Alt text', 'Alternativtext'], Subtitles) }] }
