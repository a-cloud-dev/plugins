import { NavItem, NavSection, Page, Stack, Tabs, Toast, useT } from '@a-cloud/ui'
import { AbsenceTab } from '../settings/AbsenceTab.tsx'
import { AccountsTab } from '../settings/AccountsTab.tsx'
import { FiltersTab } from '../settings/FiltersTab.tsx'
import { GeneralTab } from '../settings/GeneralTab.tsx'
import { ImportTab } from '../settings/ImportTab.tsx'
import { LabelsTab } from '../settings/LabelsTab.tsx'
import { SignaturesTab } from '../settings/SignaturesTab.tsx'
import { SubscriptionsTab } from '../settings/SubscriptionsTab.tsx'
import { TemplatesTab } from '../settings/TemplatesTab.tsx'
import { useTeller } from '../shared/act.ts'
import { placePath, setupPath, stayIn } from '../shared/paths.ts'
import { SPOTS } from '../shared/places.ts'
import type { Setup } from '../shared/types.ts'

const TABS = { general: GeneralTab, labels: LabelsTab, filters: FiltersTab, signatures: SignaturesTab, templates: TemplatesTab, absence: AbsenceTab, subscriptions: SubscriptionsTab, import: ImportTab, accounts: AccountsTab }
type Tab = keyof typeof TABS
const THERE = ['general', 'labels', 'filters', 'accounts']

export function SetupView(view: Setup) {
  const isConnected = stayIn(view.frame.person) !== ''
  const t = useT()
  const teller = useTeller()
  const tab: Tab = Object.hasOwn(TABS, view.tab) ? (view.tab as Tab) : 'general'
  const Shown = TABS[tab]
  const tabs = Object.keys(TABS).filter((id) => (id !== 'accounts' || view.frame.may_connect) && (!isConnected || THERE.includes(id)))
  return (
    <Page title={t('settings')} width="readable">
      <Tabs label={t('settings')} active={tab} items={tabs.map((id) => ({ id, label: t(`tab.${id}`), to: setupPath(id) }))} />
      <NavSection title={t('nav.mail')}>
        {SPOTS.slice(0, 6).map((spot) => (
          <NavItem key={spot.place} label={t(`place.${spot.place}`)} icon={spot.icon} to={placePath(spot.place)} />
        ))}
      </NavSection>
      <Stack gap={4}>
        <Shown view={view} teller={teller} here={setupPath(tab)} />
      </Stack>
      {teller.message === '' ? null : <Toast message={teller.message} />}
    </Page>
  )
}
