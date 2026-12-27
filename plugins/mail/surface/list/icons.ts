const PATHS = {
  star: ['M12 3.6l2.6 5.3 5.8.8-4.2 4.1 1 5.8L12 16.9l-5.2 2.7 1-5.8L3.6 9.7l5.8-.8z'],
  clip: ['M19.5 11.5l-7.8 7.8a4.6 4.6 0 0 1-6.5-6.5l8.2-8.2a3 3 0 0 1 4.3 4.3l-8.2 8.1a1.5 1.5 0 0 1-2.1-2.1l7.4-7.4'],
  clock: ['M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18z', 'M12 7.5V12l3 2'],
  archive: ['M4 5h16v4H4z', 'M5.5 9v10h13V9', 'M9.5 13h5'],
  trash: ['M4.5 7h15', 'M9 7V4.5h6V7', 'M6.5 7l1 12.5h9l1-12.5'],
  opened: ['M4 10l8-6 8 6v9.5H4z', 'M4 10l8 5.5L20 10'],
  closed: ['M4 6h16v12.5H4z', 'M4 7l8 6 8-6'],
  back: ['M20 12H5', 'M11 6l-6 6 6 6'],
  left: ['M14.5 6l-6 6 6 6'],
  right: ['M9.5 6l6 6-6 6'],
  up: ['M6 14.5l6-6 6 6'],
  down: ['M6 9.5l6 6 6-6'],
  answer: ['M10 6l-6 5.5 6 5.5', 'M4 11.5h9a7 7 0 0 1 7 7'],
  mute: ['M5 9.5v5h3l4.5 3.5V6L8 9.5z', 'M16 10l4 4', 'M20 10l-4 4'],
} as const

export type Glyph = keyof typeof PATHS

const SPACE = 'http://www.w3.org/2000/svg'

export function icon(name: Glyph): SVGSVGElement {
  const drawn = document.createElementNS(SPACE, 'svg')
  drawn.setAttribute('viewBox', '0 0 24 24')
  drawn.setAttribute('aria-hidden', 'true')
  for (const line of PATHS[name]) {
    const path = document.createElementNS(SPACE, 'path')
    path.setAttribute('d', line)
    drawn.append(path)
  }
  return drawn
}
