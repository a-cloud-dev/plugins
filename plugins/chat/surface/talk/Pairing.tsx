import type { Pairing as Pair } from '../sealed/keys.ts'
import { useLink } from './context.ts'
import { Note, Press } from './Sealed.tsx'

export function Pairing({ pairing: { id, stage, isMine, signs } }: { pairing: Pair }) {
  const { t, sealed: { desk, state } } = useLink()
  const ends = async () => desk?.pairs((keys) => keys.ends(id))
  const isNew = state.stage === 'stranger'
  if (stage === 'asked' && !isMine) {
    return <Note isAlert title={t('sealed.pair.asked')} does={<><Press label={t('sealed.pair.no')} onPress={ends} /><Press isStrong label={t('sealed.pair.yes')} onPress={async () => desk?.pairs((keys) => keys.agrees(id))} /></>}>{t('sealed.pair.askedAbout')}</Note>
  }
  if (stage === 'compare') {
    return (
      <Note title={t('sealed.pair.compare')} does={<><Press label={t('sealed.pair.differ')} onPress={ends} /><Press isStrong label={t('sealed.pair.same')} onPress={async () => desk?.pairs((keys) => keys.matches(id))} /></>}>
        <span className="sealed-signs">{signs.map(({ sign, name }) => <span key={name} role="img" aria-label={name} title={name}>{sign}</span>)}</span>
      </Note>
    )
  }
  const words = stage === 'confirmed' ? 'sealed.pair.confirmed' : stage === 'done' ? (isNew ? 'sealed.pair.fetching' : 'sealed.pair.done') : 'sealed.pair.waiting'
  return <Note does={stage === 'waiting' || stage === 'asked' ? <Press label={t('cancel')} onPress={ends} /> : null}>{t(words)}</Note>
}
