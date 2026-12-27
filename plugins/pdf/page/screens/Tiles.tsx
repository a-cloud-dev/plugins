import { Surface, useState, useSurface, useT, type Json } from '@a-cloud/ui'

export type Tile = { id: string; label: string; icon: string; tone: string; marked?: boolean; held?: boolean }

type Props = { label: string; look: 'ways' | 'pages'; tiles: readonly Tile[]; onMessage: (type: string, data: Json) => void }

const FIRST_HEIGHT = { ways: 134, pages: 180 }
const LEAST = 80
const MOST = 400

export function Tiles({ label, look, tiles, onMessage }: Props) {
  const t = useT()
  const surface = useSurface()
  const [height, setHeight] = useState(FIRST_HEIGHT[look])
  const words = { back: t('row.back'), on: t('row.on'), more: t('file.more'), pin: t('pin'), unpin: t('unpin'), forget: t('forget') }
  const hear = ({ type, data }: { type: string; data: Json }) => (type === 'height' ? setHeight(Math.min(MOST, Math.max(LEAST, Number(data)))) : onMessage(type, data))
  return <Surface name="tiles" label={label} height={height} surface={surface} data={{ look, words, tiles: tiles.map((tile) => ({ ...tile })) }} onMessage={hear} />
}
