import { Row, Stack, Text, useNarrow } from '@a-cloud/ui'

export function Inset({ children }: { children: Parameters<typeof Stack>[0]['children'] }) {
  return (
    <Row gap={useNarrow() ? 4 : 6}>
      <Text>{''}</Text>
      <Stack gap={3}>{children}</Stack>
      <Text>{''}</Text>
    </Row>
  )
}
