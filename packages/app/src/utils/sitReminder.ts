import { isReactEventPayload, type ReactEventPayload } from './react'

/** Rust 侧 pet-react 桥只会在 sit_too_long 时附带系统通知（#182），此处只做纯门控。 */
export interface SitReminderPayload extends ReactEventPayload {
  event: 'sit_too_long'
}

/**
 * 三重门控：设置开启 × 系统权限已授予 × 事件确为合法的 sit_too_long 载荷
 * （事件桥视为不可信边界，未知/畸形载荷一律 no-op）。
 */
export function shouldSendSitReminder(
  payload: unknown,
  enabled: boolean,
  permissionGranted: boolean,
): payload is SitReminderPayload {
  return (
    enabled && permissionGranted && isReactEventPayload(payload) && payload.event === 'sit_too_long'
  )
}
