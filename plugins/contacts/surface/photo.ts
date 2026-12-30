import type { SurfaceArea } from '@a-cloud/ui/surface'

type Words = Record<'choose' | 'drop' | 'zoom' | 'use' | 'move' | 'broken' | 'other', string>
type Picture = { picture: ImageBitmap | null; scale: number; x: number; y: number }
type View = { enlarge: (scale: number) => void; shift: (x: number, y: number) => void; show: (picture: ImageBitmap) => void; state: Picture }

const SIZE = 480
const VIEW = 260
const MOST = 180_000
const STEP = 10

const STYLE = `
  body { margin: 0; font: 14px/1.5 Inter, sans-serif; color: var(--foreground); background: var(--background); }
  main { display: flex; flex-direction: column; align-items: center; gap: 12px; padding: 4px; min-height: 390px; box-sizing: border-box; justify-content: center; }
  main.over { outline: 2px dashed var(--primary); outline-offset: -4px; border-radius: 8px; }
  canvas { width: ${VIEW}px; height: ${VIEW}px; border-radius: 50%; cursor: grab; touch-action: none; background: var(--muted); }
  canvas:focus-visible, button:focus-visible, input:focus-visible { outline: 2px solid var(--ring, var(--primary)); outline-offset: 2px; }
  button { font: inherit; font-weight: 500; padding: 7px 14px; border-radius: 8px; border: 1px solid var(--border); background: var(--background); color: inherit; cursor: pointer; }
  button.main { background: var(--primary); border-color: var(--primary); color: var(--primary-foreground); }
  label, p { margin: 0; color: var(--muted-foreground); }
  label { display: flex; align-items: center; gap: 8px; }
  input[type=range] { width: 180px; accent-color: var(--primary); }
  .row { display: flex; flex-wrap: wrap; justify-content: center; gap: 8px; }
  [hidden] { display: none !important; }
  [role=alert] { color: var(--destructive); text-align: center; }
`

function make<K extends keyof HTMLElementTagNameMap>(tag: K, properties: Partial<HTMLElementTagNameMap[K]> = {}, ...children: (Node | string)[]): HTMLElementTagNameMap[K] {
  const element = Object.assign(document.createElement(tag), properties)
  element.append(...children)
  return element
}

const clamp = (value: number, low: number, high: number): number => Math.min(high, Math.max(low, value))

function crop(canvas: HTMLCanvasElement, zoom: HTMLInputElement): View {
  const state: Picture = { picture: null, scale: 1, x: 0, y: 0 }
  const pen = canvas.getContext('2d')
  const least = (picture: ImageBitmap) => SIZE / Math.min(picture.width, picture.height)
  const draw = () => {
    const { picture } = state
    if (!picture || !pen) return
    const width = picture.width * least(picture) * state.scale
    const height = picture.height * least(picture) * state.scale
    state.x = clamp(state.x, SIZE - width, 0)
    state.y = clamp(state.y, SIZE - height, 0)
    pen.fillStyle = '#ffffff'
    pen.fillRect(0, 0, SIZE, SIZE)
    pen.drawImage(picture, state.x, state.y, width, height)
  }
  const enlarge = (scale: number) => {
    const grown = clamp(scale, 1, 5) / state.scale
    state.x = SIZE / 2 - (SIZE / 2 - state.x) * grown
    state.y = SIZE / 2 - (SIZE / 2 - state.y) * grown
    state.scale *= grown
    zoom.value = String(state.scale)
    draw()
  }
  const shift = (x: number, y: number) => {
    state.x += x
    state.y += y
    draw()
  }
  const show = (picture: ImageBitmap) => {
    Object.assign(state, { picture, scale: 1 })
    state.x = (SIZE - picture.width * least(picture)) / 2
    state.y = (SIZE - picture.height * least(picture)) / 2
    zoom.value = '1'
    draw()
  }
  return { enlarge, shift, show, state }
}

function written(canvas: HTMLCanvasElement): string {
  let text = ''
  for (const quality of [0.88, 0.75, 0.6, 0.45, 0.3]) {
    text = canvas.toDataURL('image/jpeg', quality)
    if (text.length <= MOST) return text
  }
  return text
}

const ARROWS: Record<string, [number, number]> = { ArrowLeft: [STEP, 0], ArrowRight: [-STEP, 0], ArrowUp: [0, STEP], ArrowDown: [0, -STEP] }

function steer(canvas: HTMLCanvasElement, view: View, use: () => void): void {
  let held: { x: number; y: number } | null = null
  const ratio = SIZE / VIEW
  canvas.onpointerdown = (event) => {
    held = { x: event.clientX, y: event.clientY }
    canvas.setPointerCapture(event.pointerId)
  }
  canvas.onpointermove = (event) => {
    if (!held) return
    view.shift((event.clientX - held.x) * ratio, (event.clientY - held.y) * ratio)
    held = { x: event.clientX, y: event.clientY }
  }
  canvas.onpointerup = () => {
    held = null
  }
  canvas.onwheel = (event) => {
    event.preventDefault()
    view.enlarge(view.state.scale * (event.deltaY < 0 ? 1.08 : 0.92))
  }
  canvas.onkeydown = (event) => {
    const way = ARROWS[event.key]
    if (event.key === 'Enter') use()
    else if (event.key === '+' || event.key === '=') view.enlarge(view.state.scale * 1.1)
    else if (event.key === '-') view.enlarge(view.state.scale * 0.9)
    else if (way) view.shift(...way)
    else return
    event.preventDefault()
  }
}

function build(words: Words) {
  const file = make('input', { type: 'file', accept: 'image/jpeg,image/png,image/webp,image/gif', hidden: true })
  const canvas = make('canvas', { width: SIZE, height: SIZE, tabIndex: 0 })
  canvas.setAttribute('role', 'application')
  canvas.setAttribute('aria-label', words.move)
  const zoom = make('input', { type: 'range', min: '1', max: '5', step: '0.01', value: '1' })
  const use = make('button', { type: 'button', className: 'main', textContent: words.use })
  const other = make('button', { type: 'button', textContent: words.other })
  const choose = make('button', { type: 'button', className: 'main', textContent: words.choose })
  const problem = make('p', { hidden: true })
  problem.setAttribute('role', 'alert')
  const start = make('div', { className: 'row' }, choose, make('p', { textContent: words.drop }))
  start.style.flexDirection = 'column'
  start.style.alignItems = 'center'
  const work = make('main', {}, problem, start)
  const edit: HTMLElement[] = [canvas, make('label', {}, words.zoom, zoom), make('div', { className: 'row' }, other, use)]
  edit.forEach((part) => {
    part.hidden = true
  })
  work.append(...edit, file)
  return { file, canvas, zoom, use, other, choose, problem, start, work, edit }
}

export default function photo(surface: SurfaceArea<Words>): void {
  const words = surface.data
  const parts = build(words)
  const view = crop(parts.canvas, parts.zoom)
  const use = () => surface.send('photo', written(parts.canvas))
  const take = async (blob: Blob | undefined) => {
    if (!blob) return
    try {
      const picture = await createImageBitmap(blob, { imageOrientation: 'from-image' })
      parts.problem.hidden = true
      parts.start.hidden = true
      parts.edit.forEach((part) => {
        part.hidden = false
      })
      view.show(picture)
      parts.canvas.focus()
    } catch {
      parts.problem.textContent = words.broken
      parts.problem.hidden = false
    }
  }
  const pick = () => parts.file.click()
  parts.choose.onclick = pick
  parts.other.onclick = pick
  parts.use.onclick = use
  parts.file.onchange = () => void take(parts.file.files?.[0])
  parts.zoom.oninput = () => view.enlarge(Number(parts.zoom.value))
  steer(parts.canvas, view, use)
  document.addEventListener('paste', (event) => void take(event.clipboardData?.files[0]))
  document.addEventListener('dragover', (event) => {
    event.preventDefault()
    parts.work.classList.add('over')
  })
  document.addEventListener('dragleave', () => parts.work.classList.remove('over'))
  document.addEventListener('drop', (event) => {
    event.preventDefault()
    parts.work.classList.remove('over')
    void take(event.dataTransfer?.files[0])
  })
  document.addEventListener('keydown', (event) => {
    if (event.key === 'Escape') surface.send('cancel', null)
  })
  const given = async () => {
    if (!surface.files.includes('photo')) return
    const bytes = await surface.read('photo').catch(() => new ArrayBuffer(0))
    await take(new Blob([bytes]))
  }
  surface.onFiles(() => void given())
  void given()
  document.head.append(make('style', { textContent: STYLE }))
  document.body.append(parts.work)
  parts.choose.focus()
}
