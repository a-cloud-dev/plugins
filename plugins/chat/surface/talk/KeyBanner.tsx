import { useEffect, useState } from 'react'
import type { Made } from '../sealed/keys.ts'
import { Refused } from '../sealed/post.ts'
import { codeOf } from '../sealed/shelf.ts'
import { useCopy, useLink } from './context.ts'
import { RELAYED } from './keys.ts'
import { Pairing } from './Pairing.tsx'
import { Note, Press } from './Sealed.tsx'

type Stage = 'asks' | 'keeps' | 'failed'

function useRecovery(onDone: () => void) {
  const { t, around, sealed: { desk } } = useLink()
  const copy = useCopy()
  const [made, setMade] = useState<Made | null>(null)
  const [stage, setStage] = useState<Stage>('asks')
  const makes = async (): Promise<Made> => {
    const key = made ?? (await desk?.makesRecovery())
    if (!key) throw new Refused('library')
    setMade(key)
    return key
  }
  const keeps = async (key: Made) => {
    setStage('keeps')
    try {
      await desk?.savesRecovery(key)
      onDone()
    } catch (error) {
      const isVoid = codeOf(error) === 'voidKey'
      setStage(isVoid ? 'asks' : 'failed')
      if (!isVoid) return
      setMade(null)
      throw error
    }
  }
  const copies = async () => {
    const key = await makes()
    if (await copy(key.key, 'sealed.key.copied')) await keeps(key)
  }
  const asFile = async () => {
    const key = await makes()
    await around.download(t('sealed.key.file'), new Blob([`${t('sealed.key.about')}\n\n${key.key}\n`], { type: 'text/plain' })).catch(() => {
      throw new Refused('noFile')
    })
    await keeps(key)
  }
  return { made, stage, makes, copies, asFile, again: async () => (made ? keeps(made) : undefined) }
}

function RecoveryKey({ onDone }: { onDone: () => void }) {
  const { t } = useLink()
  const { made, stage, makes, copies, asFile, again } = useRecovery(onDone)
  const [isShown, setShown] = useState(false)
  if (stage === 'keeps') return <Note title={t('sealed.key.title')}>{t('sealed.key.keeping')}</Note>
  if (stage === 'failed') return <Note isAlert title={t('sealed.key.unkept')} does={<Press isStrong label={t('sealed.again')} onPress={again} />}>{t('sealed.key.unkeptHow')}</Note>
  const show = async () => {
    if (!isShown) await makes()
    setShown(!isShown)
  }
  return (
    <Note title={t('sealed.key.title')} does={<><Press label={t(isShown ? 'sealed.key.hide' : 'sealed.key.show')} onPress={show} /><Press label={t('sealed.key.copy')} onPress={copies} /><Press isStrong label={t('sealed.key.save')} onPress={asFile} /></>}>
      {t(isShown ? 'sealed.key.where' : 'sealed.key.without')} {isShown && made ? <code className="sealed-key" tabIndex={0}>{made.key}</code> : null}
    </Note>
  )
}

export function KeyBanner() {
  const { sealed: { state } } = useLink()
  const [isAsked, setAsked] = useState(false)
  useEffect(() => {
    const relayed = (event: Event) => (event instanceof CustomEvent && event.detail === 'newKey' ? setAsked(true) : undefined)
    addEventListener(RELAYED, relayed)
    return () => removeEventListener(RELAYED, relayed)
  }, [])
  if (state.pairing) return <Pairing pairing={state.pairing} />
  return isAsked || !state.isSaved ? <RecoveryKey onDone={() => setAsked(false)} /> : null
}
