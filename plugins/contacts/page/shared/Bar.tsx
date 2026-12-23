import { Row, Stack, Text } from '@a-cloud/ui'

type Props = { hint?: string; children?: Parameters<typeof Row>[0]['children'] }

export function Bar({ hint, children }: Props) {
  return (
    <Row gap={2} align="end">
      {hint === undefined ? null : (
        <Stack>
          <Text tone="muted">{hint}</Text>
        </Stack>
      )}
      {children}
    </Row>
  )
}
