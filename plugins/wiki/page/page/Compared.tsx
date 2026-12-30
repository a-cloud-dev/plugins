import { Diff, Empty, Stack, Text, useFormat, useT } from '@a-cloud/ui'
import { changes } from '../shared/changes.ts'
import type { DiffLine, LookChange } from '../shared/types.ts'

function Looks({ looks }: { looks: LookChange[] }) {
  const t = useT()
  const { fill } = useFormat()
  if (looks.length === 0) return null
  const told = looks.map((look) => `${t(`history.look.${look.change}`)}: ${t(`history.what.${look.what}`)}${look.text === '' ? '' : ` ${fill('quoted', { text: look.text })}`}`)
  return (
    <Text size="small" tone="muted">
      {told.join(' · ')}
    </Text>
  )
}

export function Compared({ lines }: { lines: DiffLine[] }) {
  const t = useT()
  const { fill } = useFormat()
  if (lines.length === 0) return <Empty title={t('history.same')} />
  return (
    <Stack gap={2}>
      {changes(lines).map((line, at) => {
        if (line.kind === 'changed')
          return (
            <Stack key={at} gap={1}>
              <Diff label={t('history.changed')} before={line.before} after={line.after} />
              <Looks looks={line.looks} />
            </Stack>
          )
        if (line.looks.length > 0)
          return (
            <Stack key={at} gap={1}>
              {line.after === '' ? null : <Text>{line.after}</Text>}
              <Looks looks={line.looks} />
            </Stack>
          )
        return (
          <Text key={at} size="small" tone="muted">
            {line.kind === 'skipped' ? fill('history.skipped', { count: line.after }) : line.after}
          </Text>
        )
      })}
    </Stack>
  )
}
