import type { SurfaceArea } from '@a-cloud/ui/surface'

const STYLE = `
  html, body { margin: 0; background: var(--background); overflow: hidden; }
  img { display: block; width: 96px; height: 96px; border-radius: 50%; object-fit: cover; }
`

export default async function portrait(surface: SurfaceArea<{ alt: string; picture: string }>): Promise<void> {
  const style = document.createElement('style')
  style.textContent = STYLE
  const image = document.createElement('img')
  document.head.append(style)
  const show = async () => {
    const { alt, picture } = surface.data
    image.alt = alt
    if (picture !== '') image.src = picture
    else if (surface.files.includes('photo')) image.src = URL.createObjectURL(new Blob([await surface.read('photo')]))
    if (image.src !== '') document.body.replaceChildren(image)
  }
  surface.onData(() => void show())
  surface.onFiles(() => void show())
  await show()
}
