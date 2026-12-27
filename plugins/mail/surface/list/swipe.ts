const START = 12
const FAR = 90

export function swipes(line: HTMLElement, done: () => void): void {
  const sheet = line.querySelector<HTMLElement>('.sheet') ?? line
  let from: { x: number; y: number } | null = null
  let moved = 0
  const still = () => {
    from = null
    line.classList.add('slid')
    line.classList.remove('sliding', 'leftwards')
    sheet.style.transform = ''
  }
  line.addEventListener('pointerdown', (event) => {
    if (event.pointerType !== 'touch') return
    from = { x: event.clientX, y: event.clientY }
    moved = 0
    line.classList.remove('slid')
  })
  line.addEventListener('pointermove', (event) => {
    if (!from) return
    moved = event.clientX - from.x
    if (Math.abs(event.clientY - from.y) > START && Math.abs(moved) < START) return still()
    if (Math.abs(moved) <= START) return
    line.classList.add('sliding')
    line.classList.toggle('leftwards', moved < 0)
    line.classList.toggle('far', Math.abs(moved) > FAR)
    sheet.style.transform = `translateX(${moved}px)`
  })
  line.addEventListener('pointerup', () => {
    const far = from !== null && Math.abs(moved) > FAR
    still()
    if (far) done()
  })
  line.addEventListener('pointercancel', still)
  line.addEventListener(
    'click',
    (event) => {
      if (Math.abs(moved) > START) event.stopPropagation()
      moved = 0
    },
    true,
  )
}
