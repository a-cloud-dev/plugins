export type Decision = '' | 'waiting' | 'asked' | 'yes' | 'no'

export const SIGNALS_OF: Record<Decision, 'gray' | 'amber' | 'green' | 'red'> = { '': 'gray', waiting: 'amber', asked: 'amber', yes: 'green', no: 'red' }
