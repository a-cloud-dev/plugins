import type { SurfaceArea } from '@a-cloud/ui/surface'

export type Frame = { south: number; west: number; north: number; east: number; zoom: number }

export type Spot = { photo: number; file: string; version: string; count: number; latitude: number; longitude: number; south: number; west: number; north: number; east: number }

export type Town = { english: string; german: string; latitude: number; longitude: number; size: number }

export type Words = Record<'closer' | 'farther' | 'everything' | 'one' | 'many' | 'source', string>

export type Shown = { frame: Frame | null; all: Frame | null; spots: Spot[]; towns: Town[]; here: number; note: string; words: Words }

export type Area = SurfaceArea<Shown>

export const sidesOf = ({ south, west, north, east }: Omit<Frame, 'zoom'>): [number, number, number, number] => [south, west, north, east]
