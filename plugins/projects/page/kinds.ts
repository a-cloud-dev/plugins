export const AREAS = {
  software: ['scrum', 'kanban', 'bugs', 'testing', 'requirements', 'experiments', 'security', 'delivery'],
  service: ['requests', 'incidents', 'changes', 'access', 'moving', 'maintenance', 'complaints', 'feedback', 'customers'],
  planning: ['milestones', 'launch', 'risks', 'research', 'ideas', 'grants', 'relocation', 'improvements', 'strategy'],
  marketing: ['marketing', 'content', 'design', 'social', 'newsletters', 'website', 'translations', 'audit', 'press', 'film', 'partners'],
  trade: ['sales', 'orders', 'tenders', 'purchasing', 'suppliers', 'stock', 'returns'],
  finance: ['contracts', 'closing', 'invoices', 'expenses', 'budget', 'approvals', 'policies', 'privacy', 'cases', 'rights', 'donations'],
  people: ['hiring', 'onboarding', 'leaving', 'appraisals', 'training', 'travel', 'lessons', 'absences'],
  sites: ['construction', 'snags', 'events', 'rundown', 'club', 'production', 'inspections'],
  own: ['tasks', 'personal', 'meetings'],
}

export type Area = keyof typeof AREAS

export const ALL_AREAS = Object.keys(AREAS) as Area[]

export function kindsOf(area: string): string[] {
  return ALL_AREAS.filter((entry) => area === '' || entry === area).flatMap((entry) => AREAS[entry])
}
