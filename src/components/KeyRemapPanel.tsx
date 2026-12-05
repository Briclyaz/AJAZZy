import { useEffect, useMemo, useState, type ReactNode } from 'react'
import {
  RotateCcw,
  Send,
  Keyboard as KeyboardIcon,
  TextCursorInput,
  Plus,
  Trash2,
} from 'lucide-react'
import { KEY_LAYOUT } from '../lib/keymap'
import {
  AK820MAX_KEY_LAYOUT,
  adaptKeyClickForBoardRender,
  adaptOverlayForBoardRender,
  getMaxKeyByHidUsage,
  getMaxKeyBySlot,
} from '../lib/ak820maxLayout'
import {
  buildKeymapPackets,
  buildMacroPackets,
  defaultKeymap,
  hexDump,
  textToMacro,
  MACRO_KEY,
  type KeyAssignment,
} from '../lib/protocol'
import { calculateHfdMacroUsageBytes, HFD_MAX_MACROS } from '../lib/hfdProtocol'
import { keymapStore } from '../lib/store'
import type {
  HfdKeyBinding,
  HfdMacro,
  HfdMacroAction,
  ProtocolFamilyResolved,
} from '../lib/types'
import { useI18n } from '../lib/i18n'
import { BoardRender } from './BoardRender'

const MACRO_MAX = 20
const DEFAULTS = defaultKeymap()
const same = (a: KeyAssignment, b: KeyAssignment) => a[0] === b[0] && a[1] === b[1] && a[2] === b[2]

interface Props {
  isLive: boolean
  onRead: () => Promise<KeyAssignment[] | null>
  onSend: (packets: Uint8Array[], what: string) => Promise<void>
  aside?: ReactNode
  family?: ProtocolFamilyResolved
  hfdKeymap?: Record<number, HfdKeyBinding>
  hfdFnKeymap?: Record<number, HfdKeyBinding>
  hfdMacros?: HfdMacro[]
  macroSpaceSize?: number
  onApplyHfdKeymap?: (keymap: Record<number, HfdKeyBinding>) => Promise<void> | void
  onApplyHfdFnKeymap?: (fnKeymap: Record<number, HfdKeyBinding>) => Promise<void> | void
  onApplyHfdMacros?: (macros: HfdMacro[]) => Promise<void> | void
}

const EXTRA_HID_KEYS: readonly { keyCode: number; label: string }[] = [
  { keyCode: 0, label: '— Disabled —' },
  { keyCode: 0x49, label: 'Insert' },
  { keyCode: 0x46, label: 'Print Screen' },
  { keyCode: 0x47, label: 'Scroll Lock' },
  { keyCode: 0x48, label: 'Pause' },
  { keyCode: 0x65, label: 'Menu' },
]

const HFD_MODIFIER_OPTIONS: readonly { code: number; label: string }[] = [
  { code: 0, label: '—' },
  { code: 224, label: 'L-Ctrl' },
  { code: 225, label: 'L-Shift' },
  { code: 226, label: 'L-Alt' },
  { code: 227, label: 'L-Win' },
  { code: 228, label: 'R-Ctrl' },
  { code: 229, label: 'R-Shift' },
  { code: 230, label: 'R-Alt' },
]

const CONSUMER_PRESETS: readonly { usage: number; labelKey: 'mediaPlayPause' | 'mediaNext' | 'mediaPrev' | 'mediaStop' | 'mediaMute' | 'mediaVolUp' | 'mediaVolDown' | 'mediaCalc' | 'mediaHome' }[] = [
  { usage: 0x00cd, labelKey: 'mediaPlayPause' },
  { usage: 0x00b5, labelKey: 'mediaNext' },
  { usage: 0x00b6, labelKey: 'mediaPrev' },
  { usage: 0x00b7, labelKey: 'mediaStop' },
  { usage: 0x00e2, labelKey: 'mediaMute' },
  { usage: 0x00e9, labelKey: 'mediaVolUp' },
  { usage: 0x00ea, labelKey: 'mediaVolDown' },
  { usage: 0x0192, labelKey: 'mediaCalc' },
  { usage: 0x0223, labelKey: 'mediaHome' },
]

const MOUSE_PRESETS: readonly {
  mouseType: 1 | 3
  mouseValue: number
  labelKey: 'mouseLeft' | 'mouseRight' | 'mouseMiddle' | 'mouseBack' | 'mouseForward' | 'wheelUp' | 'wheelDown'
}[] = [
  { mouseType: 1, mouseValue: 1, labelKey: 'mouseLeft' },
  { mouseType: 1, mouseValue: 2, labelKey: 'mouseRight' },
  { mouseType: 1, mouseValue: 4, labelKey: 'mouseMiddle' },
  { mouseType: 1, mouseValue: 8, labelKey: 'mouseBack' },
  { mouseType: 1, mouseValue: 16, labelKey: 'mouseForward' },
  { mouseType: 3, mouseValue: 1, labelKey: 'wheelUp' },
  { mouseType: 3, mouseValue: 255, labelKey: 'wheelDown' },
]

function hidName(keyCode: number): string {
  const k = getMaxKeyByHidUsage(keyCode)
  if (k) return k.name
  const extra = EXTRA_HID_KEYS.find(e => e.keyCode === keyCode)
  if (extra) return extra.label
  return `0x${keyCode.toString(16).toUpperCase().padStart(2, '0')}`
}

function describeHfdBinding(b: HfdKeyBinding | undefined, macros: readonly HfdMacro[]): string | undefined {
  if (!b || b.page === 'DEFAULT') return undefined
  switch (b.page) {
    case 'KEYBOARD':
      return b.name || hidName(b.keyCode ?? b.value ?? 0)
    case 'MOUSE': {
      const mType = b.mouseType ?? b.param1 ?? 1
      const mVal = b.mouseValue ?? b.value ?? b.param2 ?? 1
      if (mType === 3) return mVal === 255 ? 'Whl↓' : 'Whl↑'
      const map: Record<number, string> = { 1: 'LMB', 2: 'RMB', 4: 'MMB', 8: 'M4', 16: 'M5' }
      return map[mVal] ?? `M(${mVal})`
    }
    case 'CONSUMER_KEY': {
      const u = b.value ?? ((b.param1 ?? 0) | ((b.param2 ?? 0) << 8))
      const map: Record<number, string> = {
        0x00cd: 'Play',
        0x00b5: 'Next',
        0x00b6: 'Prev',
        0x00b7: 'Stop',
        0x00e2: 'Mute',
        0x00e9: 'Vol+',
        0x00ea: 'Vol-',
        0x0192: 'Calc',
        0x0223: 'Home',
      }
      return map[u] ?? `Med:${u.toString(16).toUpperCase()}`
    }
    case 'CB': {
      const m1 = b.mod1 ?? b.param1 ?? 0
      const m2 = b.mod2 ?? b.param2 ?? 0
      const kc = b.keyCode ?? b.value ?? b.param3 ?? 0
      const parts = [m1 ? hidName(m1) : '', m2 ? hidName(m2) : '', hidName(kc)].filter(Boolean)
      return parts.join('+')
    }
    case 'MACRO': {
      const id = b.macroId ?? b.value ?? b.param1 ?? 0
      const found = macros.find(m => m.id === id)
      return found ? `M:${found.name}` : `M${id + 1}`
    }
    case 'DKS':
      return `DKS#${(b.dksIndex ?? b.value ?? 0) + 1}`
    case 'MT':
      return 'MT'
    case 'TGL':
      return 'TGL'
    case 'SOCD':
      return 'SOCD'
    case 'RS':
      return 'RS'
    case 'END':
      return 'END'
    case 'MPT':
      return 'MPT'
    default:
      return b.page
  }
}

interface HfdSectionProps {
  isLive: boolean
  aside?: ReactNode
  hfdKeymap: Record<number, HfdKeyBinding>
  hfdFnKeymap: Record<number, HfdKeyBinding>
  hfdMacros: HfdMacro[]
  macroSpaceSize: number
  onApplyHfdKeymap: (keymap: Record<number, HfdKeyBinding>) => Promise<void> | void
  onApplyHfdFnKeymap?: (fnKeymap: Record<number, HfdKeyBinding>) => Promise<void> | void
  onApplyHfdMacros?: (macros: HfdMacro[]) => Promise<void> | void
}

function HfdKeyRemapPanel({
  isLive,
  aside,
  hfdKeymap,
  hfdFnKeymap,
  hfdMacros,
  macroSpaceSize,
  onApplyHfdKeymap,
  onApplyHfdFnKeymap,
  onApplyHfdMacros,
}: HfdSectionProps) {
  const { t } = useI18n()
  const [layer, setLayer] = useState<'base' | 'fn'>('base')
  const [draftKeymap, setDraftKeymap] = useState<Record<number, HfdKeyBinding>>(hfdKeymap)
  const [draftFnKeymap, setDraftFnKeymap] = useState<Record<number, HfdKeyBinding>>(hfdFnKeymap)
  const [draftMacros, setDraftMacros] = useState<HfdMacro[]>(hfdMacros)
  const [selectedSlot, setSelectedSlot] = useState<number>(AK820MAX_KEY_LAYOUT[0].value)
  const [busy, setBusy] = useState(false)

  // Macro editor state
  const [activeMacroId, setActiveMacroId] = useState<number>(() => hfdMacros[0]?.id ?? 0)
  const [macroText, setMacroText] = useState('')
  const [stepKeyCode, setStepKeyCode] = useState(4) // KeyA
  const [stepDelay, setStepDelay] = useState(20)
  const [stepPress, setStepPress] = useState(true)

  useEffect(() => {
    setDraftKeymap(hfdKeymap)
  }, [hfdKeymap])

  useEffect(() => {
    setDraftFnKeymap(hfdFnKeymap)
  }, [hfdFnKeymap])

  useEffect(() => {
    setDraftMacros(hfdMacros)
    setActiveMacroId(prev => {
      if (hfdMacros.length === 0) return 0
      return hfdMacros.some(m => m.id === prev) ? prev : hfdMacros[0].id
    })
  }, [hfdMacros])

  const activeMap = layer === 'base' ? draftKeymap : draftFnKeymap
  const setActiveMap = layer === 'base' ? setDraftKeymap : setDraftFnKeymap
  const selKey = getMaxKeyBySlot(selectedSlot) ?? AK820MAX_KEY_LAYOUT[0]
  const currentBinding: HfdKeyBinding = activeMap[selectedSlot] ?? { page: 'DEFAULT' }

  const keyOptions = useMemo(
    () => [
      ...AK820MAX_KEY_LAYOUT.filter(k => k.keyCode > 0).map(k => ({
        keyCode: k.keyCode,
        label: k.name,
      })),
      ...EXTRA_HID_KEYS,
    ],
    [],
  )

  const assignBinding = (next: HfdKeyBinding) => {
    setActiveMap(prev => {
      const copy = { ...prev }
      if (next.page === 'DEFAULT') delete copy[selectedSlot]
      else copy[selectedSlot] = next
      return copy
    })
  }

  const changedCount = Object.keys(activeMap).length
  const macroBytesUsed = useMemo(() => calculateHfdMacroUsageBytes(draftMacros), [draftMacros])
  const currentMacro = draftMacros.find(m => m.id === activeMacroId) ?? null

  const applyLayer = async (mapToSave = activeMap) => {
    setBusy(true)
    try {
      if (layer === 'base') await onApplyHfdKeymap(mapToSave)
      else if (onApplyHfdFnKeymap) await onApplyHfdFnKeymap(mapToSave)
    } finally {
      setBusy(false)
    }
  }

  const restoreLayer = () => {
    setActiveMap({})
    void applyLayer({})
  }

  const createMacro = () => {
    const used = new Set(draftMacros.map(m => m.id))
    let nextId = 0
    while (used.has(nextId) && nextId < HFD_MAX_MACROS) nextId += 1
    if (nextId >= HFD_MAX_MACROS) return
    const created: HfdMacro = { id: nextId, name: `M${nextId + 1}`, actions: [] }
    setDraftMacros(prev => [...prev, created])
    setActiveMacroId(nextId)
  }

  const deleteMacro = (id: number) => {
    const remaining = draftMacros.filter(m => m.id !== id)
    setDraftMacros(remaining)
    if (activeMacroId === id) {
      setActiveMacroId(remaining[0]?.id ?? 0)
    }
  }

  const updateCurrentMacro = (updater: (m: HfdMacro) => HfdMacro) => {
    setDraftMacros(prev => {
      const idx = prev.findIndex(m => m.id === activeMacroId)
      if (idx < 0) {
        const created = updater({ id: activeMacroId, name: `M${activeMacroId + 1}`, actions: [] })
        return [...prev, created]
      }
      return prev.map(m => (m.id === activeMacroId ? updater(m) : m))
    })
  }

  const generateActionsFromText = () => {
    const events = textToMacro(macroText, Math.max(5, stepDelay))
    if (events.length === 0) return
    const actions: HfdMacroAction[] = events.map(e => ({
      delay: e.delay,
      keyCode: e.usage,
      isPress: e.down,
      actionType: 3,
    }))
    updateCurrentMacro(m => ({ ...m, actions }))
  }

  const addMacroStep = () => {
    const action: HfdMacroAction = {
      delay: Math.max(0, Math.min(65535, stepDelay)),
      keyCode: stepKeyCode,
      isPress: stepPress,
      actionType: 3,
    }
    updateCurrentMacro(m => ({ ...m, actions: [...m.actions, action] }))
  }

  const saveAllMacros = async () => {
    if (!onApplyHfdMacros) return
    setBusy(true)
    try {
      await onApplyHfdMacros(draftMacros)
    } finally {
      setBusy(false)
    }
  }

  const boardOverlay = useMemo(
    () =>
      adaptOverlayForBoardRender(k => {
        const lbl = describeHfdBinding(activeMap[k.value], draftMacros)
        return lbl ? { label: lbl, marked: true } : undefined
      }),
    [activeMap, draftMacros],
  )

  const handleBoardClick = useMemo(
    () => adaptKeyClickForBoardRender(k => setSelectedSlot(k.value)),
    [],
  )

  const simpleTypes = ['DEFAULT', 'KEYBOARD', 'MOUSE', 'CONSUMER_KEY', 'CB', 'MACRO']
  const isAdvancedPage = !simpleTypes.includes(currentBinding.page)

  return (
    <div className="page page--fit page--keys">
      <div className="stage">
        <BoardRender
          ariaLabel={t('keys.boardAria')}
          layout="ak820max-he"
          selected={selectedSlot}
          onKeyClick={handleBoardClick}
          overlay={boardOverlay}
        />
      </div>

      <div className="split split--compact">
        <section className="panel panel--remap" aria-labelledby="remap-h">
          <div className="panel__head">
            <h2 id="remap-h">
              <KeyboardIcon aria-hidden /> {t('keys.title')}
            </h2>
            <div className="actions actions--compact">
              {onApplyHfdFnKeymap && (
                <div className="seg seg--pill" role="radiogroup" aria-label={t('keys.layerBase')}>
                  <button
                    type="button"
                    role="radio"
                    aria-checked={layer === 'base'}
                    onClick={() => setLayer('base')}
                  >
                    {t('keys.layerBase')}
                  </button>
                  <button
                    type="button"
                    role="radio"
                    aria-checked={layer === 'fn'}
                    onClick={() => setLayer('fn')}
                  >
                    {t('keys.layerFn')}
                  </button>
                </div>
              )}
              <button
                type="button"
                className="btn btn--primary btn--sm"
                disabled={busy}
                onClick={() => void applyLayer()}
              >
                <Send aria-hidden /> {isLive ? t('keys.applyLive') : t('keys.applyDemo')}
              </button>
              <button type="button" className="btn btn--ghost btn--sm" disabled={busy} onClick={restoreLayer}>
                {t('keys.restoreDefaults')}
              </button>
            </div>
          </div>

          <div className="remap__body">
            {/* Key binding editor */}
            <div className="remap__section">
              <div className="field">
                <label className="field__label" htmlFor="hfd-bind-type">
                  <strong>{selKey.name}</strong> ({t('keys.bindType')})
                </label>
                <div className="field__row">
                  <select
                    id="hfd-bind-type"
                    className="input input--sm"
                    value={isAdvancedPage ? 'DEFAULT' : currentBinding.page}
                    onChange={e => {
                      const page = e.target.value as HfdKeyBinding['page']
                      if (page === 'DEFAULT') assignBinding({ page: 'DEFAULT' })
                      else if (page === 'KEYBOARD')
                        assignBinding({
                          page: 'KEYBOARD',
                          keyCode: currentBinding.keyCode ?? selKey.keyCode ?? 4,
                          value: currentBinding.keyCode ?? selKey.keyCode ?? 4,
                        })
                      else if (page === 'MOUSE')
                        assignBinding({ page: 'MOUSE', mouseType: 1, mouseValue: 1, value: 1 })
                      else if (page === 'CONSUMER_KEY')
                        assignBinding({ page: 'CONSUMER_KEY', value: 0x00cd })
                      else if (page === 'CB')
                        assignBinding({ page: 'CB', mod1: 224, mod2: 0, keyCode: 6, value: 6 })
                      else if (page === 'MACRO')
                        assignBinding({
                          page: 'MACRO',
                          macroId: draftMacros[0]?.id ?? 0,
                          macroMode: 0,
                          value: draftMacros[0]?.id ?? 0,
                        })
                    }}
                  >
                    <option value="DEFAULT">{t('keys.bindDefault')}</option>
                    <option value="KEYBOARD">{t('keys.bindKeyboard')}</option>
                    <option value="MOUSE">{t('keys.bindMouse')}</option>
                    <option value="CONSUMER_KEY">{t('keys.bindConsumer')}</option>
                    <option value="CB">{t('keys.bindCombo')}</option>
                    <option value="MACRO">{t('keys.bindMacro')}</option>
                  </select>
                  <button
                    type="button"
                    className="btn btn--outline btn--sm"
                    onClick={() => assignBinding({ page: 'DEFAULT' })}
                  >
                    <RotateCcw aria-hidden /> {t('keys.resetKey')}
                  </button>
                </div>
              </div>

              {isAdvancedPage && (
                <p className="notice notice--info" style={{ fontSize: 12, padding: '6px 10px' }}>
                  {t('keys.bindAdvancedHint', { page: currentBinding.page })}
                </p>
              )}

              {currentBinding.page === 'KEYBOARD' && (
                <label className="field">
                  <span className="field__label">{t('keys.sends', { key: selKey.name })}</span>
                  <select
                    className="input input--sm"
                    value={currentBinding.keyCode ?? currentBinding.value ?? 0}
                    onChange={e => {
                      const kc = Number(e.target.value)
                      assignBinding({ page: 'KEYBOARD', keyCode: kc, value: kc, name: hidName(kc) })
                    }}
                  >
                    {keyOptions.map((o, i) => (
                      <option key={`${o.keyCode}-${i}`} value={o.keyCode}>
                        {o.label === '— Disabled —' ? t('keys.disabled') : o.label}
                      </option>
                    ))}
                  </select>
                </label>
              )}

              {currentBinding.page === 'MOUSE' && (
                <label className="field">
                  <span className="field__label">{t('keys.mouseAction')}</span>
                  <select
                    className="input input--sm"
                    value={`${currentBinding.mouseType ?? 1}:${currentBinding.mouseValue ?? 1}`}
                    onChange={e => {
                      const [mt, mv] = e.target.value.split(':').map(Number)
                      assignBinding({
                        page: 'MOUSE',
                        mouseType: mt === 3 ? 3 : 1,
                        mouseValue: mv,
                        value: mv,
                      })
                    }}
                  >
                    {MOUSE_PRESETS.map(p => (
                      <option key={`${p.mouseType}:${p.mouseValue}`} value={`${p.mouseType}:${p.mouseValue}`}>
                        {t(`keys.${p.labelKey}`)}
                      </option>
                    ))}
                  </select>
                </label>
              )}

              {currentBinding.page === 'CONSUMER_KEY' && (
                <label className="field">
                  <span className="field__label">{t('keys.mediaAction')}</span>
                  <select
                    className="input input--sm"
                    value={currentBinding.value ?? 0x00cd}
                    onChange={e => assignBinding({ page: 'CONSUMER_KEY', value: Number(e.target.value) })}
                  >
                    {CONSUMER_PRESETS.map(p => (
                      <option key={p.usage} value={p.usage}>
                        {t(`keys.${p.labelKey}`)}
                      </option>
                    ))}
                  </select>
                </label>
              )}

              {currentBinding.page === 'CB' && (
                <div className="hfd-combo-grid">
                  <label className="field">
                    <span className="field__label">{t('keys.comboMod1')}</span>
                    <select
                      className="input input--sm"
                      value={currentBinding.mod1 ?? 0}
                      onChange={e =>
                        assignBinding({
                          ...currentBinding,
                          page: 'CB',
                          mod1: Number(e.target.value),
                        })
                      }
                    >
                      {HFD_MODIFIER_OPTIONS.map(m => (
                        <option key={m.code} value={m.code}>
                          {m.label}
                        </option>
                      ))}
                    </select>
                  </label>
                  <label className="field">
                    <span className="field__label">{t('keys.comboMod2')}</span>
                    <select
                      className="input input--sm"
                      value={currentBinding.mod2 ?? 0}
                      onChange={e =>
                        assignBinding({
                          ...currentBinding,
                          page: 'CB',
                          mod2: Number(e.target.value),
                        })
                      }
                    >
                      {HFD_MODIFIER_OPTIONS.map(m => (
                        <option key={m.code} value={m.code}>
                          {m.label}
                        </option>
                      ))}
                    </select>
                  </label>
                  <label className="field">
                    <span className="field__label">{t('keys.comboKey')}</span>
                    <select
                      className="input input--sm"
                      value={currentBinding.keyCode ?? currentBinding.value ?? 4}
                      onChange={e => {
                        const kc = Number(e.target.value)
                        assignBinding({ ...currentBinding, page: 'CB', keyCode: kc, value: kc })
                      }}
                    >
                      {keyOptions
                        .filter(k => k.keyCode > 0 && k.keyCode < 224)
                        .map((o, i) => (
                          <option key={`${o.keyCode}-${i}`} value={o.keyCode}>
                            {o.label}
                          </option>
                        ))}
                    </select>
                  </label>
                </div>
              )}

              {currentBinding.page === 'MACRO' && (
                <div className="hfd-combo-grid">
                  <label className="field">
                    <span className="field__label">{t('keys.macroSlot')}</span>
                    <select
                      className="input input--sm"
                      value={currentBinding.macroId ?? 0}
                      onChange={e => {
                        const id = Number(e.target.value)
                        assignBinding({ ...currentBinding, page: 'MACRO', macroId: id, value: id })
                      }}
                    >
                      {(draftMacros.length > 0 ? draftMacros : [{ id: 0, name: 'M1', actions: [] }]).map(
                        m => (
                          <option key={m.id} value={m.id}>
                            #{m.id + 1} · {m.name}
                          </option>
                        ),
                      )}
                    </select>
                  </label>
                  <label className="field">
                    <span className="field__label">{t('keys.macroMode')}</span>
                    <select
                      className="input input--sm"
                      value={currentBinding.macroMode ?? 0}
                      onChange={e =>
                        assignBinding({
                          ...currentBinding,
                          page: 'MACRO',
                          macroMode: Number(e.target.value),
                        })
                      }
                    >
                      <option value={0}>{t('keys.macroModeOnce')}</option>
                      <option value={1}>{t('keys.macroModeHold')}</option>
                      <option value={2}>{t('keys.macroModeToggle')}</option>
                    </select>
                  </label>
                </div>
              )}

              <div className="remap__status-line">
                <span className="muted">{t('keys.hfdBindingsCount', { count: changedCount })}</span>
              </div>
            </div>

            {/* Multi-Macro Editor (0x15 / 0x25) */}
            <div className="remap__section">
              <div className="field__label-row">
                <span className="field__label">
                  <TextCursorInput aria-hidden />{' '}
                  {t('keys.macroList', { used: macroBytesUsed, max: macroSpaceSize })}
                </span>
                <div className="actions">
                  <button type="button" className="btn btn--outline btn--sm" onClick={createMacro}>
                    <Plus aria-hidden /> {t('keys.macroNew')}
                  </button>
                  {onApplyHfdMacros && (
                    <button
                      type="button"
                      className="btn btn--primary btn--sm"
                      disabled={busy || macroBytesUsed > macroSpaceSize}
                      onClick={() => void saveAllMacros()}
                    >
                      <Send aria-hidden /> {t('keys.macroSaveAll')}
                    </button>
                  )}
                </div>
              </div>

              <div className="meter meter--sm" aria-hidden>
                <i
                  style={{
                    width: `${Math.min(100, (macroBytesUsed / Math.max(1, macroSpaceSize)) * 100)}%`,
                  }}
                />
              </div>

              <div className="field__row">
                <select
                  className="input input--sm"
                  aria-label={t('keys.macroSlot')}
                  value={activeMacroId}
                  onChange={e => setActiveMacroId(Number(e.target.value))}
                >
                  {draftMacros.length === 0 ? (
                    <option value={0}>#1 · M1 (0)</option>
                  ) : (
                    draftMacros.map(m => (
                      <option key={m.id} value={m.id}>
                        #{m.id + 1} · {m.name} ({m.actions.length})
                      </option>
                    ))
                  )}
                </select>
                {currentMacro && (
                  <>
                    <input
                      type="text"
                      className="input input--sm"
                      value={currentMacro.name}
                      aria-label={t('keys.macroName')}
                      maxLength={24}
                      onChange={e => updateCurrentMacro(m => ({ ...m, name: e.target.value }))}
                    />
                    <button
                      type="button"
                      className="icon-btn icon-btn--danger"
                      onClick={() => deleteMacro(currentMacro.id)}
                      aria-label={t('keys.macroDelete')}
                      title={t('keys.macroDelete')}
                    >
                      <Trash2 aria-hidden />
                    </button>
                  </>
                )}
              </div>

              <div className="field__row">
                <input
                  className="input input--sm"
                  type="text"
                  value={macroText}
                  maxLength={32}
                  onChange={e => setMacroText(e.target.value)}
                  placeholder={t('keys.macroPlaceholder')}
                />
                <button
                  type="button"
                  className="btn btn--outline btn--sm"
                  disabled={!macroText.trim()}
                  onClick={generateActionsFromText}
                >
                  {t('keys.macroFromText')}
                </button>
              </div>

              <div className="field__row">
                <select
                  className="input input--sm"
                  value={stepKeyCode}
                  onChange={e => setStepKeyCode(Number(e.target.value))}
                >
                  {keyOptions
                    .filter(k => k.keyCode > 0)
                    .map((o, i) => (
                      <option key={`${o.keyCode}-${i}`} value={o.keyCode}>
                        {o.label}
                      </option>
                    ))}
                </select>
                <select
                  className="input input--sm"
                  value={stepPress ? 'down' : 'up'}
                  onChange={e => setStepPress(e.target.value === 'down')}
                >
                  <option value="down">{t('keys.macroPress')}</option>
                  <option value="up">{t('keys.macroRelease')}</option>
                </select>
                <input
                  type="number"
                  className="input input--sm mono"
                  min={0}
                  max={65535}
                  value={stepDelay}
                  onChange={e => setStepDelay(Math.max(0, Number(e.target.value) || 0))}
                  style={{ width: 72, flex: 'none' }}
                  aria-label={t('keys.macroDelayMs')}
                />
                <button type="button" className="btn btn--outline btn--sm" onClick={addMacroStep}>
                  {t('keys.macroAddAction')}
                </button>
              </div>

              {currentMacro && currentMacro.actions.length > 0 ? (
                <div className="table-wrap table-wrap--short">
                  <table className="table table--mono">
                    <tbody>
                      {currentMacro.actions.map((a, idx) => (
                        <tr key={idx}>
                          <td>{idx + 1}</td>
                          <td>{a.isPress ? '↓' : '↑'} {hidName(a.keyCode)}</td>
                          <td>{a.delay} ms</td>
                          <td style={{ textAlign: 'right' }}>
                            <button
                              type="button"
                              className="icon-btn icon-btn--danger"
                              style={{ width: 24, height: 24 }}
                              onClick={() =>
                                updateCurrentMacro(m => ({
                                  ...m,
                                  actions: m.actions.filter((_, i) => i !== idx),
                                }))
                              }
                              aria-label={t('keys.macroDelete')}
                            >
                              <Trash2 aria-hidden style={{ width: 12, height: 12 }} />
                            </button>
                          </td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              ) : (
                <p className="remap__micro-hint muted">{t('keys.macroEmpty')}</p>
              )}
            </div>
          </div>
        </section>
        {aside}
      </div>
    </div>
  )
}

function LegacyKeyRemapPanel({
  isLive,
  onRead,
  onSend,
  aside,
}: Pick<Props, 'isLive' | 'onRead' | 'onSend' | 'aside'>) {
  const { t } = useI18n()

  const targets: { label: string; a: KeyAssignment }[] = useMemo(
    () => [
      { label: t('keys.disabled'), a: [0x20, 0, 0] },
      ...KEY_LAYOUT.filter(k => DEFAULTS[k.id][0] === 0x20).map(k => ({
        label: k.label,
        a: DEFAULTS[k.id],
      })),
      { label: t('keys.insert'), a: [0x20, 0, 0x49] },
      { label: t('keys.printScreen'), a: [0x20, 0, 0x46] },
      { label: t('keys.scrollLock'), a: [0x20, 0, 0x47] },
      { label: t('keys.pause'), a: [0x20, 0, 0x48] },
      { label: t('keys.menu'), a: [0x20, 0, 0x65] },
    ],
    [t],
  )

  const targetLabel = (a: KeyAssignment) =>
    same(a, MACRO_KEY)
      ? t('keys.macro')
      : targets.find(tgt => same(tgt.a, a))?.label ?? hexDump(Uint8Array.from(a))

  const [map, setMap] = useState<KeyAssignment[]>(() => keymapStore.load() ?? DEFAULTS)
  const [device, setDevice] = useState<KeyAssignment[] | null>(null)
  const [read, setRead] = useState<'reading' | 'failed' | null>(null)
  const [selected, setSelected] = useState<number>(KEY_LAYOUT[0].id)
  const [macroText, setMacroText] = useState('')
  const macroEvents = useMemo(() => textToMacro(macroText), [macroText])
  const changed = useMemo(() => KEY_LAYOUT.filter(k => !same(map[k.id], DEFAULTS[k.id])), [map])
  const matches = useMemo(() => (device ? map.every((a, i) => same(a, device[i])) : null), [map, device])
  const sel = KEY_LAYOUT.find(k => k.id === selected)!

  const assign = (a: KeyAssignment) =>
    setMap(m =>
      m.map((x, i) => {
        if (i === selected) return a
        return same(a, MACRO_KEY) && same(x, MACRO_KEY) ? DEFAULTS[i] : x
      }),
    )

  useEffect(() => {
    if (!isLive) {
      setDevice(null)
      setRead(null)
      return
    }
    let alive = true
    setRead('reading')
    onRead().then(back => {
      if (!alive) return
      if (back) {
        setDevice(back)
        setMap(back)
        setRead(null)
      } else setRead('failed')
    })
    return () => {
      alive = false
    }
  }, [isLive, onRead])

  const send = async (next: KeyAssignment[], what: string, extra: Uint8Array[] = []) => {
    keymapStore.save(next)
    const packets = [...extra, ...buildKeymapPackets(next, device ?? undefined)]
    if (!packets.length) {
      setMap(next)
      return
    }
    try {
      await onSend(packets, what)
    } catch {
      return
    }
    const back = await onRead()
    if (back) {
      setDevice(back)
      setMap(back)
      setRead(null)
    } else {
      setMap(next)
      setDevice(null)
      setRead('failed')
    }
  }

  const sendMacro = () => {
    const next = map.map((x, i) => (i === selected ? MACRO_KEY : same(x, MACRO_KEY) ? DEFAULTS[i] : x))
    setMap(next)
    void send(next, `macro "${macroText}" on ${sel.label}`, buildMacroPackets(macroEvents))
  }

  const current = targets.findIndex(tgt => same(tgt.a, map[selected]))
  return (
    <div className="page page--fit page--keys">
      <div className="stage">
        <BoardRender
          ariaLabel={t('keys.boardAria')}
          selected={selected}
          onKeyClick={k => setSelected(k.id)}
          overlay={k =>
            same(map[k.id], DEFAULTS[k.id]) ? undefined : { label: targetLabel(map[k.id]), marked: true }
          }
        />
      </div>
      <div className="split split--compact">
        <section className="panel panel--remap" aria-labelledby="remap-h">
          <div className="panel__head">
            <h2 id="remap-h">
              <KeyboardIcon aria-hidden /> {t('keys.title')}
            </h2>
            <div className="actions actions--compact">
              <button
                className="btn btn--primary btn--sm"
                onClick={() => void send(map, `keymap (${changed.length} remapped)`)}
              >
                <Send aria-hidden /> {isLive ? t('keys.applyLive') : t('keys.applyDemo')}
              </button>
              <button className="btn btn--ghost btn--sm" onClick={() => void send(DEFAULTS, 'default keymap')}>
                {t('keys.restoreDefaults')}
              </button>
            </div>
          </div>

          <div className="remap__body">
            <div className="remap__section">
              <div className="field">
                <label className="field__label" htmlFor="remap-target">
                  {t('keys.sends', { key: sel.label })}
                </label>
                <div className="field__row">
                  <select
                    id="remap-target"
                    className="input input--sm"
                    value={current}
                    onChange={e => assign(targets[+e.target.value].a)}
                  >
                    {current < 0 && <option value={-1}>{targetLabel(map[selected])}</option>}
                    {targets.map((tgt, i) => (
                      <option key={i} value={i}>
                        {tgt.label}
                      </option>
                    ))}
                  </select>
                  <button className="btn btn--outline btn--sm" onClick={() => assign(DEFAULTS[selected])}>
                    <RotateCcw aria-hidden /> {t('keys.resetKey')}
                  </button>
                </div>
              </div>
              <div className="remap__status-line">
                <span className="muted">
                  {device
                    ? matches
                      ? t('keys.tableMatches')
                      : t('keys.tablePending')
                    : !isLive
                      ? t('keys.connectToRead')
                      : read === 'failed'
                        ? t('keys.readFailed')
                        : t('keys.readingTable')}
                </span>
                <span className="remap__status-sep" aria-hidden>
                  ·
                </span>
                <span className="muted">
                  {changed.length
                    ? t('keys.remappedList', {
                        list: changed.map(k => `${k.label} → ${targetLabel(map[k.id])}`).join(', '),
                      })
                    : t('keys.noneRemapped')}
                </span>
              </div>
            </div>

            <div className="remap__section">
              <div className="field">
                <div className="field__label-row">
                  <label className="field__label" htmlFor="macro-text">
                    <TextCursorInput aria-hidden /> {t('keys.macroTextFor', { key: sel.label })}
                  </label>
                  <span className="field__counter">
                    {t('keys.charsCounter', { count: macroText.length, max: MACRO_MAX })}
                  </span>
                </div>
                <div className="field__row">
                  <input
                    id="macro-text"
                    className="input input--sm"
                    type="text"
                    value={macroText}
                    maxLength={MACRO_MAX}
                    onChange={e => setMacroText(e.target.value)}
                    placeholder={t('keys.macroPlaceholder')}
                  />
                  <button
                    className="btn btn--outline btn--sm"
                    disabled={!macroEvents.length}
                    onClick={sendMacro}
                  >
                    {t('keys.assignMacro')}
                  </button>
                </div>
              </div>
              <div className="meter meter--sm" aria-hidden>
                <i style={{ width: `${(macroText.length / MACRO_MAX) * 100}%` }} />
              </div>
              <p className="remap__micro-hint muted">{t('keys.macroHint')}</p>
              <p className="remap__micro-hint muted">{t('keys.resetHint')}</p>
            </div>
          </div>
        </section>
        {aside}
      </div>
    </div>
  )
}

export function KeyRemapPanel(props: Props) {
  if (props.family === 'hfd' && props.hfdKeymap && props.onApplyHfdKeymap) {
    return (
      <HfdKeyRemapPanel
        isLive={props.isLive}
        aside={props.aside}
        hfdKeymap={props.hfdKeymap}
        hfdFnKeymap={props.hfdFnKeymap ?? {}}
        hfdMacros={props.hfdMacros ?? []}
        macroSpaceSize={props.macroSpaceSize ?? 512}
        onApplyHfdKeymap={props.onApplyHfdKeymap}
        onApplyHfdFnKeymap={props.onApplyHfdFnKeymap}
        onApplyHfdMacros={props.onApplyHfdMacros}
      />
    )
  }
  return (
    <LegacyKeyRemapPanel
      isLive={props.isLive}
      onRead={props.onRead}
      onSend={props.onSend}
      aside={props.aside}
    />
  )
}
