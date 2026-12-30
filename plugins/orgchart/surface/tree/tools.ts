import { icon, type IconName } from '@a-cloud/ui/surface'

type Tool = { id: string; icon: IconName; label: string; pressed?: boolean }
export type Tools = { tell: (scale: number, isAround: boolean) => void }

export function toolsIn(place: HTMLElement, texts: Record<string, string>, doing: (id: string) => void): Tools {
  const bar = document.createElement('div')
  bar.className = 'tools'
  bar.setAttribute('role', 'toolbar')
  bar.setAttribute('aria-label', texts.tools ?? '')
  const buttons = new Map<string, HTMLButtonElement>()
  const add = ({ id, icon: name, label }: Tool) => {
    const button = document.createElement('button')
    button.className = 'ac-icon-button ac-large'
    button.title = label
    button.setAttribute('aria-label', label)
    button.append(icon(name, { size: 18 }))
    button.addEventListener('click', () => doing(id))
    buttons.set(id, button)
    bar.append(button)
  }
  const size = document.createElement('output')
  add({ id: 'around', icon: 'user', label: texts.around ?? '' })
  add({ id: 'openAll', icon: 'arrow-down', label: texts.openAll ?? '' })
  add({ id: 'closeAll', icon: 'arrow-up', label: texts.closeAll ?? '' })
  bar.append(document.createElement('hr'))
  add({ id: 'out', icon: 'zoom-out', label: texts.zoomOut ?? '' })
  bar.append(size)
  add({ id: 'in', icon: 'zoom-in', label: texts.zoomIn ?? '' })
  add({ id: 'fit', icon: 'border', label: texts.fit ?? '' })
  place.append(bar)
  return {
    tell: (scale, isAround) => {
      size.textContent = `${Math.round(scale * 100)} %`
      buttons.get('around')?.setAttribute('aria-pressed', String(isAround))
    },
  }
}
