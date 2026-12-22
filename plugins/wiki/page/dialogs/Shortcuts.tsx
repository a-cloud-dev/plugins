import { Dialog, Properties, Property, Text, useT } from '@a-cloud/ui'

const KEYS = [
  ['/', 'nav.search'],
  ['c', 'page.new'],
  ['e', 'page.edit'],
  ['m', 'comments.add'],
  ['f', 'page.star'],
  ['w', 'page.watch'],
  ['l', 'labels.edit'],
  ['g d', 'nav.overview'],
  ['g s', 'nav.spaces'],
  ['?', 'keys.title'],
]

export function Shortcuts({ onClose }: { onClose: () => void }) {
  const t = useT()
  return (
    <Dialog title={t('keys.title')} open onClose={onClose}>
      <Properties>
        {KEYS.map(([keys, label]) => (
          <Property key={keys} label={t(label ?? '')}>
            <Text>{keys ?? ''}</Text>
          </Property>
        ))}
      </Properties>
    </Dialog>
  )
}
