import { lazy, Suspense } from 'react'
import type { OfficeEditorProps } from './pageProps'

const EnginePage = lazy(() => import('./engine/EnginePage'))

export function OfficePage({ editor }: { editor: OfficeEditorProps }) {
  return (
    <Suspense fallback={null}>
      <EnginePage editor={editor} />
    </Suspense>
  )
}
