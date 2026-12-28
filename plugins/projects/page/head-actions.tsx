import { Row, useNarrow, type ComponentProps } from '@a-cloud/ui'

export function HeadActions({ children }: { children: ComponentProps<'Row'>['children'] }) {
  return useNarrow() ? <Row gap={2}>{children}</Row> : <>{children}</>
}
