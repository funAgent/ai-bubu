/**
 * #74 健康循环 PoC 的纯函数核心：宠物精力模型。
 *
 * 镜像语义——用户干活（步数增长）时宠物精力消耗，连续休息时恢复：
 * 你休息，它才休息。档位映射现有 mood 体系展示，不做数值面板。
 */

export const ENERGY_MAX = 100
/** 活动消耗的地板：宠物不至于"趴窝"影响观感 */
export const ENERGY_FLOOR = 10
/** 每千步消耗的精力 */
export const DRAIN_PER_1000_STEPS = 5
/** 连续无活动达到该时长后开始恢复 */
export const RECOVERY_DELAY_MS = 25 * 60_000
/** 恢复期内每该间隔 +RECOVERY_STEP */
export const RECOVERY_INTERVAL_MS = 5 * 60_000
export const RECOVERY_STEP = 10

export type EnergyTier = 'normal' | 'sleepy' | 'tired'

/** 步数增量驱动的精力消耗；负增量（新一天重置）不在此处理。 */
export function drainEnergy(energy: number, stepDelta: number): number {
  if (stepDelta <= 0) return energy
  const drained = energy - (stepDelta / 1000) * DRAIN_PER_1000_STEPS
  return Math.max(ENERGY_FLOOR, drained)
}

/** 会话启动/磁盘加载时按当日累计步数推导初始精力（忽略当日已发生的恢复，PoC 取近似）。 */
export function initialEnergyForSteps(steps: number): number {
  return Math.min(
    ENERGY_MAX,
    Math.max(ENERGY_FLOOR, ENERGY_MAX - (steps / 1000) * DRAIN_PER_1000_STEPS),
  )
}

/**
 * 从休息开始至今累计应恢复的精力：满 25 分钟时 +10，之后每满 5 分钟再 +10。
 * 返回累计目标增量（调用方与当前值相加并截断到上限）。
 */
export function recoveryEarnedMs(restingSinceMs: number, nowMs: number): number {
  const elapsed = nowMs - restingSinceMs
  if (elapsed < RECOVERY_DELAY_MS) return 0
  const intervals = 1 + Math.floor((elapsed - RECOVERY_DELAY_MS) / RECOVERY_INTERVAL_MS)
  return intervals * RECOVERY_STEP
}

/** 档位映射：≥70 正常 / 30–70 困倦 / <30 需要休息。 */
export function energyTier(energy: number): EnergyTier {
  if (energy >= 70) return 'normal'
  if (energy >= 30) return 'sleepy'
  return 'tired'
}
