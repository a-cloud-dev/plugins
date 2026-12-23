import { NavItem, NavSection, useT } from '@a-cloud/ui'

export function Nav({ active }: { active: boolean }) {
  const t = useT()
  return (
    <NavSection>
      <NavItem label={t('all')} icon="folder" to="/" active={active} />
    </NavSection>
  )
}
