import { onMounted, onUnmounted, watch } from 'vue'
import { usePetStore } from '@/stores/pet'
import {
  drainEnergy,
  initialEnergyForSteps,
  recoveryEarnedMs,
  ENERGY_MAX,
  RECOVERY_STEP,
} from '@/utils/energy'

const IS_DEV = import.meta.env.DEV
const ENERGY_CHECK_INTERVAL_MS = IS_DEV ? 3_000 : 30_000

/**
 * #74 健康循环 PoC：把步数与作息镜像成宠物精力。
 * 消耗随 dailySteps 增长、恢复随连续 idle 时长；mood 展示由 usePetMood
 * 统一判定（精力档位作为困倦的额外条件），本组合式不直接写 mood。
 */
export function usePetEnergy() {
  const petStore = usePetStore()

  let lastSteps: number | null = null
  let restingSince: number | null = null
  let recoveredTotal = 0
  let timer: ReturnType<typeof setInterval> | null = null

  watch(
    () => petStore.dailySteps,
    (steps) => {
      if (lastSteps === null || steps < lastSteps) {
        // 首次可见（启动加载当日步数）或跨天重置：按绝对步数推导，不做增量消耗
        petStore.setEnergy(initialEnergyForSteps(steps))
        recoveredTotal = 0
      } else if (steps > lastSteps) {
        petStore.setEnergy(drainEnergy(petStore.energy, steps - lastSteps))
      }
      lastSteps = steps
    },
  )

  watch(
    () => petStore.movementState,
    (state) => {
      if (state === 'idle') {
        restingSince ??= Date.now()
      } else {
        restingSince = null
        recoveredTotal = 0
      }
    },
  )

  function tick() {
    if (restingSince === null) return
    const earned = recoveryEarnedMs(restingSince, Date.now())
    if (earned <= recoveredTotal) return
    const gain = Math.min(earned - recoveredTotal, RECOVERY_STEP)
    recoveredTotal = earned
    petStore.setEnergy(Math.min(ENERGY_MAX, petStore.energy + gain))
  }

  onMounted(() => {
    if (petStore.movementState === 'idle') {
      restingSince = Date.now()
    }
    timer = setInterval(tick, ENERGY_CHECK_INTERVAL_MS)
  })

  onUnmounted(() => {
    if (timer) {
      clearInterval(timer)
      timer = null
    }
  })

  return {}
}
