import { describe, expect, it } from 'vitest'
import {
  drainEnergy,
  energyTier,
  initialEnergyForSteps,
  recoveryEarnedMs,
  ENERGY_FLOOR,
  ENERGY_MAX,
  RECOVERY_DELAY_MS,
  RECOVERY_INTERVAL_MS,
} from './energy'

const MIN = 60_000

describe('drainEnergy', () => {
  it('drains 5 per 1000 steps', () => {
    expect(drainEnergy(100, 1000)).toBe(95)
    expect(drainEnergy(95, 2000)).toBe(85)
  })

  it('floors at 10 so the pet never collapses', () => {
    expect(drainEnergy(12, 1000)).toBe(ENERGY_FLOOR)
    expect(drainEnergy(ENERGY_FLOOR, 100_000)).toBe(ENERGY_FLOOR)
  })

  it('handles fractional steps and ignores non-positive deltas', () => {
    expect(drainEnergy(80, 500)).toBeCloseTo(77.5)
    expect(drainEnergy(80, 0)).toBe(80)
    expect(drainEnergy(80, -300)).toBe(80)
  })
})

describe('initialEnergyForSteps', () => {
  it('derives boot energy from cumulative daily steps', () => {
    expect(initialEnergyForSteps(0)).toBe(100)
    expect(initialEnergyForSteps(6000)).toBe(70)
    expect(initialEnergyForSteps(50_000)).toBe(ENERGY_FLOOR)
  })
})

describe('recoveryEarnedMs', () => {
  it('recovers nothing before the 25-minute delay', () => {
    expect(recoveryEarnedMs(0, 24 * MIN)).toBe(0)
    expect(recoveryEarnedMs(0, RECOVERY_DELAY_MS - 1)).toBe(0)
  })

  it('earns +10 at 25 minutes, then every additional 5 minutes', () => {
    expect(recoveryEarnedMs(0, RECOVERY_DELAY_MS)).toBe(10)
    expect(recoveryEarnedMs(0, RECOVERY_DELAY_MS + RECOVERY_INTERVAL_MS - 1)).toBe(10)
    expect(recoveryEarnedMs(0, RECOVERY_DELAY_MS + RECOVERY_INTERVAL_MS)).toBe(20)
    expect(recoveryEarnedMs(0, RECOVERY_DELAY_MS + 3 * RECOVERY_INTERVAL_MS)).toBe(40)
  })

  it('never goes negative for clock skew', () => {
    expect(recoveryEarnedMs(1000, 0)).toBe(0)
  })
})

describe('energyTier', () => {
  it('maps the three tiers at their boundaries', () => {
    expect(energyTier(ENERGY_MAX)).toBe('normal')
    expect(energyTier(70)).toBe('normal')
    expect(energyTier(69.999)).toBe('sleepy')
    expect(energyTier(30)).toBe('sleepy')
    expect(energyTier(29.999)).toBe('tired')
    expect(energyTier(ENERGY_FLOOR)).toBe('tired')
  })
})
