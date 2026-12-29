import { Icon as Sign } from '@a-cloud/ui/surface-react'
import { useEffect, useRef, useState } from 'react'
import type { FileView } from '../../page/generated.ts'
import { signOf } from '../../page/shared/kinds.ts'
import { sizeOf } from '../../page/shared/sizes.ts'
import { useLink } from './context.ts'

const pictures = new Map<string, string>()

type Props = { id: string; file: FileView; isPicture: boolean }

function useBytes(file: FileView) {
  const { read, files, sealed: { desk, opens } } = useLink()
  const name = `d:${file.address}`
  const how = opens.get(file.address)
  const isHere = files.includes(name)
  const take = async (): Promise<Blob> => {
    if (desk === null || how === undefined) throw new Error('library')
    return new Blob([await desk.files.opens(await read(name), how)])
  }
  return { isHere, take }
}

export function SealedFile({ id, file, isPicture }: Props) {
  const { t, tell, locale, around } = useLink()
  const { isHere, take } = useBytes(file)
  const [address, setAddress] = useState(pictures.get(file.address) ?? null)
  const [isBusy, setBusy] = useState(false)
  const [isUnopened, setUnopened] = useState(false)
  const opened = useRef<Blob | null>(null)
  useEffect(() => {
    if (!isPicture || !isHere || address !== null) return
    let isGone = false
    const show = (blob: Blob) => {
      const made = pictures.get(file.address) ?? URL.createObjectURL(blob)
      pictures.set(file.address, made)
      if (!isGone) setAddress(made)
    }
    take().then(show, () => (isGone ? undefined : setUnopened(true)))
    return () => {
      isGone = true
    }
  }, [isPicture, isHere, address])
  const save = async () => {
    if (!isHere) return tell('file', id)
    setBusy(true)
    try {
      opened.current ??= await take()
    } catch {
      setBusy(false)
      return tell('say', t('sealed.file.unopened'))
    }
    setBusy(false)
    await around.download(file.name, opened.current).catch(() => tell('say', t('sealed.file.ready')))
  }
  if (isPicture && !isUnopened && (isHere || address !== null)) {
    return (
      <button type="button" className="picture" title={t('file.load')} aria-label={file.name} onClick={() => void save()}>
        {address === null ? <span className="waiting" /> : <img src={address} alt={file.name} onError={() => setUnopened(true)} />}
      </button>
    )
  }
  return (
    <button type="button" className="file" title={t('file.load')} disabled={isBusy} onClick={() => void save()}>
      <Sign name={signOf(file.media_type, file.name)} size={20} />
      <span className="name">{file.name}</span>
      {file.size > 0 ? <span className="quiet">{sizeOf(file.size, locale)}</span> : null}
    </button>
  )
}
