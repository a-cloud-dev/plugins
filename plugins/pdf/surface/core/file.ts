export type KeptStamp = { name: string; picture: string; width: number; height: number }
export type OpenFile = { file: string; name: string; version: string; size: number; page: number; writable: boolean; person: string; signature: string | null; stamps: KeptStamp[]; habits: Record<string, string>; tool: 'combine' | 'scan' | null }
