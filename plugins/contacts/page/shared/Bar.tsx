import { Row } from '@a-cloud/ui'

export function Bar({ children }: { children?: Parameters<typeof Row>[0]['children'] }) {
  return <Row gap={2}>{children}</Row>
}
