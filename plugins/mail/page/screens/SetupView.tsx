import { AppHeader, NavItem, NavSection, Page, Stack, Tabs, Toast, useT } from '@a-cloud/ui'
import { AbsenceTab } from '../settings/AbsenceTab.tsx'
import { FiltersTab } from '../settings/FiltersTab.tsx'
import { GeneralTab } from '../settings/GeneralTab.tsx'
import { LabelsTab } from '../settings/LabelsTab.tsx'
import { SignaturesTab } from '../settings/SignaturesTab.tsx'
import { SubscriptionsTab } from '../settings/SubscriptionsTab.tsx'
import { TemplatesTab } from '../settings/TemplatesTab.tsx'
import { useTeller } from '../shared/act.ts'
import { UndoLine } from '../shared/Frame.tsx'
import { placePath, setupPath } from '../shared/paths.ts'
import { SPOTS } from '../shared/places.ts'
import type { Setup } from '../shared/types.ts'

const TABS = { general: GeneralTab, labels: LabelsTab, filters: FiltersTab, signatures: SignaturesTab, templates: TemplatesTab, absence: AbsenceTab, subscriptions: SubscriptionsTab }
type Tab = keyof typeof TABS

export function SetupView(view: Setup) {
  const t = useT()
  const teller = useTeller()
  const tab: Tab = Object.hasOwn(TABS, view.tab) ? (view.tab as Tab) : 'general'
  const Shown = TABS[tab]
  return (
    <Page title={t('settings')} width="readable">
      <AppHeader title={t('settings')}>
        <Tabs label={t('settings')} active={tab} items={Object.keys(TABS).map((id) => ({ id, label: t(`tab.${id}`), to: setupPath(id) }))} />
      </AppHeader>
      <NavSection title={t('nav.mail')}>
        {SPOTS.slice(0, 6).map((spot) => (
          <NavItem key={spot.place} label={t(`place.${spot.place}`)} icon={spot.icon} to={placePath(spot.place)} />
        ))}
      </NavSection>
      <UndoLine teller={teller} />
      <Stack gap={4}>
        <Shown view={view} teller={teller} here={setupPath(tab)} />
      </Stack>
      {teller.message === '' ? null : <Toast message={teller.message} />}
    </Page>
  )
}
