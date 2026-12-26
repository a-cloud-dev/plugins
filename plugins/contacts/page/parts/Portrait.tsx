import { Surface } from '@a-cloud/ui'

type Props = { label: string; picture?: string }

const HEIGHT = 96

export function Portrait({ label, picture = '' }: Props) {
  return <Surface name="portrait" label={label} height={HEIGHT} data={{ alt: label, picture }} files={picture === '' ? { photo: 'photo' } : undefined} />
}
