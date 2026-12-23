import { useEffect, useState } from 'react'
import { useLink, useSave } from './context.ts'
import { Icon } from './icons.tsx'
import type { MessageView } from './link.ts'

const pictures = new Map<string, string>()

export const sizeOf = (bytes: number): string => (bytes >= 1_048_576 ? `${(bytes / 1_048_576).toFixed(1)} MB` : `${Math.max(1, Math.round(bytes / 1024))} KB`)

function usePicture(name: string | null): string | null {
  const { read } = useLink()
  const [address, setAddress] = useState(name === null ? null : (pictures.get(name) ?? null))
  useEffect(() => {
    if (name === null || address !== null) return
    let isGone = false
    read(name).then(
      (bytes) => {
        const made = pictures.get(name) ?? URL.createObjectURL(new Blob([bytes]))
        pictures.set(name, made)
        if (!isGone) setAddress(made)
      },
      () => undefined,
    )
    return () => {
      isGone = true
    }
  }, [name])
  return address
}

export function Attached({ message }: { message: MessageView }) {
  const { files, tell, t } = useLink()
  const save = useSave()
  const { file } = message
  const isPicture = file !== null && (message.kind === 'image' || file.media_type.startsWith('image/'))
  const name = file !== null && isPicture && files.includes(`i:${file.address}`) ? `i:${file.address}` : null
  const picture = usePicture(name)
  if (file === null) return null
  if (name !== null) {
    return (
      <button type="button" className="picture" onClick={() => tell('file', message.id)} aria-label={file.name}>
        {picture === null ? <span className="waiting" /> : <img src={picture} alt={file.name} />}
      </button>
    )
  }
  return (
    <button type="button" className="file" title={t('file.load')} onClick={() => save(message)}>
      <Icon name="file" />
      <span className="name">{file.name}</span>
      {file.size > 0 ? <span className="quiet">{sizeOf(file.size)}</span> : null}
    </button>
  )
}
