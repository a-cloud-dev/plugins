import { Icon as Sign } from '@a-cloud/ui/surface-react'
import { useEffect, useState } from 'react'
import { isPicture as isPictured, nameOf } from '../../page/shared/carried.ts'
import { signOf } from '../../page/shared/kinds.ts'
import { sizeOf } from '../../page/shared/sizes.ts'
import { useLink, useOpen, useSave } from './context.ts'
import type { MessageView } from './link.ts'
import { SealedFile } from './SealedFile.tsx'

const pictures = new Map<string, string>()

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
  const { files, tell, t, locale } = useLink()
  const save = useSave()
  const { file } = message
  const open = useOpen()
  const isPicture = isPictured(message)
  const name = file !== null && files.includes(`i:${file.address}`) ? `i:${file.address}` : null
  const picture = usePicture(name)
  if (file === null) return null
  if (message.sealed !== null) return <SealedFile key={file.address} id={message.id} file={file} isPicture={isPicture} />
  if (file.hidden) return <p className="file"><Sign name="lock" size={20} /><span className="name">{nameOf(file, t)}</span></p>
  if (name !== null && isPicture) {
    return (
      <button type="button" className="picture" onClick={() => tell('file', message.id)} aria-label={file.name}>
        {picture === null ? <span className="waiting" /> : <img src={picture} alt={file.name} />}
      </button>
    )
  }
  return (
    <button type="button" className="file" title={t(file.node === null ? 'file.load' : 'file.open')} onClick={() => (file.node === null ? save(message) : file.way === '' ? tell('file', message.id) : open(file.way))}>
      {picture === null ? <Sign name={signOf(file.media_type, file.name)} size={20} /> : <img src={picture} alt="" />}
      <span className="name">{file.name}</span>
      {file.size > 0 ? <span className="quiet">{sizeOf(file.size, locale)}</span> : null}
    </button>
  )
}
