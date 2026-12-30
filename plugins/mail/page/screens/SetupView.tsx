import { NavItem, NavSection, Page, Stack, Tabs, Toast, useT } from '@a-cloud/ui'
import { AbsenceTab } from '../settings/AbsenceTab.tsx'
import { AccountsTab } from '../settings/AccountsTab.tsx'
import { DomainsTab } from '../settings/DomainsTab.tsx'
import { FiltersTab } from '../settings/FiltersTab.tsx'
import { GeneralTab } from '../settings/GeneralTab.tsx'
import { ImportTab } from '../settings/ImportTab.tsx'
import { InheritedTab } from '../settings/InheritedTab.tsx'
import { LabelsTab } from '../settings/LabelsTab.tsx'
import { SignaturesTab } from '../settings/SignaturesTab.tsx'
import { SubscriptionsTab } from '../settings/SubscriptionsTab.tsx'
import { TemplatesTab } from '../settings/TemplatesTab.tsx'
import { useTeller } from '../shared/act.ts'
import { placePath, setupPath, stayIn } from '../shared/paths.ts'
import { SPOTS } from '../shared/places.ts'
import type { TabProps } from '../settings/tab.ts'
import type { Setup } from '../shared/types.ts'

const TABS = ['general', 'writing', 'labels', 'filters', 'accounts', 'domains'] as const
type Tab = (typeof TABS)[number]
type Part = (props: TabProps) => ReturnType<typeof GeneralTab> | null

function partsOf(tab: Tab, isConnected: boolean, mayConnect: boolean): Part[] {
  if (tab === 'general') return [GeneralTab]
  if (tab === 'writing') return [SignaturesTab, AbsenceTab, TemplatesTab]
  if (tab === 'labels') return [LabelsTab]
  if (tab === 'filters') return isConnected ? [FiltersTab] : [FiltersTab, SubscriptionsTab]
  if (tab === 'domains') return [DomainsTab]
  return [...(mayConnect ? [AccountsTab] : []), InheritedTab, ...(isConnected ? [] : [ImportTab])]
}

export function SetupView(view: Setup) {
  const isConnected = stayIn(view.frame.person) !== ''
  const t = useT()
  const teller = useTeller()
  const mayConnect = view.frame.may_connect
  const tabs = TABS.filter((id) => (id === 'domains' ? view.signing && !isConnected : !isConnected || id !== 'writing'))
  const tab = tabs.find((id) => id === view.tab) ?? 'general'
  const label = (id: Tab) => t(id === 'accounts' && !mayConnect && view.frame.mailboxes.length === 0 ? 'tab.import' : `tabs.${id}`)
  return (
    <Page title={t('settings')} width="readable">
      <Tabs label={t('settings')} active={tab} items={tabs.map((id) => ({ id, label: label(id), to: setupPath(id) }))} />
      <NavSection title={t('nav.mail')}>
        {SPOTS.slice(0, 6).map((spot) => (
          <NavItem key={spot.place} label={t(`place.${spot.place}`)} icon={spot.icon} to={placePath(spot.place)} />
        ))}
      </NavSection>
      <Stack gap={4}>
        {partsOf(tab, isConnected, mayConnect).map((Part, at) => <Part key={`${tab}:${at}`} view={view} teller={teller} here={setupPath(tab)} />)}
      </Stack>
      {teller.message === '' ? null : <Toast message={teller.message} />}
    </Page>
  )
}
