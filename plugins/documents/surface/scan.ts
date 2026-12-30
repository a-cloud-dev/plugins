import '@a-cloud/ui/surface.css'
import type { SurfaceArea } from '@a-cloud/ui/surface'
import './scan.css'
import { type CutWords, cutting } from './parts/cutting.ts'
import { made, show, type Words } from './parts/look.ts'
import { Pages } from './parts/pages.ts'

export type Scan = { words: Words & CutWords }

const KINDS = 'image/jpeg,image/png,image/webp'

const two = (value: number): string => String(value).padStart(2, '0')

const nameOf = (now: Date): string => `Scan ${now.getFullYear()}-${two(now.getMonth() + 1)}-${two(now.getDate())} ${two(now.getHours())}.${two(now.getMinutes())}.pdf`

function picker(isCamera: boolean, onFiles: (files: File[]) => void): HTMLInputElement {
  const input = document.createElement('input')
  input.type = 'file'
  input.accept = KINDS
  input.hidden = true
  if (isCamera) input.setAttribute('capture', 'environment')
  else input.multiple = true
  input.onchange = () => {
    const files = [...(input.files ?? [])]
    input.value = ''
    if (files.length > 0) onFiles(files)
  }
  return input
}

export default function draw(surface: SurfaceArea<Scan>): void {
  const area = document.createElement('main')
  const said = made('said')
  said.setAttribute('role', 'status')
  let isCutting = false

  const tell = () => {
    const word = pages.work ?? pages.trouble
    said.textContent = word ? surface.data.words[word] : ''
    said.hidden = word === null
    said.classList.toggle('wrong', word !== null && word === pages.trouble)
    surface.send('count', pages.shots.length)
    if (!isCutting) show(area, { pages, words: surface.data.words, acts })
  }
  const pages = new Pages(tell)
  const cut = () => {
    if (!pages.shot) return
    isCutting = true
    cutting(area, pages.shot, surface.data.words, (corners) => {
      isCutting = false
      if (corners) void pages.cut(corners)
      else tell()
    })
  }
  const finish = () =>
    void pages.save(async (pdf) => {
      const name = nameOf(new Date())
      surface.send('made', { id: await surface.upload(name, pdf), name })
    })
  const add = (files: File[]) => void pages.add(files)
  const [camera, pictures] = [picker(true, add), picker(false, add)]
  const acts = { photograph: () => camera.click(), choose: () => pictures.click(), cut, finish, leave: () => surface.send('leave') }
  document.body.append(area, said, camera, pictures)
  tell()
}
