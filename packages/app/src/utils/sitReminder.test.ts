import { beforeEach, describe, expect, it } from 'vitest'
import { createPinia, setActivePinia } from 'pinia'
import { shouldSendSitReminder } from './sitReminder'
import { useSettingsStore } from '@/stores/settings'

const sitEvent = { event: 'sit_too_long', provider: 'claude-code', durationSecs: 3000 }

describe('shouldSendSitReminder', () => {
  it('sends only for a valid sit_too_long payload with setting on and permission granted', () => {
    expect(shouldSendSitReminder(sitEvent, true, true)).toBe(true)
  })

  it.each([
    ['setting off', false, true],
    ['permission denied', true, false],
    ['both off', false, false],
  ])('blocks when %s', (_name, enabled, granted) => {
    expect(shouldSendSitReminder(sitEvent, enabled, granted)).toBe(false)
  })

  it.each([
    null,
    {},
    { event: 'work_done', provider: 'a', durationSecs: 10 },
    { event: 'sit_too_long', provider: ' ', durationSecs: 10 },
    { event: 'sit_too_long', provider: 'a', durationSecs: -1 },
    { event: 'sit_too_long', provider: 'a', durationSecs: 1.5 },
  ])('ignores malformed or non-sit payload %j', (payload) => {
    expect(shouldSendSitReminder(payload, true, true)).toBe(false)
  })
})

describe('settings store sit reminder flag', () => {
  beforeEach(() => {
    localStorage.clear()
    setActivePinia(createPinia())
  })

  it('defaults to off and persists when toggled', async () => {
    const settings = useSettingsStore()
    expect(settings.sitReminderEnabled).toBe(false)

    settings.sitReminderEnabled = true
    await Promise.resolve()

    const saved = JSON.parse(localStorage.getItem('aibubu-settings') ?? '{}')
    expect(saved.sitReminderEnabled).toBe(true)
  })
})
