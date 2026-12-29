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
    const { words, title, trouble, isUnfound, server, login } = surface.data
    const start = { title, confirm: words.connect, ...(trouble && { error: trouble }) }
    const key = password(words.password, { required: true, maxLength: LONGEST })
    if (!isUnfound) {
      const answer = await surface.dialog({ ...start, fields: { password: key } })
      return answer && surface.send('key', { password: answer.values.password, server: '', login: '' })
    }
    const answer = await surface.dialog({
      ...start,
      fields: {
        server: text(words.server, { value: server, required: true, maxLength: LONGEST, example: 'imap.example.org' }),
        login: text(words.login, { value: login, required: true, maxLength: LONGEST }),
        password: key,
      },
    })
    if (answer) surface.send('key', { ...answer.values })
  }
  button.addEventListener('click', () => void ask())
  surface.onFocus(() => button.focus())
  surface.onData(show)
  show()
}
