import type { ListData, Tell } from './types.ts'

type Stand = ListData['stand']

const LEAVING = ['open', 'file', 'key']

export function standOf(list: HTMLElement): Stand {
  const edge = list.getBoundingClientRect().top
  const line = [...list.querySelectorAll<HTMLElement>('.row')].find((one) => one.getBoundingClientRect().bottom > edge)
  return line?.dataset.id === undefined ? null : { id: line.dataset.id, top: Math.round(line.getBoundingClientRect().top - edge) }
}

export function standAgain(list: HTMLElement, stand: Stand, line: HTMLElement | undefined): void {
  if (stand && line) list.scrollTop += line.getBoundingClientRect().top - list.getBoundingClientRect().top - stand.top
}

export function telling(list: HTMLElement, send: Tell): Tell {
  let told = ''
  return (type, data) => {
    const stand = LEAVING.includes(type) ? standOf(list) : null
    const now = JSON.stringify(stand)
    if (stand && now !== told) send('stand', stand)
    if (stand) told = now
    send(type, data)
  }
}
