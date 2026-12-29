import '@a-cloud/ui/surface.css'
import { password, text, type SurfaceArea } from '@a-cloud/ui/surface'
import type { KeyData } from './key/types.ts'

const LONGEST = 320

export default function draw(surface: SurfaceArea<KeyData>): void {
  const button = document.createElement('button')
  button.type = 'button'
  button.className = 'ac-button'
  document.body.append(button)
  const show = () => (button.textContent = surface.data.words.enter)

  const ask = async () => {
    const { words, title, why, trouble, isUnfound, isOpen, server, login, outlet } = surface.data
    const incoming = {
      server: text(words.server, { value: server, required: true, maxLength: LONGEST, example: 'imap.example.org' }),
      login: text(words.login, { value: login, required: true, maxLength: LONGEST }),
    }
    const outgoing = { outlet: text(words.outlet, { value: outlet, maxLength: LONGEST, example: 'smtp.example.org' }) }
    const answer = await surface.dialog({
      title,
      ...(why && { description: why }),
      confirm: words.connect,
      ...(trouble && { error: trouble }),
      fields: {
        ...(isUnfound && incoming),
        ...((isUnfound || isOpen) && outgoing),
        password: password(words.password, { required: true, maxLength: LONGEST }),
      },
    })
    if (!answer) return
    const { password: typed, server: inlet = '', login: name = '', outlet: way = '' } = answer.values
    surface.send('key', { password: typed, server: inlet, login: name, outlet: way })
  }
  button.addEventListener('click', () => void ask())
  surface.onFocus(() => button.focus())
  surface.onData(show)
  show()
}
