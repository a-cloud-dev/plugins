import type { AdoptedBase } from '@/types/api'

export type ResetVerdict = 'ignore' | 'defer' | 'apply'

export class Adoption {
  private epoch: number | null = null
  private saving = 0
  private deferred: number | null = null

  begin(): void {
    this.saving += 1
  }

  reset(epoch: number): ResetVerdict {
    if (epoch === this.epoch) return 'ignore'
    if (this.saving === 0) return 'apply'
    this.deferred = epoch
    return 'defer'
  }

  finish(base: AdoptedBase | null): boolean {
    this.saving = Math.max(0, this.saving - 1)
    if (base) {
      this.epoch = base.epoch
      this.deferred = null
      return false
    }
    const late = this.deferred !== null && this.saving === 0
    if (late) this.deferred = null
    return late
  }
}
