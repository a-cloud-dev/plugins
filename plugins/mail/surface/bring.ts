import '@a-cloud/ui/surface.css'
import './bring.css'
import type { SurfaceArea } from '@a-cloud/ui/surface'
import { Carrier } from './bring/carrier.ts'
import type { BringData } from './bring/types.ts'

export default function draw(surface: SurfaceArea<BringData>): void {
  const { words } = surface.data
  const area = document.createElement('div')
  const button = document.createElement('button')
  const hint = document.createElement('p')
  const trouble = document.createElement('p')
  const field = document.createElement('input')
  area.className = 'area'
  button.type = 'button'
  button.className = 'ac-button'
  button.textContent = words.choose
  hint.textContent = words.drop
  trouble.className = 'trouble'
  trouble.setAttribute('role', 'alert')
  Object.assign(field, { type: 'file', multiple: true, accept: '.mbox,.eml,.mbx', hidden: true })
  area.append(button, hint, trouble, field)
  document.body.append(area)

  const carrier = new Carrier({
    upload: (name, blob) => surface.upload(name, new Blob([blob], { type: 'application/mbox' })),
    send: (piece) => surface.send('piece', piece),
    active: (id) => surface.send('active', id),
    fail: (why) => {
      trouble.textContent = words[why]
    },
  })
  const bring = (files: FileList | null | undefined) => {
    trouble.textContent = ''
    if (files?.length) carrier.add([...files])
  }
  button.addEventListener('click', () => field.click())
  field.addEventListener('change', () => {
    bring(field.files)
    field.value = ''
  })
  addEventListener('dragover', (event) => {
    event.preventDefault()
    area.classList.add('over')
  })
  addEventListener('dragleave', () => area.classList.remove('over'))
  addEventListener('drop', (event) => {
    event.preventDefault()
    area.classList.remove('over')
    bring(event.dataTransfer?.files)
  })
  surface.onFocus(() => button.focus())
  surface.onMessage(({ type, data }) => (type === 'taken' ? carrier.taken(Number(data)) : carrier.refused()))
  surface.onData((data) => carrier.heard(data.imports))
  carrier.heard(surface.data.imports)
}
