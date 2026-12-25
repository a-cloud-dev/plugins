export const AREAS = {
  software: ['scrum', 'kanban', 'bugs', 'testing', 'requirements', 'experiments', 'security'],
  service: ['requests', 'incidents', 'changes', 'access', 'moving', 'maintenance', 'complaints', 'feedback', 'customers'],
  planning: ['milestones', 'launch', 'risks', 'research', 'ideas', 'grants', 'relocation', 'improvements'],
  marketing: ['marketing', 'content', 'design', 'social', 'newsletters', 'website', 'translations', 'audit', 'press', 'film'],
  trade: ['sales', 'orders', 'tenders', 'purchasing', 'suppliers', 'stock'],
  finance: ['contracts', 'closing', 'invoices', 'expenses', 'budget', 'approvals', 'policies', 'privacy', 'cases', 'rights'],
  people: ['hiring', 'onboarding', 'leaving', 'appraisals', 'training', 'travel', 'lessons'],
  sites: ['construction', 'snags', 'events', 'rundown', 'club'],
  own: ['tasks', 'personal', 'meetings'],
}

export type Area = keyof typeof AREAS

export const ALL_AREAS = Object.keys(AREAS) as Area[]

export function kindsOf(area: string): string[] {
  return ALL_AREAS.filter((entry) => area === '' || entry === area).flatMap((entry) => AREAS[entry])
}
