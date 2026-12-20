import type { ReactNode } from 'react'
import SuiteLayout from './SuiteLayout'
import { WikiShell } from '@/features/wiki/light'

export const wikiLayout = (page: ReactNode) => (
  <SuiteLayout>
    <WikiShell>{page}</WikiShell>
  </SuiteLayout>
)
