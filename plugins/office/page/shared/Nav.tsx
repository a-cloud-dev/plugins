import { NavItem, NavSection, useT } from '@a-cloud/ui'
import { FACTS, KINDS, type Kind } from './kinds.ts'

export function Nav({ at }: { at: Kind | 'all' | null }) {
  const t = useT()
  return (
    <NavSection>
      <NavItem label={t('all')} icon="folder" to="/" active={at === 'all'} />
      {KINDS.map((kind) => (
        <NavItem key={kind} label={t(FACTS[kind].plural)} icon={FACTS[kind].icon} to={FACTS[kind].path} active={at === kind} />
      ))}
    </NavSection>
  )
}
