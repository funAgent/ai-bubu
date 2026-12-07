import { onMounted, onUnmounted } from 'vue'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { isPermissionGranted, sendNotification } from '@tauri-apps/plugin-notification'
import { useSettingsStore } from '@/stores/settings'
import { useI18n } from '@/composables/useI18n'
import { shouldSendSitReminder } from '@/utils/sitReminder'

/**
 * #182 久坐提醒二期：sit_too_long 事件到达且设置开启、系统权限已授予时发系统通知。
 * 权限被拒（未在系统设置允许）则静默降级为仅宠物动画，不打扰用户。
 * Rust 侧 30 分钟冷却已限频，这里不做二次节流。
 */
export function useSitReminder() {
  const settings = useSettingsStore()
  const { t } = useI18n()
  let unlisten: UnlistenFn | null = null
  let mounted = true

  onMounted(async () => {
    try {
      const fn = await listen('pet-react', async (event) => {
        let granted: boolean
        try {
          granted = await isPermissionGranted()
        } catch (err) {
          console.error('Failed to check notification permission:', err)
          return
        }
        if (shouldSendSitReminder(event.payload, settings.sitReminderEnabled, granted)) {
          try {
            sendNotification({ title: t('sitReminderTitle'), body: t('sitReminderBody') })
          } catch (err) {
            console.error('Failed to send sit reminder notification:', err)
          }
        }
      })
      if (mounted) {
        unlisten = fn
      } else {
        fn()
      }
    } catch (err) {
      console.error('Failed to listen for sit reminder events:', err)
    }
  })

  onUnmounted(() => {
    mounted = false
    unlisten?.()
  })

  return {}
}
