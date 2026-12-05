import {
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
  type MouseEvent as RMouseEvent,
  type PointerEvent as RPointerEvent,
} from 'react'
import {
  Sliders,
  Zap,
  Layers,
  Activity,
  RotateCcw,
  RefreshCw,
  Play,
  Square,
  Trash2,
  CheckCircle2,
  AlertTriangle,
  MousePointerClick,
  Send,
} from 'lucide-react'
import '../he.css'
import { BoardRender, type KeyOverlay } from './BoardRender'
import type { KeyDef } from '../lib/keymap'
import { AK820MAX_KEY_LAYOUT, getMaxKeyByHidUsage, getMaxKeyBySlot } from '../lib/ak820maxLayout'
import { HFD_MAX_DEADZONE_MM, HFD_MAX_DKS, HFD_MATRIX_SLOTS } from '../lib/hfdProtocol'
import { useI18n } from '../lib/i18n'
import type {
  HfdCalibrationState,
  HfdDeviceInfo,
  HfdDksActionState,
  HfdDksEntry,
  HfdDksStageTuple,
  HfdGameMode,
  HfdKeyBinding,
  HfdMagneticAxisRT,
  HfdTravelSample,
  HeProfile,
} from '../lib/types'

export interface HePanelProps {
  isLive: boolean
  deviceInfo: HfdDeviceInfo | null
  profile: HeProfile
  calibration: HfdCalibrationState
  travelSamples: Record<number, HfdTravelSample>
  busy?: boolean
  error?: string | null
  is24gSleeping?: boolean
  is24gDisconnected?: boolean
  onApplyMagneticRT: (entries: HfdMagneticAxisRT[]) => Promise<void>
  onApplyGameMode: (gm: HfdGameMode) => Promise<void>
  onApplyKeymap: (keymap: Record<number, HfdKeyBinding>) => Promise<void>
  onApplyDks: (dks: HfdDksEntry[]) => Promise<void>
  onRefreshAll: () => Promise<unknown>
  onStartCalibration: () => Promise<void>
  onStopCalibration: () => Promise<void>
  onClearCalibration: () => Promise<void>
  onStartSimulation: () => Promise<void>
  onStopSimulation: () => Promise<void>
  onSimulateTravel?: (slot: number, mm: number) => void
  onStatus?: (message: string, type?: 'success' | 'error' | 'info') => void
}

type HeSubTab = 'actuation' | 'advanced' | 'calibration'
type AdvMode = 'DKS' | 'SOCD' | 'RS' | 'MT' | 'TGL' | 'END' | 'MPT'

const MIN_TRIGGER_TRIP = 0.1
const MAX_TRIGGER_TRIP = 3.3
const DEFAULT_TRIGGER_TRIP = 1.2
const MAX_DEMO_TRAVEL = 3.5

const PRESET_WASD = [34, 49, 50, 51]
const PRESET_QWER_ASDF = [33, 34, 35, 36, 49, 50, 51, 52]
const ALL_HE_SLOTS = AK820MAX_KEY_LAYOUT.map(k => k.value)
const ADVANCED_PAGES = new Set<string>(['DKS', 'SOCD', 'RS', 'MT', 'TGL', 'END', 'MPT'])

const AXIS_OPTIONS = [
  { value: 1, labelKey: 'he.axisDef' as const },
  { value: 2, labelKey: 'he.axisJade' as const },
  { value: 3, labelKey: 'he.axisKing' as const },
  { value: 4, labelKey: 'he.axis13' as const },
  { value: 5, labelKey: 'he.axis9' as const },
]

interface HidKeyOption {
  code: number
  label: string
}

const HID_KEY_OPTIONS: readonly HidKeyOption[] = (() => {
  const seen = new Set<number>()
  const list: HidKeyOption[] = []
  for (const k of AK820MAX_KEY_LAYOUT) {
    if (k.keyCode > 0 && !seen.has(k.keyCode)) {
      seen.add(k.keyCode)
      list.push({ code: k.keyCode, label: k.name || k.label })
    }
  }
  const extras: HidKeyOption[] = [
    { code: 70, label: 'Print Screen' },
    { code: 71, label: 'Scroll Lock' },
    { code: 72, label: 'Pause' },
    { code: 73, label: 'Insert' },
    { code: 101, label: 'Menu' },
  ]
  for (const ex of extras) {
    if (!seen.has(ex.code)) {
      seen.add(ex.code)
      list.push(ex)
    }
  }
  return list
})()

function hidLabel(code?: number): string {
  if (!code) return '—'
  const hit = HID_KEY_OPTIONS.find(k => k.code === code)
  if (hit) return hit.label
  return `0x${code.toString(16).toUpperCase().padStart(2, '0')}`
}

function slotLabel(slot: number): string {
  return getMaxKeyBySlot(slot)?.name ?? `#${slot}`
}

function clamp(v: number, lo: number, hi: number): number {
  if (!Number.isFinite(v)) return lo
  return Math.max(lo, Math.min(hi, v))
}

function roundStep(v: number, decimals = 2): number {
  const f = 10 ** decimals
  return Math.round(v * f) / f
}

function emptyDksDraft(index: number): HfdDksEntry {
  return {
    index,
    makeValue1: 1.6,
    makeValue2: 3.0,
    breakValue1: 3.0,
    breakValue2: 1.6,
    actions: [0, 0, 0, 0],
    stageStates: [
      [0, 0, 0, 0],
      [0, 0, 0, 0],
      [0, 0, 0, 0],
      [0, 0, 0, 0],
    ],
  }
}

function normalizeRtEntry(entry?: HfdMagneticAxisRT): HfdMagneticAxisRT {
  return {
    axisType: entry?.axisType ?? 0,
    isWholeFast: Boolean(entry?.isWholeFast),
    isRampageMode: Boolean(entry?.isRampageMode),
    triggerKeyStroke:
      entry && entry.triggerKeyStroke > 0
        ? clamp(entry.triggerKeyStroke, MIN_TRIGGER_TRIP, MAX_TRIGGER_TRIP)
        : DEFAULT_TRIGGER_TRIP,
    pressRT: entry ? clamp(entry.pressRT, 0, 2.0) : 0,
    releaseRT: entry ? clamp(entry.releaseRT, 0, 2.0) : 0,
  }
}

export function HePanel({
  isLive,
  deviceInfo,
  profile,
  calibration,
  travelSamples,
  busy = false,
  error = null,
  is24gSleeping = false,
  is24gDisconnected = false,
  onApplyMagneticRT,
  onApplyGameMode,
  onApplyKeymap,
  onApplyDks,
  onRefreshAll,
  onStartCalibration,
  onStopCalibration,
  onClearCalibration,
  onStartSimulation,
  onStopSimulation,
  onSimulateTravel,
  onStatus,
}: HePanelProps) {
  const { t } = useI18n()
  const [subTab, setSubTab] = useState<HeSubTab>('actuation')
  const [selectedSlots, setSelectedSlots] = useState<number[]>([34]) // Default: W
  const [saving, setSaving] = useState(false)
  const [actionMsg, setActionMsg] = useState<{ text: string; kind: 'ok' | 'err' } | null>(null)

  const rtPrecision = deviceInfo?.rtPrecision ?? profile.deviceInfo?.rtPrecision ?? 0
  const rtStep = rtPrecision > 0 ? 0.005 : 0.01

  const selectedSet = useMemo(() => new Set(selectedSlots), [selectedSlots])
  const primarySlot = selectedSlots[0] ?? AK820MAX_KEY_LAYOUT[0].value

  // --- Multi-key selection (Click, Ctrl/Meta-click, Shift-click, Pointer drag) ---
  const lastClickedRef = useRef<number | null>(34)
  const dragActiveRef = useRef(false)
  const dragDraggedRef = useRef(false)
  const dragOriginRef = useRef<number | null>(null)
  const dragVisitedRef = useRef<Set<number>>(new Set())
  const dragBaseRef = useRef<number[]>([])

  useEffect(() => {
    let resetTimer: ReturnType<typeof setTimeout> | undefined
    const endDrag = () => {
      dragActiveRef.current = false
      if (dragDraggedRef.current) {
        if (resetTimer !== undefined) clearTimeout(resetTimer)
        resetTimer = setTimeout(() => {
          dragDraggedRef.current = false
        }, 0)
      }
    }
    window.addEventListener('pointerup', endDrag)
    window.addEventListener('pointercancel', endDrag)
    return () => {
      if (resetTimer !== undefined) clearTimeout(resetTimer)
      window.removeEventListener('pointerup', endDrag)
      window.removeEventListener('pointercancel', endDrag)
    }
  }, [])

  const handleKeyPointerDown = useCallback((k: KeyDef, e: RPointerEvent<HTMLButtonElement>) => {
    if (e.button !== 0) return
    dragActiveRef.current = true
    dragDraggedRef.current = false
    dragOriginRef.current = k.id
    dragVisitedRef.current = new Set([k.id])
    dragBaseRef.current = e.ctrlKey || e.metaKey || e.shiftKey ? selectedSlots : []
  }, [selectedSlots])

  const handleKeyPointerEnter = useCallback((k: KeyDef) => {
    if (!dragActiveRef.current) return
    if (dragOriginRef.current !== null && k.id !== dragOriginRef.current) {
      dragDraggedRef.current = true
    }
    if (!dragDraggedRef.current) return
    dragVisitedRef.current.add(k.id)
    setSelectedSlots(Array.from(new Set([...dragBaseRef.current, ...dragVisitedRef.current])))
  }, [])

  const handleKeyClick = useCallback((k: KeyDef, e?: RMouseEvent<HTMLButtonElement>) => {
    if (dragDraggedRef.current) {
      dragDraggedRef.current = false
      return
    }
    if (e?.shiftKey && lastClickedRef.current !== null) {
      const idxA = ALL_HE_SLOTS.indexOf(lastClickedRef.current)
      const idxB = ALL_HE_SLOTS.indexOf(k.id)
      if (idxA >= 0 && idxB >= 0) {
        const lo = Math.min(idxA, idxB)
        const hi = Math.max(idxA, idxB)
        const range = ALL_HE_SLOTS.slice(lo, hi + 1)
        setSelectedSlots(prev =>
          e.ctrlKey || e.metaKey ? Array.from(new Set([...prev, ...range])) : range,
        )
        return
      }
    }
    if (e?.ctrlKey || e?.metaKey) {
      setSelectedSlots(prev =>
        prev.includes(k.id) ? prev.filter(s => s !== k.id) : [...prev, k.id],
      )
      lastClickedRef.current = k.id
      return
    }
    setSelectedSlots([k.id])
    lastClickedRef.current = k.id
  }, [])

  // --- Draft state for Actuation / RT & Global GameMode ---
  const [draftRT, setDraftRT] = useState<HfdMagneticAxisRT>(() =>
    normalizeRtEntry(profile.magneticAxisRT[34]),
  )
  const [draftGm, setDraftGm] = useState<HfdGameMode>(() => profile.gameMode)

  useEffect(() => {
    setDraftRT(normalizeRtEntry(profile.magneticAxisRT[primarySlot]))
  }, [primarySlot, profile.magneticAxisRT])

  useEffect(() => {
    setDraftGm(profile.gameMode)
  }, [profile.gameMode])

  // --- Draft state for Advanced Keys ---
  const [advMode, setAdvMode] = useState<AdvMode>('DKS')
  const [dksDraft, setDksDraft] = useState<HfdDksEntry>(() => emptyDksDraft(0))
  const [socdMode, setSocdMode] = useState<1 | 2 | 3 | 4>(3)
  const [pairKey1, setPairKey1] = useState<number>(4) // HID A
  const [pairKey2, setPairKey2] = useState<number>(7) // HID D
  const [mtTapCode, setMtTapCode] = useState<number>(44) // Space
  const [mtHoldCode, setMtHoldCode] = useState<number>(225) // L-Shift
  const [mtHoldMs, setMtHoldMs] = useState<number>(200)
  const [tglCode, setTglCode] = useState<number>(26) // W
  const [endPressCode, setEndPressCode] = useState<number>(26) // W
  const [endReleaseCode, setEndReleaseCode] = useState<number>(44) // Space
  const [mptStages, setMptStages] = useState<{ codes: [number, number, number]; depths: [number, number, number] }>({
    codes: [26, 225, 0],
    depths: [0.6, 1.8, 3.0],
  })

  const findFreeDksIndexFor = useCallback((slot: number): number => {
    const existingBinding = profile.keymap[slot]
    if (existingBinding?.page === 'DKS' && existingBinding.dksIndex !== undefined) {
      return clamp(existingBinding.dksIndex, 0, HFD_MAX_DKS - 1)
    }
    const used = new Set<number>()
    for (const b of Object.values(profile.keymap)) {
      if (b.page === 'DKS' && b.dksIndex !== undefined) used.add(b.dksIndex)
    }
    for (const d of profile.dks) used.add(d.index)
    for (let i = 0; i < HFD_MAX_DKS; i++) {
      if (!used.has(i)) return i
    }
    return 0
  }, [profile.dks, profile.keymap])

  useEffect(() => {
    const binding = profile.keymap[primarySlot]
    if (!binding || !ADVANCED_PAGES.has(binding.page)) {
      const selKey = getMaxKeyBySlot(primarySlot)
      if (selKey && selKey.keyCode > 0) {
        setTglCode(selKey.keyCode)
        setEndPressCode(selKey.keyCode)
      }
      setDksDraft(emptyDksDraft(findFreeDksIndexFor(primarySlot)))
      return
    }
    const mode = binding.page as AdvMode
    setAdvMode(mode)
    if (mode === 'DKS') {
      const idx = clamp(binding.dksIndex ?? binding.value ?? 0, 0, HFD_MAX_DKS - 1)
      const existing = profile.dks.find(d => d.index === idx)
      setDksDraft(existing ? { ...existing, actions: [...existing.actions] as [number, number, number, number], stageStates: existing.stageStates.map(r => [...r] as HfdDksStageTuple) as [HfdDksStageTuple, HfdDksStageTuple, HfdDksStageTuple, HfdDksStageTuple] } : emptyDksDraft(idx))
    } else if (mode === 'SOCD') {
      setSocdMode(binding.socdMode ?? 3)
      setPairKey1(binding.key1 ?? 4)
      setPairKey2(binding.key2 ?? 7)
    } else if (mode === 'RS') {
      setPairKey1(binding.key1 ?? 4)
      setPairKey2(binding.key2 ?? 7)
    } else if (mode === 'MT') {
      setMtTapCode(binding.tapKeyCode ?? 44)
      setMtHoldCode(binding.holdKeyCode ?? 225)
      setMtHoldMs(clamp(binding.holdTimeMs ?? 400, 10, 1000))
    } else if (mode === 'TGL') {
      setTglCode(binding.keyCode ?? binding.value ?? 26)
    } else if (mode === 'END') {
      setEndPressCode(binding.pressKeyCode ?? 26)
      setEndReleaseCode(binding.releaseKeyCode ?? 44)
    } else if (mode === 'MPT') {
      const rt = profile.magneticAxisRT[primarySlot]
      setMptStages({
        codes: [
          binding.stage1KeyCode ?? 0,
          binding.stage2KeyCode ?? 0,
          binding.stage3KeyCode ?? 0,
        ],
        depths: [
          rt?.triggerKeyStroke && rt.triggerKeyStroke > 0 ? rt.triggerKeyStroke : 0.6,
          rt?.pressRT && rt.pressRT > 0 ? rt.pressRT : 1.8,
          rt?.releaseRT && rt.releaseRT > 0 ? rt.releaseRT : 3.0,
        ],
      })
    }
  }, [primarySlot, profile.keymap, profile.dks, profile.magneticAxisRT, findFreeDksIndexFor])

  // --- Shared action runner with status feedback ---
  const runAction = useCallback(async (fn: () => Promise<void>, successText?: string) => {
    setSaving(true)
    setActionMsg(null)
    try {
      await fn()
      const msg = successText ?? t(isLive ? 'he.saved' : 'he.savedDemo')
      setActionMsg({ text: msg, kind: 'ok' })
      onStatus?.(msg, 'success')
    } catch (e) {
      const msg = e instanceof Error ? e.message : String(e)
      setActionMsg({ text: msg, kind: 'err' })
      onStatus?.(msg, 'error')
    } finally {
      setSaving(false)
    }
  }, [isLive, onStatus, t])

  // --- Actuation & RT Handlers ---
  const applyRtToSlots = (slots: readonly number[]) => {
    if (slots.length === 0) return
    const next = Array.from({ length: HFD_MATRIX_SLOTS }, (_, i) =>
      profile.magneticAxisRT[i] ? { ...profile.magneticAxisRT[i] } : {
        axisType: 0,
        isWholeFast: false,
        isRampageMode: false,
        triggerKeyStroke: 0,
        pressRT: 0,
        releaseRT: 0,
      },
    )
    for (const s of slots) {
      if (s < 0 || s >= HFD_MATRIX_SLOTS) continue
      next[s] = {
        axisType: draftRT.axisType,
        isWholeFast: draftRT.isWholeFast,
        isRampageMode: draftRT.isRampageMode,
        triggerKeyStroke: roundStep(clamp(draftRT.triggerKeyStroke, MIN_TRIGGER_TRIP, MAX_TRIGGER_TRIP), 3),
        pressRT: roundStep(clamp(draftRT.pressRT, 0, 2.0), 3),
        releaseRT: roundStep(clamp(draftRT.releaseRT, 0, 2.0), 3),
      }
    }
    void runAction(() => onApplyMagneticRT(next))
  }

  const rtEnabled = draftRT.pressRT > 0 || draftRT.releaseRT > 0
  const toggleRt = (on: boolean) => {
    setDraftRT(prev => ({
      ...prev,
      pressRT: on ? (prev.pressRT > 0 ? prev.pressRT : 0.3) : 0,
      releaseRT: on ? (prev.releaseRT > 0 ? prev.releaseRT : 0.3) : 0,
      isWholeFast: on ? prev.isWholeFast : false,
    }))
  }

  const applyGlobalGameMode = () => {
    const next: HfdGameMode = {
      ...profile.gameMode,
      topDeadZone: roundStep(clamp(draftGm.topDeadZone, 0, HFD_MAX_DEADZONE_MM), 2),
      bottomDeadZone: roundStep(clamp(draftGm.bottomDeadZone, 0, HFD_MAX_DEADZONE_MM), 2),
      stabilityMode: draftGm.stabilityMode ? 1 : 0,
      autoCalibration: draftGm.autoCalibration ? 1 : 0,
    }
    void runAction(() => onApplyGameMode(next))
  }

  // --- Advanced Key Handlers ---
  const cycleDksCell = (stageIdx: number, actionIdx: number) => {
    setDksDraft(prev => {
      const nextStages = prev.stageStates.map((row, s) =>
        s === stageIdx
          ? (row.map((val, a) => (a === actionIdx ? ((val + 1) % 3) as HfdDksActionState : val)) as HfdDksStageTuple)
          : row,
      ) as [HfdDksStageTuple, HfdDksStageTuple, HfdDksStageTuple, HfdDksStageTuple]
      return { ...prev, stageStates: nextStages }
    })
  }

  const invalidPair = (advMode === 'SOCD' || advMode === 'RS') && pairKey1 === pairKey2

  const handleBindAdvanced = () => {
    if (invalidPair) return
    const targetSlots = selectedSlots.length > 0 ? selectedSlots : [primarySlot]
    void runAction(async () => {
      const nextKeymap = { ...profile.keymap }
      if (advMode === 'DKS') {
        const slotToBind = targetSlots[0]
        const idx = dksDraft.index >= 0 && dksDraft.index < HFD_MAX_DKS
          ? dksDraft.index
          : findFreeDksIndexFor(slotToBind)
        const entry: HfdDksEntry = {
          ...dksDraft,
          index: idx,
          keySlot: slotToBind,
        }
        const nextDks = [...profile.dks.filter(d => d.index !== idx), entry].sort((a, b) => a.index - b.index)
        nextKeymap[slotToBind] = { page: 'DKS', dksIndex: idx, value: idx, param1: idx }
        await onApplyDks(nextDks)
        await onApplyKeymap(nextKeymap)
        return
      }
      if (advMode === 'SOCD' || advMode === 'RS') {
        if (pairKey1 === pairKey2) return
        const binding: HfdKeyBinding = advMode === 'SOCD'
          ? { page: 'SOCD', socdMode, key1: pairKey1, key2: pairKey2 }
          : { page: 'RS', key1: pairKey1, key2: pairKey2 }
        const slot1 = getMaxKeyByHidUsage(pairKey1)?.value
        const slot2 = getMaxKeyByHidUsage(pairKey2)?.value
        if (slot1 !== undefined) nextKeymap[slot1] = binding
        if (slot2 !== undefined) nextKeymap[slot2] = binding
        if (slot1 === undefined && slot2 === undefined) {
          for (const s of targetSlots) nextKeymap[s] = binding
        }
        await onApplyKeymap(nextKeymap)
        return
      }
      if (advMode === 'MT') {
        const binding: HfdKeyBinding = {
          page: 'MT',
          tapKeyCode: mtTapCode,
          holdKeyCode: mtHoldCode,
          holdTimeMs: clamp(mtHoldMs, 10, 1000),
        }
        for (const s of targetSlots) nextKeymap[s] = binding
        await onApplyKeymap(nextKeymap)
        return
      }
      if (advMode === 'TGL') {
        const binding: HfdKeyBinding = { page: 'TGL', keyCode: tglCode, value: tglCode }
        for (const s of targetSlots) nextKeymap[s] = binding
        await onApplyKeymap(nextKeymap)
        return
      }
      if (advMode === 'END') {
        const binding: HfdKeyBinding = {
          page: 'END',
          pressKeyCode: endPressCode,
          releaseKeyCode: endReleaseCode,
        }
        for (const s of targetSlots) nextKeymap[s] = binding
        await onApplyKeymap(nextKeymap)
        return
      }
      if (advMode === 'MPT') {
        const binding: HfdKeyBinding = {
          page: 'MPT',
          stage1KeyCode: mptStages.codes[0],
          stage2KeyCode: mptStages.codes[1],
          stage3KeyCode: mptStages.codes[2],
        }
        const nextRt = Array.from({ length: HFD_MATRIX_SLOTS }, (_, i) =>
          profile.magneticAxisRT[i] ? { ...profile.magneticAxisRT[i] } : {
            axisType: 0,
            isWholeFast: false,
            isRampageMode: false,
            triggerKeyStroke: 0,
            pressRT: 0,
            releaseRT: 0,
          },
        )
        for (const s of targetSlots) {
          nextKeymap[s] = binding
          nextRt[s] = {
            ...nextRt[s],
            triggerKeyStroke: roundStep(clamp(mptStages.depths[0], MIN_TRIGGER_TRIP, MAX_TRIGGER_TRIP), 2),
            pressRT: roundStep(clamp(mptStages.depths[1], 0, MAX_TRIGGER_TRIP), 2),
            releaseRT: roundStep(clamp(mptStages.depths[2], 0, MAX_TRIGGER_TRIP), 2),
          }
        }
        await onApplyMagneticRT(nextRt)
        await onApplyKeymap(nextKeymap)
      }
    })
  }

  const handleClearAdvancedSlot = (slot: number) => {
    void runAction(async () => {
      const nextKeymap = { ...profile.keymap }
      const existing = nextKeymap[slot]
      delete nextKeymap[slot]
      if ((existing?.page === 'SOCD' || existing?.page === 'RS') && existing.key1 && existing.key2) {
        const p1 = getMaxKeyByHidUsage(existing.key1)?.value
        const p2 = getMaxKeyByHidUsage(existing.key2)?.value
        if (p1 !== undefined && nextKeymap[p1]?.page === existing.page) delete nextKeymap[p1]
        if (p2 !== undefined && nextKeymap[p2]?.page === existing.page) delete nextKeymap[p2]
      }
      if (existing?.page === 'DKS' && existing.dksIndex !== undefined) {
        const stillUsed = Object.values(nextKeymap).some(
          b => b.page === 'DKS' && b.dksIndex === existing.dksIndex,
        )
        if (!stillUsed) {
          await onApplyDks(profile.dks.filter(d => d.index !== existing.dksIndex))
        }
      }
      if (existing?.page === 'MPT' && profile.magneticAxisRT[slot]) {
        const nextRt = Array.from({ length: HFD_MATRIX_SLOTS }, (_, i) =>
          profile.magneticAxisRT[i] ? { ...profile.magneticAxisRT[i] } : {
            axisType: 0,
            isWholeFast: false,
            isRampageMode: false,
            triggerKeyStroke: 0,
            pressRT: 0,
            releaseRT: 0,
          },
        )
        nextRt[slot] = {
          ...nextRt[slot],
          triggerKeyStroke: DEFAULT_TRIGGER_TRIP,
          pressRT: 0,
          releaseRT: 0,
        }
        await onApplyMagneticRT(nextRt)
      }
      await onApplyKeymap(nextKeymap)
    })
  }

  const activeAdvancedBindings = useMemo(() => {
    const out: { slot: number; binding: HfdKeyBinding; summary: string }[] = []
    for (const k of AK820MAX_KEY_LAYOUT) {
      const b = profile.keymap[k.value]
      if (!b || !ADVANCED_PAGES.has(b.page)) continue
      let summary: string = b.page
      if (b.page === 'DKS') {
        const dksEntry = profile.dks.find(d => d.index === (b.dksIndex ?? b.value ?? 0))
        const acts = dksEntry?.actions.filter(a => a > 0).map(a => hidLabel(a)).join(' / ')
        summary = `${t('he.dksSlot', { n: (b.dksIndex ?? 0) + 1 })}${acts ? ` · ${acts}` : ''}`
      } else if (b.page === 'SOCD') {
        summary = `${hidLabel(b.key1)} ↔ ${hidLabel(b.key2)} (M${b.socdMode ?? 3})`
      } else if (b.page === 'RS') {
        summary = `${hidLabel(b.key1)} ↔ ${hidLabel(b.key2)}`
      } else if (b.page === 'MT') {
        summary = `${hidLabel(b.tapKeyCode)} / ${hidLabel(b.holdKeyCode)} (${b.holdTimeMs ?? 400} ms)`
      } else if (b.page === 'TGL') {
        summary = hidLabel(b.keyCode ?? b.value)
      } else if (b.page === 'END') {
        summary = `↓ ${hidLabel(b.pressKeyCode)} · ↑ ${hidLabel(b.releaseKeyCode)}`
      } else if (b.page === 'MPT') {
        summary = [b.stage1KeyCode, b.stage2KeyCode, b.stage3KeyCode].filter(Boolean).map(hidLabel).join(' → ')
      }
      out.push({ slot: k.value, binding: b, summary })
    }
    return out
  }, [profile.keymap, profile.dks, t])

  // --- Calibration & Travel Test Metrics ---
  const calibratedCount = useMemo(() => {
    let count = 0
    for (const slot of ALL_HE_SLOTS) {
      const sample = calibration.keys[slot] ?? travelSamples[slot]
      if (sample?.calibrated) count += 1
    }
    return count
  }, [calibration.keys, travelSamples])

  const latestTravelSample = useMemo(() => {
    let best: HfdTravelSample | null = null
    for (const s of Object.values(travelSamples)) {
      if (!best || s.timestamp > best.timestamp) best = s
    }
    return best
  }, [travelSamples])

  const inspectedTravel = travelSamples[primarySlot] ?? latestTravelSample
  const inspectedSlot = inspectedTravel?.slot ?? primarySlot
  const maxTravelMm = inspectedTravel?.maxStroke ?? MAX_DEMO_TRAVEL

  // --- BoardRender per-key overlay ---
  const boardOverlay = useCallback((k: KeyDef): KeyOverlay | undefined => {
    if (subTab === 'calibration') {
      const cal = calibration.keys[k.id]
      const tr = travelSamples[k.id]
      const sample = tr ?? cal
      const isCal = Boolean(cal?.calibrated || tr?.calibrated)
      const ratio = tr ? clamp(tr.keyStroke / (tr.maxStroke || MAX_DEMO_TRAVEL), 0, 1) : undefined
      return {
        calibrated: calibration.active || isCal ? isCal : undefined,
        badge: isCal ? 'OK' : undefined,
        badgeTone: 'ok',
        travelRatio: ratio,
        sub: sample ? sample.keyStroke.toFixed(2) : undefined,
        led: isCal ? '#22c55e' : undefined,
      }
    }

    if (subTab === 'advanced') {
      const b = profile.keymap[k.id]
      if (b && ADVANCED_PAGES.has(b.page)) {
        return {
          badge: b.page,
          badgeTone: 'info',
          marked: true,
          led: '#38bdf8',
        }
      }
      return undefined
    }

    const rt = profile.magneticAxisRT[k.id]
    const keyBinding = profile.keymap[k.id]
    if (keyBinding?.page === 'MPT') {
      return {
        sub: rt && rt.triggerKeyStroke > 0 ? rt.triggerKeyStroke.toFixed(2) : undefined,
        badge: 'MPT',
        badgeTone: 'info',
        marked: true,
        led: '#38bdf8',
      }
    }
    if (!rt) return undefined
    const hasRt = rt.pressRT > 0 || rt.releaseRT > 0
    const hasTrip = rt.triggerKeyStroke > 0
    if (!hasRt && !hasTrip && !rt.isRampageMode) return undefined
    return {
      sub: hasTrip ? rt.triggerKeyStroke.toFixed(2) : undefined,
      badge: hasRt ? 'RT' : rt.isRampageMode ? 'T' : undefined,
      badgeTone: hasRt ? (rt.isWholeFast ? 'ok' : 'accent') : 'warn',
      marked: hasRt || rt.isRampageMode,
      led: hasRt ? (rt.isWholeFast ? '#22c55e' : '#e3b419') : rt.isRampageMode ? '#f59e0b' : undefined,
    }
  }, [subTab, calibration.active, calibration.keys, travelSamples, profile.keymap, profile.magneticAxisRT])

  // --- Travel gauge geometry ---
  const gaugeMax = MAX_DEMO_TRAVEL
  const topDzPct = clamp((draftGm.topDeadZone / gaugeMax) * 100, 0, 25)
  const botDzPct = clamp((draftGm.bottomDeadZone / gaugeMax) * 100, 0, 25)
  const actPct = clamp((draftRT.triggerKeyStroke / gaugeMax) * 100, 0, 100)
  const liveTravelPct = inspectedTravel
    ? clamp((inspectedTravel.keyStroke / gaugeMax) * 100, 0, 100)
    : 0
  const rtSpanLeft = clamp(((draftRT.triggerKeyStroke - draftRT.releaseRT) / gaugeMax) * 100, 0, 100)
  const rtSpanRight = clamp(((draftRT.triggerKeyStroke + draftRT.pressRT) / gaugeMax) * 100, 0, 100)

  const selectedPreview = useMemo(() => {
    if (selectedSlots.length === 0) return t('he.selectKeys')
    const names = selectedSlots.slice(0, 4).map(slotLabel)
    return selectedSlots.length > 4
      ? `${names.join(', ')} +${selectedSlots.length - 4}`
      : names.join(', ')
  }, [selectedSlots, t])

  const isBusy = busy || saving

  return (
    <div className="page he-page">
      {(is24gDisconnected || is24gSleeping) && (
        <div
          className={is24gDisconnected ? 'notice notice--error' : 'notice'}
          style={is24gDisconnected ? undefined : { background: 'var(--mustard-2)', color: 'var(--mustard-ink)' }}
        >
          <AlertTriangle aria-hidden />
          <span>{t(is24gDisconnected ? 'kbcard.disconnect24gWarn' : 'kbcard.sleep24gWarn')}</span>
        </div>
      )}

      {error && (
        <div className="notice notice--error">
          <AlertTriangle aria-hidden />
          <span>{error}</span>
        </div>
      )}

      <section className="panel he-stage-panel" aria-label={t('he.title')}>
        <div className="he-head">
          <div className="he-head__title">
            <h2><Zap aria-hidden /> {t('he.title')}</h2>
            <p className="muted">{t('he.subtitle')}</p>
          </div>
          <div className="he-head__actions">
            {actionMsg && (
              <span className={`he-status-pill ${actionMsg.kind === 'err' ? 'he-status-pill--err' : 'he-status-pill--ok'}`}>
                {actionMsg.kind === 'ok' ? <CheckCircle2 aria-hidden /> : <AlertTriangle aria-hidden />}
                {actionMsg.text}
              </span>
            )}
            {isBusy && (
              <span className="he-status-pill">
                <RefreshCw aria-hidden className="spin" /> {t('he.saving')}
              </span>
            )}
            {isLive && (
              <button
                type="button"
                className="btn btn--outline btn--sm"
                disabled={isBusy}
                onClick={() => void runAction(async () => { await onRefreshAll() })}
              >
                <RefreshCw aria-hidden className={busy ? 'spin' : undefined} /> {t('he.refreshDevice')}
              </button>
            )}
          </div>
        </div>

        <div className="stage">
          <BoardRender
            ariaLabel={t('he.selectKeys')}
            layout="ak820max-he"
            selectedIds={selectedSet}
            overlay={boardOverlay}
            onKeyClick={handleKeyClick}
            onKeyPointerDown={handleKeyPointerDown}
            onKeyPointerEnter={handleKeyPointerEnter}
          />
        </div>

        <div className="he-select-bar">
          <div className="he-presets">
            <button type="button" className="btn btn--outline btn--sm" onClick={() => setSelectedSlots(ALL_HE_SLOTS)}>
              {t('he.selectAll')}
            </button>
            <button type="button" className="btn btn--outline btn--sm" onClick={() => setSelectedSlots(PRESET_WASD)}>
              WASD
            </button>
            <button type="button" className="btn btn--outline btn--sm" onClick={() => setSelectedSlots(PRESET_QWER_ASDF)}>
              QWER + ASDF
            </button>
            <button
              type="button"
              className="btn btn--ghost btn--sm"
              disabled={selectedSlots.length === 0}
              onClick={() => setSelectedSlots([])}
            >
              {t('he.clearSelection')}
            </button>
          </div>
          <div className="he-select-meta">
            <span className="pill">{t('he.selectedCount', { count: selectedSlots.length })}</span>
            <span><MousePointerClick aria-hidden style={{ verticalAlign: '-2px' }} /> {t('he.selectHint')}</span>
          </div>
        </div>
      </section>

      <div className="he-subbar">
        <div className="seg seg--pill" role="tablist" aria-label={t('he.title')}>
          <button
            type="button"
            role="tab"
            aria-selected={subTab === 'actuation'}
            onClick={() => setSubTab('actuation')}
          >
            <Sliders aria-hidden /> {t('he.tabActuation')}
          </button>
          <button
            type="button"
            role="tab"
            aria-selected={subTab === 'advanced'}
            onClick={() => setSubTab('advanced')}
          >
            <Layers aria-hidden /> {t('he.tabAdvanced')}
          </button>
          <button
            type="button"
            role="tab"
            aria-selected={subTab === 'calibration'}
            onClick={() => setSubTab('calibration')}
          >
            <Activity aria-hidden /> {t('he.tabCalibration')}
          </button>
        </div>
        <span className="pill mono">{selectedPreview}</span>
      </div>

      {subTab === 'actuation' && (
        <div className="he-grid">
          <section className="panel he-card" aria-labelledby="he-actuation-h">
            <div className="panel__head">
              <h2 id="he-actuation-h"><Zap aria-hidden /> {t('he.actuationPoint')} & {t('he.rapidTrigger')}</h2>
              <span className="muted mono">{selectedPreview}</span>
            </div>
            <p className="he-card__desc">{t('he.actuationDesc')}</p>

            <div className="he-gauge" aria-hidden="true">
              <div className="he-gauge__top">
                <strong>{slotLabel(primarySlot)}</strong>
                <div className="he-gauge__metrics">
                  <span>{t('he.travelMm', { mm: draftRT.triggerKeyStroke.toFixed(2) })}</span>
                  {rtEnabled && (
                    <span>RT ↓{draftRT.pressRT.toFixed(2)} / ↑{draftRT.releaseRT.toFixed(2)}</span>
                  )}
                </div>
              </div>
              <div className="he-gauge__track">
                {topDzPct > 0 && <div className="he-gauge__dz he-gauge__dz--top" style={{ width: `${topDzPct}%` }} />}
                {botDzPct > 0 && <div className="he-gauge__dz he-gauge__dz--bot" style={{ width: `${botDzPct}%` }} />}
                {rtEnabled && rtSpanRight > rtSpanLeft && (
                  <div
                    className="he-gauge__rt-band"
                    style={{ left: `${rtSpanLeft}%`, width: `${rtSpanRight - rtSpanLeft}%` }}
                  />
                )}
                {liveTravelPct > 0 && <div className="he-gauge__live" style={{ width: `${liveTravelPct}%` }} />}
                <div className="he-gauge__actuation" style={{ left: `${actPct}%` }} />
              </div>
              <div className="he-gauge__scale">
                <span>0.00 mm</span>
                <span>1.65 mm</span>
                <span>{MAX_DEMO_TRAVEL.toFixed(2)} mm</span>
              </div>
            </div>

            <div className="he-control">
              <div className="he-control__head">
                <label htmlFor="he-trigger-stroke">{t('he.triggerTravel')}</label>
                <span className="muted mono">{t('he.travelMm', { mm: draftRT.triggerKeyStroke.toFixed(2) })}</span>
              </div>
              <div className="he-control__inputs">
                <input
                  id="he-trigger-stroke"
                  type="range"
                  className="he-range"
                  min={MIN_TRIGGER_TRIP}
                  max={MAX_TRIGGER_TRIP}
                  step={0.01}
                  value={draftRT.triggerKeyStroke}
                  onChange={e => setDraftRT(prev => ({ ...prev, triggerKeyStroke: +e.target.value }))}
                />
                <div className="he-num-wrap">
                  <input
                    type="number"
                    className="input mono"
                    min={MIN_TRIGGER_TRIP}
                    max={MAX_TRIGGER_TRIP}
                    step={0.01}
                    value={draftRT.triggerKeyStroke}
                    aria-label={t('he.triggerTravel')}
                    onChange={e => setDraftRT(prev => ({
                      ...prev,
                      triggerKeyStroke: clamp(parseFloat(e.target.value) || MIN_TRIGGER_TRIP, MIN_TRIGGER_TRIP, MAX_TRIGGER_TRIP),
                    }))}
                  />
                  <span className="he-num-unit">mm</span>
                </div>
              </div>
            </div>

            <div className="he-toggles">
              <label className="toggle">
                <input type="checkbox" checked={rtEnabled} onChange={e => toggleRt(e.target.checked)} />
                <span className="toggle__track" aria-hidden />
                {t('he.enableRt')}
              </label>
              <p className="muted" style={{ fontSize: '12px' }}>{t('he.rapidTriggerDesc')}</p>

              {rtEnabled && (
                <div className="he-two-col">
                  <div className="he-control">
                    <div className="he-control__head">
                      <label htmlFor="he-press-rt">{t('he.pressSensitivity')}</label>
                    </div>
                    <div className="he-control__inputs">
                      <input
                        id="he-press-rt"
                        type="range"
                        className="he-range"
                        min={rtStep}
                        max={2.0}
                        step={rtStep}
                        value={draftRT.pressRT}
                        onChange={e => setDraftRT(prev => ({ ...prev, pressRT: +e.target.value }))}
                      />
                      <div className="he-num-wrap">
                        <input
                          type="number"
                          className="input mono"
                          min={rtStep}
                          max={2.0}
                          step={rtStep}
                          value={draftRT.pressRT}
                          aria-label={t('he.pressSensitivity')}
                          onChange={e => setDraftRT(prev => ({
                            ...prev,
                            pressRT: clamp(parseFloat(e.target.value) || rtStep, rtStep, 2.0),
                          }))}
                        />
                        <span className="he-num-unit">mm</span>
                      </div>
                    </div>
                  </div>

                  <div className="he-control">
                    <div className="he-control__head">
                      <label htmlFor="he-release-rt">{t('he.releaseSensitivity')}</label>
                    </div>
                    <div className="he-control__inputs">
                      <input
                        id="he-release-rt"
                        type="range"
                        className="he-range"
                        min={rtStep}
                        max={2.0}
                        step={rtStep}
                        value={draftRT.releaseRT}
                        onChange={e => setDraftRT(prev => ({ ...prev, releaseRT: +e.target.value }))}
                      />
                      <div className="he-num-wrap">
                        <input
                          type="number"
                          className="input mono"
                          min={rtStep}
                          max={2.0}
                          step={rtStep}
                          value={draftRT.releaseRT}
                          aria-label={t('he.releaseSensitivity')}
                          onChange={e => setDraftRT(prev => ({
                            ...prev,
                            releaseRT: clamp(parseFloat(e.target.value) || rtStep, rtStep, 2.0),
                          }))}
                        />
                        <span className="he-num-unit">mm</span>
                      </div>
                    </div>
                  </div>
                </div>
              )}

              <label className="toggle">
                <input
                  type="checkbox"
                  disabled={!rtEnabled}
                  checked={draftRT.isWholeFast}
                  onChange={e => setDraftRT(prev => ({ ...prev, isWholeFast: e.target.checked }))}
                />
                <span className="toggle__track" aria-hidden />
                {t('he.continuousRt')}
              </label>

              <label className="toggle">
                <input
                  type="checkbox"
                  checked={draftRT.isRampageMode}
                  onChange={e => setDraftRT(prev => ({ ...prev, isRampageMode: e.target.checked }))}
                />
                <span className="toggle__track" aria-hidden />
                {t('he.rampageMode')}
              </label>
            </div>

            <div className="field">
              <label className="field__label" htmlFor="he-axis-select">{t('he.switchType')}</label>
              <select
                id="he-axis-select"
                className="input"
                value={draftRT.axisType === 0 ? 1 : draftRT.axisType}
                onChange={e => setDraftRT(prev => ({ ...prev, axisType: +e.target.value }))}
              >
                {AXIS_OPTIONS.map(opt => (
                  <option key={opt.value} value={opt.value}>{t(opt.labelKey)}</option>
                ))}
              </select>
            </div>

            <div className="actions">
              <button
                type="button"
                className="btn btn--primary"
                disabled={isBusy || selectedSlots.length === 0}
                onClick={() => applyRtToSlots(selectedSlots)}
              >
                <Send aria-hidden /> {t('he.applyToSelected')}
              </button>
              <button
                type="button"
                className="btn btn--outline"
                disabled={isBusy}
                onClick={() => applyRtToSlots(ALL_HE_SLOTS)}
              >
                {t('he.applyToAll')}
              </button>
            </div>
          </section>

          <section className="panel he-card" aria-labelledby="he-global-h">
            <div className="panel__head">
              <h2 id="he-global-h"><Sliders aria-hidden /> {t('he.deadZone')}</h2>
            </div>

            <div className="he-control">
              <div className="he-control__head">
                <label htmlFor="he-top-dz">{t('he.topDeadZone')}</label>
                <span className="muted mono">{t('he.travelMm', { mm: draftGm.topDeadZone.toFixed(2) })}</span>
              </div>
              <div className="he-control__inputs">
                <input
                  id="he-top-dz"
                  type="range"
                  className="he-range"
                  min={0}
                  max={HFD_MAX_DEADZONE_MM}
                  step={0.01}
                  value={draftGm.topDeadZone}
                  onChange={e => setDraftGm(prev => ({ ...prev, topDeadZone: +e.target.value }))}
                />
                <div className="he-num-wrap">
                  <input
                    type="number"
                    className="input mono"
                    min={0}
                    max={HFD_MAX_DEADZONE_MM}
                    step={0.01}
                    value={draftGm.topDeadZone}
                    aria-label={t('he.topDeadZone')}
                    onChange={e => setDraftGm(prev => ({
                      ...prev,
                      topDeadZone: clamp(parseFloat(e.target.value) || 0, 0, HFD_MAX_DEADZONE_MM),
                    }))}
                  />
                  <span className="he-num-unit">mm</span>
                </div>
              </div>
            </div>

            <div className="he-control">
              <div className="he-control__head">
                <label htmlFor="he-bot-dz">{t('he.bottomDeadZone')}</label>
                <span className="muted mono">{t('he.travelMm', { mm: draftGm.bottomDeadZone.toFixed(2) })}</span>
              </div>
              <div className="he-control__inputs">
                <input
                  id="he-bot-dz"
                  type="range"
                  className="he-range"
                  min={0}
                  max={HFD_MAX_DEADZONE_MM}
                  step={0.01}
                  value={draftGm.bottomDeadZone}
                  onChange={e => setDraftGm(prev => ({ ...prev, bottomDeadZone: +e.target.value }))}
                />
                <div className="he-num-wrap">
                  <input
                    type="number"
                    className="input mono"
                    min={0}
                    max={HFD_MAX_DEADZONE_MM}
                    step={0.01}
                    value={draftGm.bottomDeadZone}
                    aria-label={t('he.bottomDeadZone')}
                    onChange={e => setDraftGm(prev => ({
                      ...prev,
                      bottomDeadZone: clamp(parseFloat(e.target.value) || 0, 0, HFD_MAX_DEADZONE_MM),
                    }))}
                  />
                  <span className="he-num-unit">mm</span>
                </div>
              </div>
            </div>

            <div className="he-toggles">
              <label className="toggle">
                <input
                  type="checkbox"
                  checked={draftGm.stabilityMode === 1}
                  onChange={e => setDraftGm(prev => ({ ...prev, stabilityMode: e.target.checked ? 1 : 0 }))}
                />
                <span className="toggle__track" aria-hidden />
                {t('he.stabilityMode')}
              </label>

              <label className="toggle">
                <input
                  type="checkbox"
                  checked={draftGm.autoCalibration === 1}
                  onChange={e => setDraftGm(prev => ({ ...prev, autoCalibration: e.target.checked ? 1 : 0 }))}
                />
                <span className="toggle__track" aria-hidden />
                {t('he.autoCalibration')}
              </label>
            </div>

            <div className="actions">
              <button type="button" className="btn btn--primary" disabled={isBusy} onClick={applyGlobalGameMode}>
                <Send aria-hidden /> {t('he.applyGlobal')}
              </button>
            </div>
          </section>
        </div>
      )}

      {subTab === 'advanced' && (
        <div className="he-grid">
          <section className="panel he-card" aria-labelledby="he-adv-h">
            <div className="panel__head">
              <h2 id="he-adv-h"><Layers aria-hidden /> {t('he.tabAdvanced')}</h2>
              <span className="muted mono">{slotLabel(primarySlot)}</span>
            </div>

            <div className="he-adv-modes" role="tablist" aria-label={t('he.tabAdvanced')}>
              {(['DKS', 'SOCD', 'RS', 'MT', 'TGL', 'END', 'MPT'] as const).map(m => (
                <button
                  key={m}
                  type="button"
                  role="tab"
                  aria-selected={advMode === m}
                  className={`he-mode-btn${advMode === m ? ' he-mode-btn--on' : ''}`}
                  onClick={() => setAdvMode(m)}
                >
                  {m}
                </button>
              ))}
            </div>

            {advMode === 'DKS' && (
              <>
                <p className="he-card__desc">{t('he.dksDesc')}</p>
                <div className="field__label-row">
                  <span className="pill">{t('he.dksSlot', { n: dksDraft.index + 1 })}</span>
                </div>
                <div className="he-dks-depths">
                  <label className="field">
                    <span className="field__label">{t('he.dksStage1')} (mm)</span>
                    <input
                      type="number"
                      className="input input--sm mono"
                      min={0.1}
                      max={MAX_TRIGGER_TRIP}
                      step={0.1}
                      value={dksDraft.makeValue1}
                      onChange={e => setDksDraft(p => ({ ...p, makeValue1: clamp(parseFloat(e.target.value) || 0.1, 0.1, MAX_TRIGGER_TRIP) }))}
                    />
                  </label>
                  <label className="field">
                    <span className="field__label">{t('he.dksStage2')} (mm)</span>
                    <input
                      type="number"
                      className="input input--sm mono"
                      min={0.1}
                      max={MAX_TRIGGER_TRIP}
                      step={0.1}
                      value={dksDraft.makeValue2}
                      onChange={e => setDksDraft(p => ({ ...p, makeValue2: clamp(parseFloat(e.target.value) || 0.1, 0.1, MAX_TRIGGER_TRIP) }))}
                    />
                  </label>
                  <label className="field">
                    <span className="field__label">{t('he.dksStage3')} (mm)</span>
                    <input
                      type="number"
                      className="input input--sm mono"
                      min={0.1}
                      max={MAX_TRIGGER_TRIP}
                      step={0.1}
                      value={dksDraft.breakValue1}
                      onChange={e => setDksDraft(p => ({ ...p, breakValue1: clamp(parseFloat(e.target.value) || 0.1, 0.1, MAX_TRIGGER_TRIP) }))}
                    />
                  </label>
                  <label className="field">
                    <span className="field__label">{t('he.dksStage4')} (mm)</span>
                    <input
                      type="number"
                      className="input input--sm mono"
                      min={0.1}
                      max={MAX_TRIGGER_TRIP}
                      step={0.1}
                      value={dksDraft.breakValue2}
                      onChange={e => setDksDraft(p => ({ ...p, breakValue2: clamp(parseFloat(e.target.value) || 0.1, 0.1, MAX_TRIGGER_TRIP) }))}
                    />
                  </label>
                </div>

                <div style={{ overflowX: 'auto' }}>
                  <table className="he-dks-matrix">
                    <thead>
                      <tr>
                        <th>{t('he.dks')}</th>
                        <th>{t('he.dksStage1')}</th>
                        <th>{t('he.dksStage2')}</th>
                        <th>{t('he.dksStage3')}</th>
                        <th>{t('he.dksStage4')}</th>
                      </tr>
                    </thead>
                    <tbody>
                      {[0, 1, 2, 3].map(actionIdx => (
                        <tr key={actionIdx}>
                          <td>
                            <select
                              className="input input--sm"
                              aria-label={t('he.dksAction', { n: actionIdx + 1 })}
                              value={dksDraft.actions[actionIdx]}
                              onChange={e => {
                                const val = +e.target.value
                                setDksDraft(prev => {
                                  const nextActs = [...prev.actions] as [number, number, number, number]
                                  nextActs[actionIdx] = val
                                  return { ...prev, actions: nextActs }
                                })
                              }}
                            >
                              <option value={0}>— {t('he.dksAction', { n: actionIdx + 1 })} —</option>
                              {HID_KEY_OPTIONS.map(k => (
                                <option key={k.code} value={k.code}>{k.label}</option>
                              ))}
                            </select>
                          </td>
                          {[0, 1, 2, 3].map(stageIdx => {
                            const st = dksDraft.stageStates[stageIdx][actionIdx]
                            const stateText = st === 2
                              ? t('he.dksStateHold')
                              : st === 1
                                ? t('he.dksStateTap')
                                : t('he.dksStateOff')
                            return (
                              <td key={stageIdx}>
                                <button
                                  type="button"
                                  className={`he-dks-cell${st > 0 ? ` he-dks-cell--${st}` : ''}`}
                                  onClick={() => cycleDksCell(stageIdx, actionIdx)}
                                >
                                  {stateText}
                                </button>
                              </td>
                            )
                          })}
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              </>
            )}

            {(advMode === 'SOCD' || advMode === 'RS') && (
              <>
                <p className="he-card__desc">{t(advMode === 'SOCD' ? 'he.socdDesc' : 'he.rsDesc')}</p>
                <div className="he-two-col">
                  <label className="field">
                    <span className="field__label">{t('he.key1')}</span>
                    <select className="input" value={pairKey1} onChange={e => setPairKey1(+e.target.value)}>
                      {HID_KEY_OPTIONS.map(k => (
                        <option key={k.code} value={k.code} disabled={k.code === pairKey2}>{k.label}</option>
                      ))}
                    </select>
                  </label>
                  <label className="field">
                    <span className="field__label">{t('he.key2')}</span>
                    <select className="input" value={pairKey2} onChange={e => setPairKey2(+e.target.value)}>
                      {HID_KEY_OPTIONS.map(k => (
                        <option key={k.code} value={k.code} disabled={k.code === pairKey1}>{k.label}</option>
                      ))}
                    </select>
                  </label>
                </div>
                {advMode === 'SOCD' && (
                  <div className="field">
                    <span className="field__label">{t('he.socd')}</span>
                    <div className="seg" role="radiogroup" aria-label={t('he.socd')}>
                      {([
                        [3, 'he.socdLastInput'],
                        [1, 'he.socdKeyAPriority'],
                        [2, 'he.socdKeyBPriority'],
                        [4, 'he.socdNeutral'],
                      ] as const).map(([modeVal, key]) => (
                        <button
                          key={modeVal}
                          type="button"
                          role="radio"
                          aria-checked={socdMode === modeVal}
                          onClick={() => setSocdMode(modeVal)}
                        >
                          {t(key)}
                        </button>
                      ))}
                    </div>
                  </div>
                )}
              </>
            )}

            {advMode === 'MT' && (
              <>
                <p className="he-card__desc">{t('he.mtDesc')}</p>
                <div className="he-two-col">
                  <label className="field">
                    <span className="field__label">{t('he.mtTapKey')}</span>
                    <select className="input" value={mtTapCode} onChange={e => setMtTapCode(+e.target.value)}>
                      {HID_KEY_OPTIONS.map(k => (
                        <option key={k.code} value={k.code}>{k.label}</option>
                      ))}
                    </select>
                  </label>
                  <label className="field">
                    <span className="field__label">{t('he.mtHoldKey')}</span>
                    <select className="input" value={mtHoldCode} onChange={e => setMtHoldCode(+e.target.value)}>
                      {HID_KEY_OPTIONS.map(k => (
                        <option key={k.code} value={k.code}>{k.label}</option>
                      ))}
                    </select>
                  </label>
                </div>
                <div className="he-control">
                  <div className="he-control__head">
                    <label htmlFor="he-mt-ms">{t('he.mtThresholdMs')}</label>
                    <span className="muted mono">{mtHoldMs} ms</span>
                  </div>
                  <div className="he-control__inputs">
                    <input
                      id="he-mt-ms"
                      type="range"
                      className="he-range"
                      min={10}
                      max={1000}
                      step={10}
                      value={mtHoldMs}
                      onChange={e => setMtHoldMs(+e.target.value)}
                    />
                    <div className="he-num-wrap">
                      <input
                        type="number"
                        className="input mono"
                        min={10}
                        max={1000}
                        step={10}
                        value={mtHoldMs}
                        aria-label={t('he.mtThresholdMs')}
                        onChange={e => setMtHoldMs(clamp(parseInt(e.target.value, 10) || 200, 10, 1000))}
                      />
                      <span className="he-num-unit">ms</span>
                    </div>
                  </div>
                </div>
              </>
            )}

            {advMode === 'TGL' && (
              <>
                <p className="he-card__desc">{t('he.tglDesc')}</p>
                <label className="field">
                  <span className="field__label">{t('he.tglToggleHold')}</span>
                  <select className="input" value={tglCode} onChange={e => setTglCode(+e.target.value)}>
                    {HID_KEY_OPTIONS.map(k => (
                      <option key={k.code} value={k.code}>{k.label}</option>
                    ))}
                  </select>
                </label>
              </>
            )}

            {advMode === 'END' && (
              <>
                <p className="he-card__desc">{t('he.endDesc')}</p>
                <div className="he-two-col">
                  <label className="field">
                    <span className="field__label">{t('he.endPressKey')}</span>
                    <select className="input" value={endPressCode} onChange={e => setEndPressCode(+e.target.value)}>
                      <option value={0}>—</option>
                      {HID_KEY_OPTIONS.map(k => (
                        <option key={k.code} value={k.code}>{k.label}</option>
                      ))}
                    </select>
                  </label>
                  <label className="field">
                    <span className="field__label">{t('he.endReleaseKey')}</span>
                    <select className="input" value={endReleaseCode} onChange={e => setEndReleaseCode(+e.target.value)}>
                      <option value={0}>—</option>
                      {HID_KEY_OPTIONS.map(k => (
                        <option key={k.code} value={k.code}>{k.label}</option>
                      ))}
                    </select>
                  </label>
                </div>
              </>
            )}

            {advMode === 'MPT' && (
              <>
                <p className="he-card__desc">{t('he.mptDesc')}</p>
                {[0, 1, 2].map(idx => (
                  <div className="he-mpt-row" key={idx}>
                    <span className="field__label">{t('he.mptStage', { n: idx + 1 })}</span>
                    <select
                      className="input input--sm"
                      aria-label={t('he.mptStage', { n: idx + 1 })}
                      value={mptStages.codes[idx]}
                      onChange={e => {
                        const val = +e.target.value
                        setMptStages(prev => {
                          const codes = [...prev.codes] as [number, number, number]
                          codes[idx] = val
                          return { ...prev, codes }
                        })
                      }}
                    >
                      <option value={0}>—</option>
                      {HID_KEY_OPTIONS.map(k => (
                        <option key={k.code} value={k.code}>{k.label}</option>
                      ))}
                    </select>
                    <div className="he-num-wrap">
                      <input
                        type="number"
                        className="input mono"
                        min={MIN_TRIGGER_TRIP}
                        max={MAX_TRIGGER_TRIP}
                        step={0.05}
                        value={mptStages.depths[idx]}
                        aria-label={`${t('he.mptStage', { n: idx + 1 })} mm`}
                        onChange={e => {
                          const val = clamp(parseFloat(e.target.value) || MIN_TRIGGER_TRIP, MIN_TRIGGER_TRIP, MAX_TRIGGER_TRIP)
                          setMptStages(prev => {
                            const depths = [...prev.depths] as [number, number, number]
                            depths[idx] = val
                            return { ...prev, depths }
                          })
                        }}
                      />
                      <span className="he-num-unit">mm</span>
                    </div>
                  </div>
                ))}
              </>
            )}

            <div className="actions">
              <button
                type="button"
                className="btn btn--primary"
                disabled={isBusy || invalidPair || (advMode !== 'SOCD' && advMode !== 'RS' && selectedSlots.length === 0)}
                onClick={handleBindAdvanced}
              >
                <Send aria-hidden /> {t('he.bindAdvanced')}
              </button>
              {profile.keymap[primarySlot] && (
                <button
                  type="button"
                  className="btn btn--outline"
                  disabled={isBusy}
                  onClick={() => handleClearAdvancedSlot(primarySlot)}
                >
                  <RotateCcw aria-hidden /> {t('he.clearAdvanced')}
                </button>
              )}
            </div>
          </section>

          <section className="panel he-card" aria-labelledby="he-bindings-h">
            <div className="panel__head">
              <h2 id="he-bindings-h">{t('he.activeBindings')}</h2>
              <span className="pill mono">{activeAdvancedBindings.length}</span>
            </div>

            {activeAdvancedBindings.length === 0 ? (
              <p className="empty">{t('he.noAdvancedBindings')}</p>
            ) : (
              <ul className="he-bindings-list">
                {activeAdvancedBindings.map(item => (
                  <li
                    key={item.slot}
                    className={`he-binding-item${selectedSet.has(item.slot) ? ' he-binding-item--sel' : ''}`}
                  >
                    <span className="he-page-tag">{item.binding.page}</span>
                    <div className="he-binding-item__info">
                      <strong>{slotLabel(item.slot)}</strong>
                      <span>{item.summary}</span>
                    </div>
                    <div className="he-binding-item__actions">
                      <button
                        type="button"
                        className="btn btn--outline btn--sm"
                        onClick={() => setSelectedSlots([item.slot])}
                      >
                        {t('he.keySelect')}
                      </button>
                      <button
                        type="button"
                        className="icon-btn icon-btn--danger"
                        disabled={isBusy}
                        title={t('he.clearAdvanced')}
                        aria-label={t('he.clearAdvanced')}
                        onClick={() => handleClearAdvancedSlot(item.slot)}
                      >
                        <Trash2 aria-hidden />
                      </button>
                    </div>
                  </li>
                ))}
              </ul>
            )}
          </section>
        </div>
      )}

      {subTab === 'calibration' && (
        <div className="he-grid">
          <section className="panel he-card" aria-labelledby="he-cal-h">
            <div className="panel__head">
              <h2 id="he-cal-h"><Activity aria-hidden /> {t('he.calibration')}</h2>
              <span className="pill mono">
                {calibration.version === 2 || deviceInfo?.frameVersion === 1 ? 'V2' : 'V1'}
              </span>
            </div>
            <p className="he-card__desc">{t('he.calibrationDesc')}</p>

            {calibration.active && (
              <div className="notice" style={{ background: 'var(--mustard-2)', color: 'var(--mustard-ink)' }}>
                <Activity aria-hidden />
                <span>{t('he.calibrationPrompt')}</span>
              </div>
            )}

            <div className="he-cal-progress">
              <div className="he-cal-progress__head">
                <span>{t('he.calibratedCount', { count: calibratedCount, total: ALL_HE_SLOTS.length })}</span>
                <span className="mono">{Math.round((calibratedCount / ALL_HE_SLOTS.length) * 100)}%</span>
              </div>
              <div className="meter">
                <i style={{ width: `${(calibratedCount / ALL_HE_SLOTS.length) * 100}%` }} />
              </div>
            </div>

            <div className="actions">
              {!calibration.active ? (
                <button
                  type="button"
                  className="btn btn--primary"
                  disabled={isBusy}
                  onClick={() => void runAction(onStartCalibration)}
                >
                  <Play aria-hidden /> {t('he.calibrationStart')}
                </button>
              ) : (
                <button
                  type="button"
                  className="btn btn--primary"
                  disabled={isBusy}
                  onClick={() => void runAction(onStopCalibration, t('he.calibrationDone'))}
                >
                  <Square aria-hidden /> {t('he.calibrationStop')}
                </button>
              )}
              <button
                type="button"
                className="btn btn--danger"
                disabled={isBusy || calibration.active}
                onClick={() => void runAction(onClearCalibration, t('he.calibrationCleared'))}
              >
                <Trash2 aria-hidden /> {t('he.calibrationClear')}
              </button>
            </div>
          </section>

          <section className="panel he-card" aria-labelledby="he-sim-h">
            <div className="panel__head">
              <h2 id="he-sim-h"><Zap aria-hidden /> {t('he.liveTravel')}</h2>
              <span className="pill mono">{slotLabel(inspectedSlot)}</span>
            </div>
            <p className="he-card__desc">{t('he.simHint')}</p>

            <div className="actions">
              {!calibration.simulating ? (
                <button
                  type="button"
                  className="btn btn--primary"
                  disabled={isBusy || calibration.active}
                  onClick={() => void runAction(onStartSimulation)}
                >
                  <Play aria-hidden /> {t('he.simStart')}
                </button>
              ) : (
                <button
                  type="button"
                  className="btn btn--outline"
                  disabled={isBusy}
                  onClick={() => void runAction(onStopSimulation)}
                >
                  <Square aria-hidden /> {t('he.simStop')}
                </button>
              )}
            </div>

            <div className="he-telemetry">
              <div className="he-telemetry__head">
                <strong>{slotLabel(inspectedSlot)}</strong>
                <span className="mono" style={{ fontSize: '12px', color: '#94a3b8' }}>
                  slot {inspectedSlot}
                </span>
              </div>
              <div className="he-gauge__track">
                {topDzPct > 0 && <div className="he-gauge__dz he-gauge__dz--top" style={{ width: `${topDzPct}%` }} />}
                {botDzPct > 0 && <div className="he-gauge__dz he-gauge__dz--bot" style={{ width: `${botDzPct}%` }} />}
                <div className="he-gauge__live" style={{ width: `${liveTravelPct}%` }} />
                <div className="he-gauge__actuation" style={{ left: `${actPct}%` }} />
              </div>
              <div className="he-telemetry__stats">
                <div className="he-stat">
                  <span>{t('he.liveTravel')}</span>
                  <strong>{inspectedTravel ? `${inspectedTravel.keyStroke.toFixed(2)} mm` : '0.00 mm'}</strong>
                </div>
                <div className="he-stat">
                  <span>{t('he.rawAdc')}</span>
                  <strong>{inspectedTravel ? inspectedTravel.currentValue : '—'}</strong>
                </div>
                <div className="he-stat">
                  <span>{t('he.maxTrip')}</span>
                  <strong>{maxTravelMm.toFixed(1)} mm</strong>
                </div>
              </div>
            </div>

            {!isLive && onSimulateTravel && (
              <div className="he-demo-box">
                <div className="he-control__head">
                  <label className="field__label" htmlFor="he-demo-travel">{t('he.simDemoSlider')}</label>
                  <span className="mono" style={{ fontSize: '12px' }}>
                    {slotLabel(primarySlot)} · {(travelSamples[primarySlot]?.keyStroke ?? 0).toFixed(2)} mm
                  </span>
                </div>
                <input
                  id="he-demo-travel"
                  type="range"
                  className="he-range"
                  min={0}
                  max={MAX_DEMO_TRAVEL}
                  step={0.01}
                  value={travelSamples[primarySlot]?.keyStroke ?? 0}
                  onChange={e => onSimulateTravel(primarySlot, +e.target.value)}
                />
              </div>
            )}
          </section>
        </div>
      )}
    </div>
  )
}
