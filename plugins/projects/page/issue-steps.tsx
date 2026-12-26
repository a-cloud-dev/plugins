import { IconButton, Text } from '@a-cloud/ui'
import { useTurn } from './act.ts'
import { issueAddress } from './address.ts'
import { Key } from './key.tsx'
import { useText } from './model.ts'
import { neighboursOf } from './walk.ts'

export function Steps({ issue }: { issue: string }) {
  const t = useText()
  const visit = useTurn()
  const found = neighboursOf(issue)
  if (found === null) return null
  const open = (key: string | undefined) => {
    if (key) void visit('get', issueAddress(key.replace(/-\d+$/, ''), key))
  }
  const { at, total, before, after } = found
  return (
    <>
      <Text tone="muted">{`${at} / ${total}`}</Text>
      <IconButton icon="arrow-up" label={t('prj.issue.previous')} disabled={before === undefined} onPress={() => open(before)} />
      <IconButton icon="arrow-down" label={t('prj.issue.next')} disabled={after === undefined} onPress={() => open(after)} />
      <Key keys="k" label={t('prj.issue.previous')} onPress={() => open(before)} />
      <Key keys="j" label={t('prj.issue.next')} onPress={() => open(after)} />
    </>
  )
}
