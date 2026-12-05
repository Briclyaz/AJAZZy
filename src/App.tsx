import { useCallback, useEffect, useMemo, useRef, useState } from 'react'
import { BookmarkPlus, Send } from 'lucide-react'
import type {
  HeProfile,
  HfdKeyBinding,
  HfdLedEffect,
  LightingState,
  Profile,
  ProtocolFamilyResolved,
} from './lib/types'

import { Sidebar, ConnectScreen, Toast } from './components/Shell'
import { LightingPage } from './components/LightingPage'
import { BoardRender, KeySoundToggle, motionFor, setLeds, type BoardMotion } from './components/BoardRender'
import { KeyboardView } from './components/KeyboardView'
import { ProfilesPanel } from './components/ProfilesPanel'
import { SettingsPanel } from './components/SettingsPanel'
import { KeyRemapPanel } from './components/KeyRemapPanel'
import { KeyboardOptionsPanel } from './components/KeyboardOptionsPanel'
import { HePanel } from './components/HePanel'
import { CapturePanel } from './components/CapturePanel'
import { Dialog } from './components/Dialog'
import { buildReport, type KeyboardReads } from './lib/report'
import { KeyboardCard } from './components/KeyboardCard'

import {
  modeName,
  resolveProtocolFamily,
  rgbToHex,
  MODE_STATIC,
  MAX_SPEED,
  readKeyboardOptions,
  buildKeyboardOptionsPackets,
  type KeyboardOptions,
} from './lib/protocol'
import {
  HFD_LED_CUSTOM_MODE,
  HFD_RESET_SUBCMD,
  hfdReportRateToHz,
} from './lib/hfdProtocol'
import { cleanHeProfiles, heProfileStore } from './lib/store'
import {
  useDevice,
  useSettings,
  useProfiles,
  useLightingState,
  useStatus,
  useActiveTab,
  useHfdState,
  readLightingBlock,
  readKeymap,
  readDeviceInfoBlock,
  exclusive,
} from './lib/hooks'
import { formatProfileCount, translateHfdModeName, useI18n } from './lib/i18n'

function hfdMotionFor(mode: number): BoardMotion {
  if (mode === 7 || mode === 254) return 'breath'
  if (mode === 8 || mode === 9 || mode === 10 || mode === 14) return 'rainbow'
  if (
    mode === 4 || mode === 5 || mode === 6 || mode === 11 || mode === 12 ||
    (mode >= 15 && mode <= 19)
  ) {
    return 'wave'
  }
  return 'static'
}

function App() {
  const { lang, t } = useI18n()
  const device = useDevice()
  const { settings, setSettings, reset: resetSettings } = useSettings()
  const { profiles, addProfile, removeProfile, importProfiles } = useProfiles()
  const [heProfiles, setHeProfiles] = useState<HeProfile[]>(() => heProfileStore.load())
  const { status, setStatus, ok, err, info } = useStatus()
  const [activeTab, setActiveTab] = useActiveTab('lighting')
  // ?demo opens straight into demo mode (shareable link, screenshots).
  const [confirmReset, setConfirmReset] = useState(false)
  const [exploring, setExploring] = useState(() => new URLSearchParams(location.search).has('demo'))

  // Dismiss any active toast formatted in the previous language when toggling EN <-> RU.
  const prevLangRef = useRef(lang)
  useEffect(() => {
    if (prevLangRef.current !== lang) {
      prevLangRef.current = lang
      setStatus('')
    }
  }, [lang, setStatus])

  // Resolve the wire protocol: live connection uses VID/PID/usagePage; demo mode uses settings.demoModel.
  const family: ProtocolFamilyResolved = useMemo(() => {
    if (device.isConnected && device.info) {
      return resolveProtocolFamily(
        settings.protocolFamily,
        device.info.vendorId,
        device.info.productId,
        device.info.usagePage,
      )
    }
    if (settings.protocolFamily !== 'auto') return settings.protocolFamily
    return (settings.demoModel ?? 'ak820max-he') === 'ak820' ? 'evision' : 'hfd'
  }, [device.isConnected, device.info, settings.protocolFamily, settings.demoModel])

  const isHfd = family === 'hfd'
  const { lighting, setLighting, apply, sendPackets, applyPerKey } = useLightingState(
    device.controller,
    settings,
    family,
  )
  const hfd = useHfdState(device.controller, device.isConnected, family)

  const localizeError = useCallback(
    (e: unknown): string => {
      const name = (e as DOMException | undefined)?.name ?? ''
      const msg = String((e as Error | undefined)?.message ?? e ?? '')
      if (/failed to open/i.test(msg) || name === 'InvalidStateError') return t('toast.errBusy')
      if (
        /not connected|not opened|failed to (write|send|receive)|disconnected/i.test(msg) ||
        name === 'NetworkError' ||
        name === 'NotFoundError'
      ) {
        return t('toast.errDisconnected')
      }
      if (name === 'SecurityError' || name === 'NotAllowedError') return t('toast.errSecurity')
      if (/timed out/i.test(msg)) return t('toast.errTimeout')
      return msg || t('toast.errGeneric')
    },
    [t],
  )

  const describeLighting = useCallback(
    (p: Profile): string =>
      `${p.name} · ${p.mode === MODE_STATIC ? t('lighting.solidColour') : modeName(p.mode, settings.modes)} · ${rgbToHex(p.r, p.g, p.b).toUpperCase()} · ${t('lighting.brightness').toLowerCase()} ${p.brightness}`,
    [settings.modes, t],
  )

  // What the keyboard last received, so the Apply panel can say what is unsent.
  const [lastApplied, setLastApplied] = useState<LightingState | null>(null)
  const [lastAppliedHfd, setLastAppliedHfd] = useState<HfdLedEffect | null>(null)
  const hfdLedAutoTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null)
  const hfdLedPendingRef = useRef<HfdLedEffect | null>(null)

  const unsent = useMemo(() => {
    if (isHfd) {
      const a = lastAppliedHfd
      const b = hfd.profile.lighting
      if (!a) return [t('lighting.unsentEverything')]
      const out: string[] = []
      if (a.mode !== b.mode) out.push(t('lighting.unsentEffect'))
      if (a.red !== b.red || a.green !== b.green || a.blue !== b.blue) out.push(t('lighting.unsentColour'))
      if (a.brightness !== b.brightness) out.push(t('lighting.unsentBrightness'))
      if (a.speed !== b.speed) out.push(t('lighting.unsentSpeed'))
      if (a.direction !== b.direction) out.push(t('lighting.unsentDirection'))
      if (a.colorMode !== b.colorMode) out.push(t('lighting.unsentRandom'))
      return out
    }
    const a = lastApplied
    if (!a) return [t('lighting.unsentEverything')]
    const out: string[] = []
    if (a.mode !== lighting.mode) out.push(t('lighting.unsentEffect'))
    if (a.r !== lighting.r || a.g !== lighting.g || a.b !== lighting.b) out.push(t('lighting.unsentColour'))
    if (a.brightness !== lighting.brightness) out.push(t('lighting.unsentBrightness'))
    if (a.speed !== lighting.speed) out.push(t('lighting.unsentSpeed'))
    if (a.direction !== lighting.direction) out.push(t('lighting.unsentDirection'))
    if (a.rainbow !== lighting.rainbow) out.push(t('lighting.unsentRandom'))
    return out
  }, [isHfd, lastAppliedHfd, hfd.profile.lighting, lastApplied, lighting, t])

  // Clear applied-diff markers and pending auto-apply timers when disconnecting or switching device family.
  useEffect(() => {
    setLastApplied(null)
    setLastAppliedHfd(null)
    if (hfdLedAutoTimerRef.current !== null) {
      clearTimeout(hfdLedAutoTimerRef.current)
      hfdLedAutoTimerRef.current = null
    }
    hfdLedPendingRef.current = null
    return () => {
      if (hfdLedAutoTimerRef.current !== null) {
        clearTimeout(hfdLedAutoTimerRef.current)
        hfdLedAutoTimerRef.current = null
      }
    }
  }, [device.isConnected, family])

  // Notify on 2.4G sleep / wake / link-loss async events.
  const prevSleepRef = useRef(false)
  const prevDiscRef = useRef(false)
  useEffect(() => {
    if (!device.isConnected || !isHfd) {
      prevSleepRef.current = false
      prevDiscRef.current = false
      return
    }
    if (hfd.is24gSleeping && !prevSleepRef.current) {
      info(`${t('toast.sleep24gTitle')}\n${t('toast.sleep24gDetail')}`)
    } else if (!hfd.is24gSleeping && prevSleepRef.current) {
      ok(t('toast.wake24gTitle'))
    }
    prevSleepRef.current = hfd.is24gSleeping

    if (hfd.is24gDisconnected && !prevDiscRef.current) {
      err(`${t('toast.disconnect24gTitle')}\n${t('toast.disconnect24gDetail')}`)
    }
    prevDiscRef.current = hfd.is24gDisconnected
  }, [device.isConnected, isHfd, hfd.is24gSleeping, hfd.is24gDisconnected, info, ok, err, t])

  // --- Connection ---
  const handleConnect = useCallback(async () => {
    info(`${t('toast.chooseTitle')}\n${t('toast.chooseDetail')}`)
    try {
      const di = await device.connect(settings.vid, settings.pid, settings.showAllDevices)
      setExploring(false)
      ok(`${t('toast.connectedTitle', { name: di.productName || 'AK820' })}\n${t('toast.connectedDetail')}`)
    } catch (e) {
      const errObj = e as DOMException
      if (errObj && errObj.name === 'NotFoundError') {
        info(`${t('toast.cancelledTitle')}\n${t('toast.cancelledDetail')}`)
      } else {
        err(`${t('toast.connectErrTitle')}\n${localizeError(e)}`)
      }
    }
  }, [device, settings.vid, settings.pid, settings.showAllDevices, ok, err, info, t, localizeError])

  const handleDisconnect = useCallback(async () => {
    try {
      await device.disconnect()
      info(`${t('toast.disconnectedTitle')}\n${t('toast.disconnectedDetail')}`)
    } catch (e) {
      err(t('toast.disconnectErr', { error: localizeError(e) }))
    }
  }, [device, err, info, t, localizeError])

  // --- Auto-reconnect ---
  const reconnecting = useRef(false)
  const { isConnected, info: devInfo, reconnect, switchToMock } = device
  useEffect(() => {
    if (!('hid' in navigator)) return
    const tryReconnect = () => {
      if (isConnected || reconnecting.current) return
      reconnecting.current = true
      reconnect(settings.vid, settings.pid)
        .then(di => {
          if (di) {
            setExploring(false)
            ok(`${t('toast.reconnectedTitle', { name: di.productName || 'AK820' })}\n${t('toast.reconnectedDetail')}`)
          }
        })
        .catch(e => console.info('[ak820] auto-reconnect failed:', e))
        .finally(() => {
          reconnecting.current = false
        })
    }
    const onUnplug = (e: Event) => {
      const d = (e as HIDConnectionEvent).device
      if (isConnected && d.vendorId === devInfo?.vendorId && d.productId === devInfo?.productId) {
        switchToMock()
        err(`${t('toast.unpluggedTitle')}\n${t('toast.unpluggedDetail')}`)
      }
    }
    let timer = 0
    const onPlug = () => {
      clearTimeout(timer)
      timer = window.setTimeout(tryReconnect, 600)
    }
    tryReconnect()
    navigator.hid.addEventListener('connect', onPlug)
    navigator.hid.addEventListener('disconnect', onUnplug)
    return () => {
      clearTimeout(timer)
      navigator.hid.removeEventListener('connect', onPlug)
      navigator.hid.removeEventListener('disconnect', onUnplug)
    }
  }, [isConnected, devInfo, reconnect, switchToMock, settings.vid, settings.pid, ok, err, t])

  const scheduleHfdLedAutoApply = useCallback(
    (next: HfdLedEffect) => {
      hfdLedPendingRef.current = next
      if (hfdLedAutoTimerRef.current !== null) {
        clearTimeout(hfdLedAutoTimerRef.current)
      }
      hfdLedAutoTimerRef.current = setTimeout(() => {
        hfdLedAutoTimerRef.current = null
        const target = hfdLedPendingRef.current
        if (!target || !device.isConnected) return
        void hfd
          .applyLedEffect(target)
          .then(() => {
            if (hfdLedPendingRef.current === target) {
              setLastAppliedHfd(target)
            }
          })
          .catch(e => {
            err(`${t('toast.applyErrTitle')}\n${localizeError(e)}`)
          })
      }, 300)
    },
    [device.isConnected, hfd, err, t, localizeError],
  )

  // --- Apply lighting ---
  const handleApply = useCallback(async () => {
    try {
      if (isHfd) {
        if (hfdLedAutoTimerRef.current !== null) {
          clearTimeout(hfdLedAutoTimerRef.current)
          hfdLedAutoTimerRef.current = null
        }
        hfdLedPendingRef.current = null
        const l = hfd.profile.lighting
        await hfd.applyLedEffect(l)
        setLastAppliedHfd(l)
        const what = translateHfdModeName(lang, l.mode)
        const colorHex = rgbToHex(l.red, l.green, l.blue).toUpperCase()
        ok(
          `${device.isConnected ? t('toast.appliedTitle') : t('toast.appliedDemoTitle')}\n${what} · ${colorHex} · ${t('lighting.brightness').toLowerCase()} ${l.brightness}${l.colorMode === 1 ? ` · ${t('lighting.unsentRandom')}` : ''}`,
        )
        return
      }
      await apply()
      setLastApplied(lighting)
      const what = lighting.mode === MODE_STATIC ? t('lighting.solidColour') : modeName(lighting.mode, settings.modes)
      ok(
        `${device.isConnected ? t('toast.appliedTitle') : t('toast.appliedDemoTitle')}\n${what} · ${rgbToHex(lighting.r, lighting.g, lighting.b).toUpperCase()} · ${t('lighting.brightness').toLowerCase()} ${lighting.brightness}${lighting.mode === MODE_STATIC ? '' : ` · ${t('lighting.speed').toLowerCase()} ${MAX_SPEED - lighting.speed + 1}`}${lighting.rainbow ? ` · ${t('lighting.unsentRandom')}` : ''}`,
      )
    } catch (e) {
      err(`${t('toast.applyErrTitle')}\n${localizeError(e)}`)
    }
  }, [isHfd, hfd, lang, apply, device.isConnected, lighting, settings.modes, ok, err, t, localizeError])

  // --- Per-key RGB ---
  const handleApplyPerKey = useCallback(
    (colorPackets: Uint8Array[]) => {
      applyPerKey(colorPackets)
        .then(() =>
          ok(
            `${device.isConnected ? t('toast.perkeyAppliedTitle') : t('toast.perkeyDemoTitle')}\n${t('perkey.noteSuffix', { count: 128 })}`,
          ),
        )
        .catch(e => err(`${t('toast.perkeyErrTitle')}\n${localizeError(e)}`))
    },
    [applyPerKey, device.isConnected, ok, err, t, localizeError],
  )

  const handleApplyHfdPerKey = useCallback(
    async (leds: typeof hfd.profile.customLeds) => {
      try {
        await hfd.applyCustomLeds(leds)
        const nextLighting = { ...hfd.profile.lighting, mode: HFD_LED_CUSTOM_MODE }
        await hfd.applyLedEffect(nextLighting)
        setLastAppliedHfd(nextLighting)
        ok(
          `${device.isConnected ? t('toast.perkeyAppliedTitle') : t('toast.perkeyDemoTitle')}\n${t('perkey.noteSuffix', { count: 128 })}`,
        )
      } catch (e) {
        err(`${t('toast.perkeyErrTitle')}\n${localizeError(e)}`)
      }
    },
    [hfd, device.isConnected, ok, err, t, localizeError],
  )

  // --- Keyboard options (EVision + HFD) ---
  const readBlock = useCallback(
    () => exclusive(() => readLightingBlock(device.controller, settings.reportIdMode, family)),
    [device.controller, settings.reportIdMode, family],
  )
  const handleReadOptions = useCallback(async () => {
    if (isHfd) return null
    const block = await readBlock()
    const opt = block ? readKeyboardOptions(block) : null
    setLeds({ win: !!opt?.winLock })
    return opt
  }, [isHfd, readBlock])

  // Light the W LED from the keyboard's real Win-lock state as soon as EVision connects.
  useEffect(() => {
    if (isHfd) {
      setLeds({ win: (hfd.profile.gameMode.gameMode & 0x01) !== 0 })
      return
    }
    if (device.isConnected) void handleReadOptions()
    else setLeds({ win: false })
  }, [isHfd, hfd.profile.gameMode.gameMode, device.isConnected, handleReadOptions])

  const handleWriteOptions = useCallback(
    async (opt: KeyboardOptions) => {
      const block = await readBlock()
      if (!block) {
        err(`${t('toast.connectFirstTitle')}\n${t('toast.connectFirstDetail')}`)
        return
      }
      sendPackets(buildKeyboardOptionsPackets(block, opt))
        .then(() => setLeds({ win: opt.winLock }))
        .then(() =>
          ok(
            `${t('toast.optionsSavedTitle')}\nWin ${opt.winLock ? t('kbcard.on') : t('kbcard.off')} · WASD ${opt.wasdSwap ? t('kbcard.on') : t('kbcard.off')} · ${['1000', '500', '250', '125'][opt.pollingRate]} Hz`,
          ),
        )
        .catch(e => err(`${t('toast.optionsErrTitle')}\n${localizeError(e)}`))
    },
    [readBlock, sendPackets, ok, err, t, localizeError],
  )

  const handleWriteHfdGameMode = useCallback(
    async (gm: typeof hfd.profile.gameMode) => {
      try {
        await hfd.applyGameMode(gm)
        ok(`${t('toast.optionsSavedTitle')}\n${hfdReportRateToHz(gm.reportRate)} Hz`)
      } catch (e) {
        err(`${t('toast.optionsErrTitle')}\n${localizeError(e)}`)
      }
    },
    [hfd, ok, err, t, localizeError],
  )

  const handleHfdFactoryReset = useCallback(
    async (subcmd: number) => {
      try {
        await hfd.factoryReset(subcmd)
        ok(t('toast.factoryResetTitle'))
      } catch (e) {
        err(`${t('toast.applyErrTitle')}\n${localizeError(e)}`)
      }
    },
    [hfd, ok, err, t, localizeError],
  )

  // --- Key remap & macros ---
  const handleSendKeymap = useCallback(
    (packets: Uint8Array[], what: string) =>
      sendPackets(packets)
        .then(() =>
          ok(
            `${device.isConnected ? t('toast.sentTitle') : t('toast.sentDemoTitle')}\n${what[0].toUpperCase()}${what.slice(1)}`,
          ),
        )
        .catch(e => err(`${t('toast.keymapErrTitle')}\n${localizeError(e)}`)),
    [sendPackets, device.isConnected, ok, err, t, localizeError],
  )

  const handleApplyHfdKeymap = useCallback(
    async (keymap: Record<number, HfdKeyBinding>) => {
      try {
        await hfd.applyKeymap(keymap)
        ok(device.isConnected ? t('toast.sentTitle') : t('toast.sentDemoTitle'))
      } catch (e) {
        err(`${t('toast.keymapErrTitle')}\n${localizeError(e)}`)
      }
    },
    [hfd, device.isConnected, ok, err, t, localizeError],
  )

  const handleApplyHfdFnKeymap = useCallback(
    async (fnKeymap: Record<number, HfdKeyBinding>) => {
      try {
        await hfd.applyFnKeymap(fnKeymap)
        ok(device.isConnected ? t('toast.sentTitle') : t('toast.sentDemoTitle'))
      } catch (e) {
        err(`${t('toast.keymapErrTitle')}\n${localizeError(e)}`)
      }
    },
    [hfd, device.isConnected, ok, err, t, localizeError],
  )

  const handleApplyHfdMacros = useCallback(
    async (macros: typeof hfd.profile.macros) => {
      try {
        await hfd.applyMacros(macros)
        ok(device.isConnected ? t('toast.sentTitle') : t('toast.sentDemoTitle'))
      } catch (e) {
        err(`${t('toast.keymapErrTitle')}\n${localizeError(e)}`)
      }
    },
    [hfd, device.isConnected, ok, err, t, localizeError],
  )

  const handleReadInfo = useCallback(
    () => exclusive(() => readDeviceInfoBlock(device.controller, settings.reportIdMode, family)),
    [device.controller, settings.reportIdMode, family],
  )

  const readKeyboard = useCallback(async (): Promise<KeyboardReads | null> => {
    if (!device.isConnected) return null
    if (isHfd) {
      const next = await hfd.refreshAll()
      const p = next ?? hfd.profile
      return {
        infoBlock: null,
        lighting: null,
        keymap: null,
        hfdDeviceInfo: next?.deviceInfo ?? hfd.deviceInfo,
        hfdGameMode: p.gameMode,
        hfdLedEffect: p.lighting,
        hfdBattery:
          hfd.batteryLevel !== null
            ? { level: hfd.batteryLevel, charging: hfd.chargeStatus === 1 }
            : null,
        hfdKeymapCount: Object.keys(p.keymap).length,
      }
    }
    return {
      infoBlock: await handleReadInfo(),
      lighting: await readBlock(),
      keymap: await exclusive(() => readKeymap(device.controller, settings.reportIdMode, family)),
    }
  }, [device.isConnected, device.controller, family, hfd, isHfd, settings.reportIdMode, handleReadInfo, readBlock])

  const collectReport = useCallback(
    async () => buildReport(device.controller, device.info, family, await readKeyboard()),
    [device.controller, device.info, family, readKeyboard],
  )

  const handleReadKeymap = useCallback(
    () => exclusive(() => readKeymap(device.controller, settings.reportIdMode, family)),
    [device.controller, settings.reportIdMode, family],
  )

  // --- EVision Profiles ---
  const handleSaveProfile = useCallback(
    (profile: Profile) => {
      addProfile(profile)
      ok(`${t('toast.profileSavedTitle')}\n${t('toast.profileSavedDetail', { name: profile.name })}`)
    },
    [addProfile, ok, t],
  )

  const handleLoadProfile = useCallback(
    (profile: Profile) => {
      const next: LightingState = {
        mode: profile.mode,
        r: profile.r,
        g: profile.g,
        b: profile.b,
        brightness: profile.brightness,
        speed: profile.speed,
        direction: profile.direction,
        rainbow: profile.rainbow,
      }
      setLighting(next)
      apply(next)
        .then(() => {
          setLastApplied(next)
          ok(`${t('toast.profileLoadedTitle')}\n${describeLighting(profile)}`)
        })
        .catch(e => err(`${t('toast.profileErrTitle')}\n${localizeError(e)}`))
    },
    [setLighting, apply, describeLighting, ok, err, t, localizeError],
  )

  const handleDeleteProfile = useCallback(
    (name: string) => {
      removeProfile(name)
      info(`${t('toast.profileDeletedTitle')}\n${t('toast.profileDeletedDetail', { name })}`)
    },
    [removeProfile, info, t],
  )

  const handleImportProfiles = useCallback(
    (data: unknown) => {
      const n = importProfiles(data)
      ok(`${t('toast.profilesImportedTitle')}\n${formatProfileCount(lang, n)}`)
    },
    [importProfiles, ok, t, lang],
  )

  // --- HE Profiles ---
  const handleSaveHeProfile = useCallback(
    (name: string) => {
      const toSave: HeProfile = {
        ...hfd.profile,
        name,
        deviceInfo: hfd.deviceInfo ?? hfd.profile.deviceInfo,
      }
      const nextList = heProfileStore.add(toSave)
      heProfileStore.setActiveName(name)
      setHeProfiles(nextList)
      ok(`${t('toast.profileSavedTitle')}\n${t('toast.profileSavedDetail', { name })}`)
    },
    [hfd.deviceInfo, hfd.profile, ok, t],
  )

  const handleDeleteHeProfile = useCallback(
    (name: string) => {
      setHeProfiles(heProfileStore.remove(name))
      info(`${t('toast.profileDeletedTitle')}\n${t('toast.profileDeletedDetail', { name })}`)
    },
    [info, t],
  )

  const handleLoadHeProfile = useCallback(
    async (profile: HeProfile, applyToDevice = false) => {
      try {
        heProfileStore.setActiveName(profile.name)
        await hfd.loadHeProfile(profile, applyToDevice)
        if (applyToDevice) setLastAppliedHfd(profile.lighting)
        ok(`${t('toast.profileLoadedTitle')}\n${profile.name}`)
      } catch (e) {
        err(`${t('toast.profileErrTitle')}\n${localizeError(e)}`)
      }
    },
    [hfd, ok, err, t, localizeError],
  )

  const handleImportHeData = useCallback(
    (data: unknown) => {
      if (data && typeof data === 'object' && !Array.isArray(data) && 'profile' in data) {
        const imported = heProfileStore.importOfficialJson(data)
        setHeProfiles(heProfileStore.load())
        hfd.setProfile(imported)
        ok(t('toast.officialImported', { name: imported.name }))
        return 1
      }
      const incoming = cleanHeProfiles(data)
      if (incoming.length === 0) throw new Error(t('profiles.importEmpty'))
      const byName = new Map(heProfileStore.load().map(p => [p.name, p]))
      incoming.forEach(p => byName.set(p.name, p))
      const merged = [...byName.values()]
      heProfileStore.save(merged)
      setHeProfiles(merged)
      ok(`${t('toast.profilesImportedTitle')}\n${formatProfileCount(lang, incoming.length)}`)
      return incoming.length
    },
    [hfd, lang, ok, t],
  )

  const handleSwitchOnboardProfile = useCallback(
    async (slot0Based: number) => {
      try {
        await hfd.switchOnboardProfile(slot0Based)
        ok(t('conn.profileSlot', { slot: slot0Based + 1 }))
      } catch (e) {
        err(`${t('toast.profileErrTitle')}\n${localizeError(e)}`)
      }
    },
    [hfd, ok, err, t, localizeError],
  )

  // --- Settings ---
  const handleSettingsChange = useCallback(
    (next: typeof settings) => {
      const idChanged = next.vid !== settings.vid || next.pid !== settings.pid || next.showAllDevices !== settings.showAllDevices
      setSettings(next)
      if (device.isConnected && idChanged) {
        info(`${t('toast.settingSavedTitle')}\n${t('toast.settingSavedDetail')}`)
      }
    },
    [setSettings, settings.vid, settings.pid, settings.showAllDevices, device.isConnected, info, t],
  )

  // --- Reset all ---
  const handleReset = useCallback(() => {
    resetSettings()
    setTimeout(() => location.reload(), 50)
  }, [resetSettings])

  // --- Global shortcut: Ctrl+Enter to apply ---
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key === 'Enter') {
        e.preventDefault()
        void handleApply()
      }
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [handleApply])

  const ready = device.isConnected || exploring
  let page = ready ? activeTab : 'lighting'
  if (page === 'he' && !isHfd) page = 'lighting'
  if (page === 'capture' && !settings.enableCapture) page = 'lighting'

  const hfdLed = hfd.profile.lighting
  const glow = isHfd
    ? rgbToHex(hfdLed.red, hfdLed.green, hfdLed.blue)
    : rgbToHex(lighting.r, lighting.g, lighting.b)

  const activeEffectLabel = isHfd
    ? translateHfdModeName(lang, hfdLed.mode)
    : lighting.mode === MODE_STATIC
      ? t('topbar.solidColour')
      : modeName(lighting.mode, settings.modes)

  const customLedOverlay = useMemo(() => {
    if (!isHfd || hfdLed.mode !== HFD_LED_CUSTOM_MODE) return undefined
    return (k: { id: number }) => {
      const c = hfd.profile.customLeds[k.id]
      return c ? { led: rgbToHex(c.red, c.green, c.blue) } : undefined
    }
  }, [isHfd, hfdLed.mode, hfd.profile.customLeds])

  const stage = (
    <div className="stage">
      <div className="stage__board">
        <BoardRender
          ariaLabel={`${t('app.title')}: ${activeEffectLabel}, ${glow}`}
          layout={isHfd ? 'ak820max-he' : 'ak820'}
          glow={glow}
          rainbow={isHfd ? hfdLed.colorMode === 1 : lighting.rainbow}
          dim={isHfd ? (hfdLed.mode === 0 || hfdLed.brightness === 0) : lighting.brightness === 0}
          level={isHfd ? Math.min(4, Math.max(1, hfdLed.brightness)) : lighting.brightness}
          motion={isHfd ? hfdMotionFor(hfdLed.mode) : motionFor(lighting.mode)}
          speed={isHfd ? Math.max(0, 5 - hfdLed.speed) : lighting.speed}
          overlay={customLedOverlay}
          wake
        />
      </div>
    </div>
  )

  const topbarPills = ['lighting', 'perkey', 'keys', 'he', 'profiles'].includes(page)
  const resetCount = isHfd ? heProfiles.length : profiles.length

  return (
    <div className={`app${ready ? '' : ' app--connect'}`}>
      <Sidebar
        active={ready ? page : null}
        onNavigate={setActiveTab}
        info={device.info}
        isConnected={device.isConnected}
        exploring={exploring}
        webHIDSupported={device.webHIDSupported}
        family={family}
        showCapture={Boolean(settings.enableCapture)}
        batteryLevel={hfd.batteryLevel}
        chargeStatus={hfd.chargeStatus}
        is24gSleeping={hfd.is24gSleeping}
        is24gDisconnected={hfd.is24gDisconnected}
        onConnect={handleConnect}
        onDisconnect={handleDisconnect}
      />

      <main className="main" key={ready ? page : 'connect'}>
        {!ready && (
          <ConnectScreen
            webHIDSupported={device.webHIDSupported}
            settings={settings}
            onConnect={handleConnect}
            onDemoModelChange={demoModel => setSettings({ ...settings, demoModel })}
            onExplore={() => {
              setExploring(true)
              info(`${t('toast.demoTitle')}\n${t('toast.demoDetail')}`)
            }}
          />
        )}

        {ready && topbarPills && (
          <div className="topbar">
            <div className="pills" aria-live="polite">
              <span className={`pill${device.isConnected ? ' pill--ok' : ' pill--demo'}`}>
                {device.isConnected ? t('topbar.connected') : t('topbar.demoNothingSent')}
              </span>
              <span className="pill">
                {activeEffectLabel} · {glow.toUpperCase()}
              </span>
              {isHfd && hfd.deviceInfo && (
                <span className="pill mono">
                  {hfdReportRateToHz(hfd.profile.gameMode.reportRate)} Hz
                </span>
              )}
            </div>
            <KeySoundToggle />
          </div>
        )}

        {ready && page === 'lighting' && (
          <div className="page page--fit page--fill">
            {stage}
            <LightingPage
              lighting={lighting}
              modes={settings.modes}
              onChange={setLighting}
              family={family}
              hfdLighting={hfd.profile.lighting}
              onHfdChange={next => {
                hfd.setProfile(prev => ({ ...prev, lighting: next }))
                if (device.isConnected) {
                  scheduleHfdLedAutoApply(next)
                }
              }}
              lightPositionControl={hfd.profile.gameMode.lightPositionControl}
              onLightPositionChange={pos => {
                const nextGm = { ...hfd.profile.gameMode, lightPositionControl: pos }
                void handleWriteHfdGameMode(nextGm)
              }}
              footer={
                <div className="effect-foot">
                  <div className="chips" aria-label={t('lighting.profiles')}>
                    <span className="chips__label">{t('lighting.profiles')}</span>
                    {isHfd
                      ? heProfiles.slice(0, 4).map(p => (
                          <button
                            key={p.name}
                            className="chip"
                            onClick={() => void handleLoadHeProfile(p, true)}
                            title={t('lighting.loadProfile', { name: p.name })}
                          >
                            <i
                              style={{ background: rgbToHex(p.lighting.red, p.lighting.green, p.lighting.blue) }}
                              aria-hidden
                            />
                            {p.name}
                          </button>
                        ))
                      : profiles.slice(0, 4).map(p => (
                          <button
                            key={p.name}
                            className="chip"
                            onClick={() => handleLoadProfile(p)}
                            title={t('lighting.loadProfile', { name: p.name })}
                          >
                            <i style={{ background: rgbToHex(p.r, p.g, p.b) }} aria-hidden />
                            {p.name}
                          </button>
                        ))}
                    <button className="chip chip--add" onClick={() => setActiveTab('profiles')}>
                      <BookmarkPlus aria-hidden /> {t('lighting.saveCurrent')}
                    </button>
                  </div>
                  <div className="applybar">
                    <span
                      className={`apply__state${unsent.length ? ' apply__state--pending' : ''}`}
                      aria-live="polite"
                    >
                      {!(isHfd ? lastAppliedHfd : lastApplied)
                        ? t('lighting.notSentYet')
                        : unsent.length
                          ? t('lighting.notSentPrefix', { items: unsent.join(', ') })
                          : t('lighting.keyboardMatches')}
                    </span>
                    <button className="btn btn--primary" onClick={() => void handleApply()}>
                      <Send aria-hidden /> {t('lighting.applyBtn')} <kbd>{t('lighting.ctrlEnter')}</kbd>
                    </button>
                  </div>
                </div>
              }
            />
          </div>
        )}

        {ready && page === 'perkey' && (
          <KeyboardView
            lighting={lighting}
            isLive={device.isConnected}
            family={family}
            onApplyPerKey={handleApplyPerKey}
            hfdCustomLeds={hfd.profile.customLeds}
            hfdLighting={hfd.profile.lighting}
            packetSize={device.info?.packetSize}
            onApplyHfdPerKey={handleApplyHfdPerKey}
          />
        )}

        {ready && page === 'keys' && (
          <KeyRemapPanel
            isLive={device.isConnected}
            onSend={handleSendKeymap}
            onRead={handleReadKeymap}
            family={family}
            hfdKeymap={hfd.profile.keymap}
            hfdFnKeymap={hfd.profile.fnKeymap}
            hfdMacros={hfd.profile.macros}
            macroSpaceSize={hfd.deviceInfo?.macroSpaceSize ?? 512}
            onApplyHfdKeymap={handleApplyHfdKeymap}
            onApplyHfdFnKeymap={handleApplyHfdFnKeymap}
            onApplyHfdMacros={handleApplyHfdMacros}
            aside={
              <KeyboardOptionsPanel
                isLive={device.isConnected}
                onRead={handleReadOptions}
                onWrite={handleWriteOptions}
                family={family}
                connectType={device.info?.connectType ?? 'usb'}
                hfdGameMode={hfd.profile.gameMode}
                onWriteHfdGameMode={handleWriteHfdGameMode}
                onFactoryReset={handleHfdFactoryReset}
              />
            }
          />
        )}

        {ready && page === 'he' && isHfd && (
          <HePanel
            isLive={device.isConnected}
            deviceInfo={hfd.deviceInfo}
            profile={hfd.profile}
            calibration={hfd.calibration}
            travelSamples={hfd.travelSamples}
            busy={hfd.busy}
            error={hfd.error}
            is24gSleeping={hfd.is24gSleeping}
            is24gDisconnected={hfd.is24gDisconnected}
            onApplyMagneticRT={hfd.applyMagneticRT}
            onApplyGameMode={hfd.applyGameMode}
            onApplyKeymap={hfd.applyKeymap}
            onApplyDks={hfd.applyDks}
            onRefreshAll={hfd.refreshAll}
            onStartCalibration={hfd.startCalibration}
            onStopCalibration={hfd.stopCalibration}
            onClearCalibration={() => hfd.factoryReset(HFD_RESET_SUBCMD.CLEAR_CALIBRATION)}
            onStartSimulation={hfd.startSimulation}
            onStopSimulation={hfd.stopSimulation}
            onSimulateTravel={hfd.simulateKeyTravel}
            onStatus={(message, type = 'info') => setStatus(message, type)}
          />
        )}

        {ready && page === 'profiles' && (
          <div className="page page--fit">
            {stage}
            <section className="panel" aria-label={t('profiles.title')}>
              <ProfilesPanel
                profiles={profiles}
                modes={settings.modes}
                currentLighting={lighting}
                onSave={handleSaveProfile}
                onDelete={handleDeleteProfile}
                onLoad={handleLoadProfile}
                onImport={handleImportProfiles}
                family={family}
                heProfiles={heProfiles}
                currentHeProfile={hfd.profile}
                hfdDeviceInfo={hfd.deviceInfo}
                onSaveHeProfile={handleSaveHeProfile}
                onDeleteHeProfile={handleDeleteHeProfile}
                onLoadHeProfile={handleLoadHeProfile}
                onImportHeData={handleImportHeData}
                onSwitchOnboardProfile={handleSwitchOnboardProfile}
                onNotify={(message, type = 'success') => setStatus(message, type)}
              />
            </section>
          </div>
        )}

        {ready && page === 'capture' && settings.enableCapture && (
          <div className="page">
            <CapturePanel controller={device.controller} />
          </div>
        )}

        {ready && page === 'settings' && (
          <div className="page page--settings">
            <section className="panel" aria-label={t('app.deviceMaxHe')}>
              <KeyboardCard
                info={device.info}
                modes={settings.modes}
                readKeyboard={readKeyboard}
                family={family}
                hfdDeviceInfo={hfd.deviceInfo}
                hfdGameMode={hfd.profile.gameMode}
                hfdLedEffect={hfd.profile.lighting}
                batteryLevel={hfd.batteryLevel}
                chargeStatus={hfd.chargeStatus}
                is24gSleeping={hfd.is24gSleeping}
                is24gDisconnected={hfd.is24gDisconnected}
                hfdKeymapCount={Object.keys(hfd.profile.keymap).length}
                onRefreshHfd={hfd.refreshAll}
              />
            </section>
            <section className="panel" aria-label={t('settings.title')}>
              <SettingsPanel
                settings={settings}
                onChange={handleSettingsChange}
                onReset={() => setConfirmReset(true)}
                onReport={collectReport}
              />
            </section>
          </div>
        )}
      </main>

      <Toast status={status} />

      {confirmReset && (
        <Dialog
          title={t('settings.confirmResetTitle')}
          onClose={() => setConfirmReset(false)}
          actions={
            <>
              <button className="btn btn--outline" onClick={() => setConfirmReset(false)}>
                {t('settings.keepData')}
              </button>
              <button className="btn btn--danger" onClick={handleReset}>
                {t('settings.confirmClearBtn')}
              </button>
            </>
          }
        >
          <p className="muted">
            {t('settings.confirmResetBody', { count: formatProfileCount(lang, resetCount) })}
          </p>
        </Dialog>
      )}
    </div>
  )
}

export default App
