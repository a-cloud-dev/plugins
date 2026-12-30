import { make, type Words } from '../timeline/types.ts'
import { KNOBS, PLAIN, type Knob, type Light } from './light.ts'

const MOST = 100

export type Sliders = { root: HTMLElement; wait: (isWaiting: boolean) => void }

export function slidersOf(words: Words, onChange: (light: Light) => void): Sliders {
  let light = PLAIN
  const names: Readonly<Record<Knob, string>> = { bright: words.bright, contrast: words.contrast, colour: words.colour, warmth: words.warmth }
  const fields = KNOBS.map((knob) => {
    const field = make('input', '')
    Object.assign(field, { type: 'range', min: -MOST, max: MOST, step: 1, value: 0 })
    field.setAttribute('aria-label', names[knob])
    const told = make('output', '', '0')
    field.addEventListener('input', () => {
      light = { ...light, [knob]: field.valueAsNumber / MOST }
      told.value = field.value
      reset.disabled = false
      onChange(light)
    })
    field.addEventListener('keydown', (event) => event.key !== 'Escape' && event.stopPropagation())
    return { field, told, row: make('label', 'slider', make('span', '', names[knob]), field, told) }
  })
  const reset = make('button', 'ac-button ac-text', words.reset)
  Object.assign(reset, { type: 'button', disabled: true })
  reset.addEventListener('click', () => {
    light = PLAIN
    for (const { field, told } of fields) {
      field.value = '0'
      told.value = '0'
    }
    fields[0]?.field.focus()
    reset.disabled = true
    onChange(light)
  })
  return {
    root: make('div', 'sliders', ...fields.map(({ row }) => row), reset),
    wait: (isWaiting) => {
      for (const { field } of fields) field.disabled = isWaiting
    },
  }
}
