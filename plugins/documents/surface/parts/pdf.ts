export type Leaf = { jpeg: Uint8Array; width: number; height: number }

const SHORT = 595.28
const LONG = 841.89
const NEAR = 0.01

function paperOf({ width, height }: Leaf): [number, number] {
  const shape = height / width
  if (Math.abs((shape * SHORT) / LONG - 1) < NEAR) return [SHORT, LONG]
  if (Math.abs((shape * LONG) / SHORT - 1) < NEAR) return [LONG, SHORT]
  const scale = LONG / Math.max(width, height)
  return [Math.round(width * scale * 100) / 100, Math.round(height * scale * 100) / 100]
}

export function pdfOf(leaves: readonly Leaf[]): Uint8Array<ArrayBuffer> {
  const parts: Uint8Array[] = []
  const places: number[] = []
  let length = 0
  const write = (part: string | Uint8Array) => {
    const bytes = typeof part === 'string' ? new TextEncoder().encode(part) : part
    parts.push(bytes)
    length += bytes.length
  }
  const object = (inside: string, stream?: string | Uint8Array) => {
    places.push(length)
    write(`${places.length} 0 obj\n${inside}\n`)
    if (stream !== undefined) {
      write('stream\n')
      write(stream)
      write('\nendstream\n')
    }
    write('endobj\n')
  }
  write('%PDF-1.4\n')
  write(new Uint8Array([37, 226, 227, 207, 211, 10]))
  object('<</Type/Catalog/Pages 2 0 R>>')
  object(`<</Type/Pages/Count ${leaves.length}/Kids[${leaves.map((_, at) => `${3 + at * 3} 0 R`).join(' ')}]>>`)
  leaves.forEach((leaf, at) => {
    const own = 3 + at * 3
    const [wide, high] = paperOf(leaf)
    const show = `q ${wide} 0 0 ${high} 0 0 cm /Page Do Q`
    object(`<</Type/Page/Parent 2 0 R/MediaBox[0 0 ${wide} ${high}]/Contents ${own + 1} 0 R/Resources<</XObject<</Page ${own + 2} 0 R>>>>>>`)
    object(`<</Length ${show.length}>>`, show)
    object(`<</Type/XObject/Subtype/Image/Width ${leaf.width}/Height ${leaf.height}/ColorSpace/DeviceRGB/BitsPerComponent 8/Filter/DCTDecode/Length ${leaf.jpeg.length}>>`, leaf.jpeg)
  })
  const start = length
  write(`xref\n0 ${places.length + 1}\n0000000000 65535 f \n${places.map((place) => `${String(place).padStart(10, '0')} 00000 n \n`).join('')}`)
  write(`trailer\n<</Size ${places.length + 1}/Root 1 0 R>>\nstartxref\n${start}\n%%EOF\n`)
  const whole = new Uint8Array(length)
  let at = 0
  for (const part of parts) {
    whole.set(part, at)
    at += part.length
  }
  return whole
}
