export type DeckShape = {
  id: number
  name: string
  x: number
  y: number
  w: number
  h: number
  rot: number
  text: string
  placeholder: boolean
  hidden: boolean
  locked: boolean
}

export type DeckSlide = { id: number; name: string; hidden: boolean }

export type DeckView = {
  revision: number
  pages: { w: number; h: number; number: number }[]
  slides: DeckSlide[]
  current: number
  slideSize: { w: number; h: number }
  shapes: DeckShape[]
  selected: number[]
  selectedSlides: number[]
  notes: string
}

export type Point = { x: number; y: number }

export function isDeckView(value: unknown): value is DeckView {
  return typeof value === 'object' && value !== null && 'slides' in value && Array.isArray(value.slides) && 'shapes' in value && Array.isArray(value.shapes) && 'slideSize' in value
}
