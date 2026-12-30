import { icon, type IconName } from '@a-cloud/ui/surface'
import { make, type Words } from '../timeline/types.ts'
import { boxOf } from './box.ts'
import { ALL, isAll, shaped, turnedRight, type Frame } from './frame.ts'
import { preview, type Change } from './writing.ts'

const LONGEST = 1600
const SHAPES = [['free', 0], ['same', -1], ['square', 1], ['4:3', 4 / 3], ['16:9', 16 / 9]] as const

type Shape = (typeof SHAPES)[number]

type Doing = { picture: ImageBitmap; words: Words; onSave: (change: Change) => void; onClose: () => void }

export type Panel = { root: HTMLElement; wait: (isWaiting: boolean) => void; focus: () => void }

function textButton(label: string, className: string, act: () => void): HTMLButtonElement {
  const made = make('button', `ac-button ${className}`, label)
  made.type = 'button'
  made.addEventListener('click', act)
  return made
}

function iconButton(name: IconName, label: string, act: () => void): HTMLButtonElement {
  const made = make('button', 'ac-icon-button', icon(name, { size: 20 }))
  Object.assign(made, { type: 'button', title: label })
  made.setAttribute('aria-label', label)
  made.addEventListener('click', act)
  return made
}

export function panelOf({ picture, words, onSave, onClose }: Doing): Panel {
  let quarters = 0
  let frame: Frame = ALL
  let [chosen]: readonly Shape[] = SHAPES
  let isWaiting = false
  const root = make('div', 'correct')
  const area = make('div', 'area')
  const shapes = make('div', 'shapes')
  root.setAttribute('role', 'group')
  root.setAttribute('aria-label', words.correct)

  const size = () => (quarters % 2 === 0 ? picture : { width: picture.height, height: picture.width })
  const shape = () => {
    const wanted = chosen?.[1] ?? 0
    if (wanted === 0) return undefined
    if (wanted < 0) return 1
    const { width, height } = size()
    return (height > width ? 1 / wanted : wanted) / (width / height)
  }
  const box = boxOf(area, { frame: () => frame, shape, labels: { move: words.moveFrame, pull: words.pullFrame }, onChange: (next) => change(next) })
  const isSame = () => quarters === 0 && isAll(frame)
  const draw = () => {
    box.draw()
    save.disabled = isWaiting || isSame()
    save.textContent = isWaiting ? words.saving : words.save
    for (const button of shapes.children) button.setAttribute('aria-pressed', String(button === buttons.get(chosen)))
  }
  const change = (next: Frame) => {
    if (isWaiting) return
    frame = next
    draw()
  }
  const show = () => {
    const { width, height } = size()
    area.style.setProperty('--shape', String(width / height))
    area.replaceChildren(preview(picture, quarters, LONGEST), box.root)
    draw()
  }
  const turn = (by: number) => () => {
    if (isWaiting) return
    quarters = (quarters + by) % 4
    for (let step = 0; step < by; step += 1) frame = turnedRight(frame)
    show()
  }
  const choose = (next: Shape) => () => {
    chosen = next
    const wanted = shape()
    change(wanted === undefined ? frame : shaped(frame, wanted))
  }
  const named: Readonly<Record<string, string>> = { free: words.free, same: words.sameShape, square: words.square }
  const buttons = new Map<Shape | undefined, HTMLButtonElement>(SHAPES.map((one) => [one, textButton(named[one[0]] ?? one[0], 'ac-text', choose(one))]))
  const save = textButton(words.save, 'ac-filled', () => onSave({ quarters, frame }))
  const cancel = textButton(words.cancel, 'ac-text', onClose)
  const turns = make('div', 'turns', iconButton('undo', words.turnLeft, turn(3)), iconButton('redo', words.turnRight, turn(1)))
  shapes.append(...buttons.values())
  root.append(make('div', 'place', area), make('footer', 'foot', turns, shapes, make('div', 'ends', cancel, save)))
  root.addEventListener('keydown', (event) => {
    if (event.key !== 'Escape') return
    event.stopPropagation()
    if (!isWaiting) onClose()
  })
  show()
  return {
    root,
    wait: (waits) => {
      isWaiting = waits
      cancel.disabled = waits
      draw()
    },
    focus: () => box.root.focus(),
  }
}
