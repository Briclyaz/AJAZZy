import { useCallback, useEffect, useRef, useState } from 'react'
import type {
  DeviceInfo,
  LightingState,
  Profile,
  Settings,
  StatusMessage,
  TabId,
  ProtocolFamilyResolved,
  ReportIdMode,
  HfdDeviceInfo,
  HfdGameMode,
  HfdLedEffect,
  HfdCustomLed,
  HfdKeyBinding,
  HfdMagneticAxisRT,
  HfdDksEntry,
  HfdMacro,
  HfdCalibrationState,
  HfdTravelSample,
  HeProfile,
} from './types'
import type { DeviceController } from './device'
import { MockController, WebHIDController } from './device.ts'
import { profileStore, settingsStore, cleanProfiles, defaultSettings, heProfileStore } from './store.ts'
import {
  DEFAULT_LIGHTING, buildApplyPackets, buildCustomModePacket, buildReadPacket, resolveSend,
  CMD_READ_LIGHTING, LIGHTING_BLOCK_LEN,
  buildKeymapReadPackets, parseKeymap, KEYMAP_BYTES, buildSyncPacket, type KeyAssignment,
} from './protocol.ts'
import {
  HFD_CMD,
  HFD_DEFAULT_PACKET_SIZE,
  HFD_MAGIC_IN,
  HFD_RESET_SUBCMD,
  buildHfd24gLiveRgb32Packets,
  buildHfd24gLiveRgb64Packets,
  buildHfdCalibrationPollV2Batch,
  buildHfdCalibrationStartV1Packet,
  buildHfdCalibrationStartV2Packet,
  buildHfdCalibrationStopV1Packet,
  buildHfdCalibrationStopV2Packet,
  buildHfdFactoryResetPacket,
  buildHfdGetCustomLedPackets,
  buildHfdGetDefaultFnMatrixPackets,
  buildHfdGetDeviceInfoPackets,
  buildHfdGetDksPackets,
  buildHfdGetGameModePackets,
  buildHfdGetKeymapPackets,
  buildHfdGetLedEffectPackets,
  buildHfdGetMacroDirPackets,
  buildHfdGetMacroReadPackets,
  buildHfdGetMagneticRTPackets,
  buildHfdSetCustomLedPackets,
  buildHfdSetDksPackets,
  buildHfdSetGameModePackets,
  buildHfdSetKeymapPackets,
  buildHfdSetLedEffectPackets,
  buildHfdSetMacroPackets,
  buildHfdSetMagneticRTPackets,
  buildHfdSetProfilePacket,
  buildHfdSimulationStartPacket,
  buildHfdSimulationStopPacket,
  buildHfdUsbLiveRgbPackets,
  calculateHfdMacroUsageBytes,
  createDefaultHeProfile,
  decodeHfdKeymap,
  defaultHfdCustomLeds,
  defaultHfdDeviceInfo,
  defaultHfdGameMode,
  defaultHfdLedEffect,
  defaultHfdMagneticRT,
  getConnectType,
  parseHfdAsyncEvent,
  parseHfdCalibrationPollV2Reply,
  parseHfdCustomLedData,
  parseHfdDeviceInfo,
  parseHfdDks,
  parseHfdGameMode,
  parseHfdLedEffect,
  parseHfdMacroBlob,
  parseHfdMacroDirectory,
  parseHfdMagneticRT,
  unpackHfd24gLiveRgb32,
  unpackHfd24gLiveRgb64,
  verifyHfdSetProfileReply,
} from './hfdProtocol.ts'
import { AK820MAX_KEY_LAYOUT } from './ak820maxLayout.ts'

// One USB conversation at a time. A second Apply (double click, held Ctrl+Enter,
// a profile click mid-write) waits for the first instead of interleaving its
// BEGIN/WRITE/END packets with it.
let usbQueue: Promise<unknown> = Promise.resolve()
export function exclusive<T>(fn: () => Promise<T>): Promise<T> {
  const run = usbQueue.then(fn, fn)
  usbQueue = run.catch(() => undefined)
  return run
}

// Browser USB errors in words a keyboard owner can act on.
export function friendlyError(e: unknown): string {
  const name = (e as DOMException | undefined)?.name ?? ''
  const msg = String((e as Error | undefined)?.message ?? e ?? '')
  if (/failed to open/i.test(msg) || name === 'InvalidStateError')
    return 'The keyboard is busy. Close the AJAZZ app or any other tab using it, then reconnect.'
  if (/not connected|not opened|failed to (write|send|receive)|disconnected/i.test(msg) || name === 'NetworkError' || name === 'NotFoundError')
    return 'The keyboard stopped answering. Check the cable and the wired switch, then reconnect.'
  if (name === 'SecurityError' || name === 'NotAllowedError')
    return 'The browser blocked USB access. Open the https:// address in Chrome or Edge and try again.'
  return msg || 'Something went wrong. Try again.'
}

// Send one fully-built 64-byte packet, choosing transport (OUTPUT vs feature)
// and report-ID split from the device's declared reports.
//   • EVision (0x320F): OUTPUT report, cmd 0x06 frame (byte 0 = 0x04 prefix).
//   • Sonix  (0x0C45): FEATURE report, mode at byte 0, reportId 0x00 + 64-byte
//     payload (or reportId = mode + 63-byte payload if the descriptor is
//     numbered — selected by Report ID mode = native).
async function sendPacket(
  controller: DeviceController,
  reportIdMode: ReportIdMode,
  pkt: Uint8Array,
  family: ProtocolFamilyResolved,
): Promise<void> {
  if (family === 'sonix') {
    // Sonix lighting lives on a FEATURE report. Default to the unnumbered
    // form (reportId 0, mode as payload byte 0) per docs/legacy-protocol-notes.md; 'native'
    // is the escape hatch for a numbered feature descriptor.
    const ids = controller.featureReportIds.length > 0 ? controller.featureReportIds : [0]
    const effective = reportIdMode === 'auto' ? 'payload' : reportIdMode
    const { reportId, data } = resolveSend(pkt, effective, ids)
    await controller.sendFeatureReport(reportId, data)
    return
  }
  // EVision / HFD: OUTPUT report; fall back to feature only if the device declares
  // no output reports (mock/demo has none — output is the safe default).
  if (family === 'hfd') {
    await controller.sendOutputReport(0, pkt)
    return
  }
  const useOutput =
    controller.outputReportIds.length > 0 || controller.featureReportIds.length === 0
  const ids = useOutput ? controller.outputReportIds : controller.featureReportIds
  const { reportId, data } = resolveSend(pkt, reportIdMode, ids)
  if (useOutput) await controller.sendOutputReport(reportId, data)
  else await controller.sendFeatureReport(reportId, data)
}

// Gap between successive packets in a multi-packet send. OpenRGB's reference
// EVision driver does a blocking hid_read after every hid_write, which paces
// the stream so the firmware can ingest each 64-byte frame. WebHID's
// sendReport resolves as soon as the OS accepts the buffer, so without a gap
// the per-key Custom color chunks (mode-select + 7 cmd-0x11 chunks) fire
// back-to-back and the firmware drops the color data — only the mode-switch
// lands, which is why "Custom mode switches but the picked color never shows".
// 30ms empirically matches the read-after-write cadence and is far below the
// threshold a user notices on a one-shot Apply.
const PACKET_GAP_MS = 30

function delay(ms: number): Promise<void> {
  return new Promise(r => setTimeout(r, ms))
}

// Send a read request (cmd, len, offset) and resolve with the `len` reply
// bytes, or null on timeout / demo mode. The keyboard answers on input report 4
// with the request header followed by the data.
async function readReply(
  controller: DeviceController, reportIdMode: ReportIdMode, family: ProtocolFamilyResolved,
  pkt: Uint8Array, len: number, timeoutMs = 300,
): Promise<Uint8Array | null> {
  if (controller.isMock || family !== 'evision') return null
  return new Promise(resolve => {
    let timer = 0
    const off = controller.onPacket(e => {
      if (e.dir !== 'in') return
      const d = e.reportId === 0 ? e.data.subarray(1) : e.data // drop prefix on unnumbered reports
      if (d[2] !== pkt[3] || d[3] !== pkt[4] || d[4] !== pkt[5] || d[5] !== pkt[6]) return
      window.clearTimeout(timer); off(); resolve(d.slice(7, 7 + len))
    })
    timer = window.setTimeout(() => { off(); resolve(null) }, timeoutMs)
    sendPacket(controller, reportIdMode, pkt, family).catch(() => { window.clearTimeout(timer); off(); resolve(null) })
  })
}

// The keyboard's current 29-byte lighting block (CMD 0x05), or null.
export function readLightingBlock(controller: DeviceController, reportIdMode: ReportIdMode, family: ProtocolFamilyResolved) {
  return readReply(controller, reportIdMode, family, buildReadPacket(CMD_READ_LIGHTING, LIGHTING_BLOCK_LEN), LIGHTING_BLOCK_LEN)
}

// The 34-byte device-info block the vendor app reads (`03 22`), for diagnostics.
export function readDeviceInfoBlock(controller: DeviceController, reportIdMode: ReportIdMode, family: ProtocolFamilyResolved) {
  return readReply(controller, reportIdMode, family, buildSyncPacket(), 0x22)
}

// The keyboard's live 384-byte keymap, or null. One reply cannot carry it, so
// it is read window by window at the same offsets the write uses.
export async function readKeymap(
  controller: DeviceController, reportIdMode: ReportIdMode, family: ProtocolFamilyResolved,
): Promise<KeyAssignment[] | null> {
  const out = new Uint8Array(KEYMAP_BYTES)
  for (const req of buildKeymapReadPackets()) {
    const off = req[5] | (req[6] << 8)
    const chunk = await readReply(controller, reportIdMode, family, req, req[4], 400)
    if (!chunk) return null
    out.set(chunk.subarray(0, req[4]), off)
  }
  return parseKeymap(out)
}

// =====================================================================
// useDevice — owns the controller + connection lifecycle
// =====================================================================
// Chrome on Android exposes navigator.hid but can't open a USB keyboard; Brave and
// Firefox hide it. Either way a phone gets the open-on-a-computer screen.
// ponytail: UA sniff as the fallback where userAgentData is missing (Safari, Firefox).
function canUseUsbKeyboard(): boolean {
  if (typeof navigator === 'undefined' || !('hid' in navigator)) return false
  const ua = navigator as Navigator & { userAgentData?: { mobile?: boolean } }
  const phone = ua.userAgentData?.mobile ?? /Android|iPhone|iPad|iPod|Mobile/i.test(navigator.userAgent)
  return !phone
}

export function useDevice() {
  const [controller, setController] = useState<DeviceController>(new MockController())
  const [info, setInfo] = useState<DeviceInfo | null>(null)
  const [isConnected, setIsConnected] = useState(false)
  const [webHIDSupported] = useState(canUseUsbKeyboard)
  const controllerRef = useRef(controller)
  controllerRef.current = controller

  const connect = useCallback(async (vid: number, pid: number, showAll: boolean) => {
    const next = new WebHIDController()
    const deviceInfo = await next.connect(vid, pid, showAll)
    setController(next)
    setInfo(deviceInfo)
    setIsConnected(true)
    return deviceInfo
  }, [])

  // Silent reconnect to an already-allowed keyboard; null if there is none.
  const reconnect = useCallback(async (vid: number, pid: number) => {
    const next = new WebHIDController()
    const deviceInfo = await next.reconnect(vid, pid)
    if (!deviceInfo) return null
    setController(next)
    setInfo(deviceInfo)
    setIsConnected(true)
    return deviceInfo
  }, [])

  const disconnect = useCallback(async () => {
    try {
      await controllerRef.current.disconnect()
    } finally {
      setController(new MockController())
      setInfo(null)
      setIsConnected(false)
    }
  }, [])

  const switchToMock = useCallback(() => {
    setController(new MockController())
    setInfo(null)
    setIsConnected(false)
  }, [])

  return { controller, info, isConnected, webHIDSupported, connect, reconnect, disconnect, switchToMock }
}

// =====================================================================
// useSettings — load + persist Settings
// =====================================================================
export function useSettings() {
  const [settings, setSettingsState] = useState<Settings>(() => settingsStore.load())

  const setSettings = useCallback((updater: Settings | ((prev: Settings) => Settings)) => {
    setSettingsState(prev => {
      const next = typeof updater === 'function' ? updater(prev) : updater
      settingsStore.save(next)
      return next
    })
  }, [])

  const reset = useCallback(() => {
    settingsStore.reset()
    setSettingsState(defaultSettings())
  }, [])

  return { settings, setSettings, reset }
}

// =====================================================================
// useProfiles — load + persist Profile[]
// =====================================================================
export function useProfiles() {
  const [profiles, setProfiles] = useState<Profile[]>(() => profileStore.load())

  const refresh = useCallback(() => setProfiles(profileStore.load()), [])

  const addProfile = useCallback((profile: Profile) => {
    setProfiles(profileStore.add(profile))
  }, [])

  const removeProfile = useCallback((name: string) => {
    setProfiles(profileStore.remove(name))
  }, [])

  // Merge by name; anything malformed in the file is dropped, not trusted.
  const importProfiles = useCallback((data: unknown) => {
    const incoming = cleanProfiles(data)
    if (incoming.length === 0) throw new Error('No profiles found in this file.')
    const byName = new Map(profileStore.load().map(p => [p.name, p]))
    incoming.forEach(p => byName.set(p.name, p))
    const merged = [...byName.values()]
    profileStore.save(merged)
    setProfiles(merged)
    return incoming.length
  }, [])

  return { profiles, addProfile, removeProfile, importProfiles, refresh }
}

// =====================================================================
// useLightingState — owns the live LightingState, applies on demand
// =====================================================================
export function useLightingState(controller: DeviceController, settings: Settings, family: ProtocolFamilyResolved) {
  const [lighting, setLightingState] = useState<LightingState>(DEFAULT_LIGHTING)

  const setLighting = useCallback((updater: LightingState | ((prev: LightingState) => LightingState)) => {
    setLightingState(prev => (typeof updater === 'function' ? updater(prev) : updater))
  }, [])

  const apply = useCallback((override?: LightingState) => exclusive(async () => {
    const l = override ?? lighting
    if (family === 'hfd') {
      const pktSize = controller.info?.packetSize ?? HFD_DEFAULT_PACKET_SIZE
      const packets = buildApplyPackets(l, family, undefined, pktSize)
      for (const pkt of packets) {
        await sendPacket(controller, settings.reportIdMode, pkt, family)
      }
      return
    }
    // Read-modify-write like the vendor app: keep the firmware-owned bytes and
    // keyboard options (Win lock, WASD swap, polling rate) the device reports.
    const base = await readLightingBlock(controller, settings.reportIdMode, family)
    const packets = buildApplyPackets(l, family, base ?? undefined)
    for (let i = 0; i < packets.length; i++) {
      if (i > 0) await delay(PACKET_GAP_MS)
      await sendPacket(controller, settings.reportIdMode, packets[i], family)
    }
  }), [controller, lighting, settings.reportIdMode, family])

  // Send pre-built raw packets (used by the per-key KeyboardView, which
  // builds its own BEGIN + CMD_WRITE_CONFIG color chunks + END sequence).
  // Same transport + pacing as apply() so the firmware gets the same cadence.
  const sendRaw = useCallback(async (packets: Uint8Array[]) => {
    for (let i = 0; i < packets.length; i++) {
      if (i > 0) await delay(PACKET_GAP_MS)
      await sendPacket(controller, settings.reportIdMode, packets[i], family)
    }
  }, [controller, settings.reportIdMode, family])
  const sendPackets = useCallback((packets: Uint8Array[]) => exclusive(() => sendRaw(packets)), [sendRaw])

  // Per-key: color chunks first, then Custom mode on top of the device's block.
  const applyPerKey = useCallback((colorPackets: Uint8Array[]) => exclusive(async () => {
    if (family === 'hfd') {
      await sendRaw(colorPackets)
      return
    }
    const base = await readLightingBlock(controller, settings.reportIdMode, family)
    await sendRaw([...colorPackets, ...buildCustomModePacket(lighting, base ?? undefined)])
  }), [controller, settings.reportIdMode, family, lighting, sendRaw])

  return { lighting, setLighting, apply, sendPackets, applyPerKey }
}

// =====================================================================
// useStatus — last feedback message
// =====================================================================
export function useStatus() {
  const [status, setStatus] = useState<StatusMessage>({
    message: '',
    type: '',
  })

  const update = useCallback((message: string, type: StatusMessage['type'] = '') => {
    setStatus({ message, type })
  }, [])

  const ok = useCallback((m: string) => update(m, 'success'), [update])
  const err = useCallback((m: string) => update(m, 'error'), [update])
  const info = useCallback((m: string) => update(m, 'info'), [update])

  return { status, setStatus: update, ok, err, info }
}

// =====================================================================
// useActiveTab — selected tab id
// =====================================================================
// Kept in the URL hash (#perkey, #keys …) so a refresh or a shared link opens the same page.
const TABS: readonly TabId[] = ['lighting', 'perkey', 'keys', 'he', 'profiles', 'capture', 'settings']
const tabFromHash = (fallback: TabId): TabId => {
  const h = location.hash.slice(1) as TabId
  return TABS.includes(h) ? h : fallback
}
export function useActiveTab(initial: TabId = 'lighting') {
  const [tab, setTabState] = useState<TabId>(() => tabFromHash(initial))
  useEffect(() => {
    const onHash = () => setTabState(tabFromHash(initial))
    window.addEventListener('hashchange', onHash)
    return () => window.removeEventListener('hashchange', onHash)
  }, [initial])
  const setTab = useCallback((t: TabId) => {
    setTabState(t)
    history.replaceState(null, '', t === initial ? location.pathname + location.search : '#' + t)
  }, [initial])
  return [tab, setTab] as const
}

// =====================================================================
// HFD (AK820 MAX ULTRA HE) TRANSACTION & HIGH-LEVEL PROTOCOL HELPERS
// =====================================================================

export interface HfdTransactionOptions {
  cmd: number
  packets: Uint8Array[]
  expectedLength?: number
  maxRetries?: number
  timeoutMs?: number
  frameVersion?: number
  checkAddr?: boolean
  noReply?: boolean
  customHeaderReply?: boolean
  rawReply?: boolean
}

export interface HfdTransactionResult {
  payload: Uint8Array
  replies: Uint8Array[]
}

function getHfdPacketSize(controller: DeviceController): number {
  return controller.info?.packetSize ?? HFD_DEFAULT_PACKET_SIZE
}

function waitForHfdPacketReply(
  controller: DeviceController,
  pkt: Uint8Array,
  opts: {
    timeoutMs: number
    checkAddr: boolean
    customHeaderReply: boolean
  },
): Promise<Uint8Array | null> {
  const expectedCmd = pkt[1]
  const expectedAddr = pkt[3] | (pkt[4] << 8)
  const expectedPktIndex = pkt[2]

  return new Promise((resolve, reject) => {
    let settled = false
    let timer: ReturnType<typeof setTimeout> | undefined

    const finish = (val: Uint8Array | null) => {
      if (settled) return
      settled = true
      if (timer !== undefined) clearTimeout(timer)
      off()
      resolve(val)
    }

    const off = controller.onPacket(e => {
      if (e.dir !== 'in' || e.data.length < 3) return
      if (e.data[0] !== HFD_MAGIC_IN || e.data[1] !== expectedCmd) return

      if (opts.customHeaderReply) {
        if (e.data[2] !== expectedPktIndex) return
        finish(new Uint8Array(e.data))
        return
      }

      if (e.data.length < 8) return
      if (opts.checkAddr) {
        const replyAddr = e.data[3] | (e.data[4] << 8)
        if (replyAddr !== expectedAddr) return
      }
      finish(new Uint8Array(e.data))
    })

    timer = setTimeout(() => finish(null), opts.timeoutMs)

    controller.sendOutputReport(0, pkt).catch(err => {
      if (settled) return
      settled = true
      if (timer !== undefined) clearTimeout(timer)
      off()
      reject(err)
    })
  })
}

async function _runHfdTransaction(
  controller: DeviceController,
  opts: HfdTransactionOptions,
): Promise<HfdTransactionResult | null> {
  const {
    cmd,
    packets,
    expectedLength = 0,
    maxRetries = 3,
    frameVersion = 0,
    checkAddr = true,
    noReply = false,
    customHeaderReply = false,
    rawReply = false,
  } = opts

  if (controller.isMock) {
    for (const pkt of packets) {
      await controller.sendOutputReport(0, pkt)
    }
    return null
  }

  if (noReply) {
    for (const pkt of packets) {
      await controller.sendOutputReport(0, pkt)
    }
    if (cmd === HFD_CMD.SET_FACTORY_RESET) {
      await delay(100)
    }
    return { payload: new Uint8Array(0), replies: [] }
  }

  const timeoutMs =
    opts.timeoutMs ?? (frameVersion === 1 || expectedLength >= 512 ? 2000 : 500)

  const replies: Uint8Array[] = []
  const assembled = expectedLength > 0 ? new Uint8Array(expectedLength) : null
  let assembledOffset = 0

  for (const pkt of packets) {
    let reply: Uint8Array | null = null
    for (let attempt = 0; attempt < maxRetries; attempt++) {
      reply = await waitForHfdPacketReply(controller, pkt, {
        timeoutMs,
        checkAddr,
        customHeaderReply,
      })
      if (reply) break
    }
    if (!reply) return null
    replies.push(reply)

    if (assembled && !customHeaderReply && !rawReply && reply.length > 8) {
      const requestedLen = pkt[2] || (reply.length - 8)
      const take = Math.min(requestedLen, reply.length - 8, assembled.length - assembledOffset)
      if (take > 0) {
        assembled.set(reply.subarray(8, 8 + take), assembledOffset)
        assembledOffset += take
      }
    }
  }

  if (assembled) {
    return { payload: assembled, replies }
  }
  if (rawReply || customHeaderReply) {
    return { payload: replies[0] ?? new Uint8Array(0), replies }
  }
  const combinedLen = replies.reduce((sum, r) => sum + Math.max(0, r.length - 8), 0)
  const payload = new Uint8Array(combinedLen)
  let pos = 0
  for (const r of replies) {
    if (r.length <= 8) continue
    payload.set(r.subarray(8), pos)
    pos += r.length - 8
  }
  return { payload, replies }
}

export function sendHfdTransaction(
  controller: DeviceController,
  opts: HfdTransactionOptions,
): Promise<HfdTransactionResult | null> {
  return exclusive(() => _runHfdTransaction(controller, opts))
}

async function writeHfdChecked(
  controller: DeviceController,
  opts: HfdTransactionOptions,
): Promise<void> {
  const res = await _runHfdTransaction(controller, opts)
  if (!controller.isMock && !res) {
    const hexCmd = opts.cmd.toString(16).toUpperCase().padStart(2, '0')
    throw new Error(`Keyboard did not acknowledge HFD command 0x${hexCmd}.`)
  }
}

export function readHfdDeviceInfo(controller: DeviceController): Promise<HfdDeviceInfo | null> {
  return exclusive(async () => {
    const pktSize = getHfdPacketSize(controller)
    const res = await _runHfdTransaction(controller, {
      cmd: HFD_CMD.GET_DEVICE_INFO,
      packets: buildHfdGetDeviceInfoPackets(pktSize),
      expectedLength: 48,
      checkAddr: true,
    })
    return res ? parseHfdDeviceInfo(res.payload) : null
  })
}

export function readHfdGameMode(
  controller: DeviceController,
  frameVersion = 0,
): Promise<HfdGameMode | null> {
  return exclusive(async () => {
    const pktSize = getHfdPacketSize(controller)
    const res = await _runHfdTransaction(controller, {
      cmd: HFD_CMD.GET_GAME_MODE,
      packets: buildHfdGetGameModePackets(pktSize),
      expectedLength: 56,
      frameVersion,
    })
    return res ? parseHfdGameMode(res.payload) : null
  })
}

export function writeHfdGameMode(
  controller: DeviceController,
  gm: HfdGameMode,
  frameVersion = 0,
): Promise<void> {
  return exclusive(() =>
    writeHfdChecked(controller, {
      cmd: HFD_CMD.SET_GAME_MODE,
      packets: buildHfdSetGameModePackets(gm, getHfdPacketSize(controller)),
      frameVersion,
    }),
  )
}

export function readHfdLedEffect(
  controller: DeviceController,
  frameVersion = 0,
): Promise<HfdLedEffect | null> {
  return exclusive(async () => {
    const pktSize = getHfdPacketSize(controller)
    const res = await _runHfdTransaction(controller, {
      cmd: HFD_CMD.GET_LED_EFFECT,
      packets: buildHfdGetLedEffectPackets(pktSize),
      expectedLength: 16,
      frameVersion,
    })
    return res ? parseHfdLedEffect(res.payload) : null
  })
}

export function writeHfdLedEffect(
  controller: DeviceController,
  effect: HfdLedEffect,
  frameVersion = 0,
): Promise<void> {
  return exclusive(() =>
    writeHfdChecked(controller, {
      cmd: HFD_CMD.SET_LED_EFFECT,
      packets: buildHfdSetLedEffectPackets(effect, getHfdPacketSize(controller)),
      frameVersion,
    }),
  )
}

export function readHfdCustomLeds(
  controller: DeviceController,
  frameVersion = 0,
): Promise<HfdCustomLed[] | null> {
  return exclusive(async () => {
    const pktSize = getHfdPacketSize(controller)
    const res = await _runHfdTransaction(controller, {
      cmd: HFD_CMD.GET_CUSTOM_LED_DATA,
      packets: buildHfdGetCustomLedPackets(pktSize),
      expectedLength: 512,
      frameVersion,
    })
    return res ? parseHfdCustomLedData(res.payload) : null
  })
}

export function writeHfdCustomLeds(
  controller: DeviceController,
  leds: readonly HfdCustomLed[],
  frameVersion = 0,
): Promise<void> {
  return exclusive(() =>
    writeHfdChecked(controller, {
      cmd: HFD_CMD.SET_CUSTOM_LED_DATA,
      packets: buildHfdSetCustomLedPackets(leds, getHfdPacketSize(controller)),
      expectedLength: 512,
      frameVersion,
    }),
  )
}

export function readHfdLiveRgb(
  controller: DeviceController,
  opts: {
    connectType?: 'usb' | '2.4g'
    lightingVersion?: number
    keyIds?: readonly number[]
    frameVersion?: number
  } = {},
): Promise<{ leds: HfdCustomLed[]; batteryLevel?: number } | null> {
  return exclusive(async () => {
    const pktSize = getHfdPacketSize(controller)
    const connectType = opts.connectType ?? controller.info?.connectType ?? 'usb'
    const keyIds = opts.keyIds ?? AK820MAX_KEY_LAYOUT.map(k => k.value)

    if (connectType === '2.4g') {
      if (opts.lightingVersion === 1 && pktSize === 64) {
        const res = await _runHfdTransaction(controller, {
          cmd: HFD_CMD.GET_ALL_LIGHTS_RGB_24G_64_BYTE,
          packets: buildHfd24gLiveRgb64Packets(keyIds),
          rawReply: true,
          frameVersion: opts.frameVersion ?? 0,
        })
        return res ? unpackHfd24gLiveRgb64(res.replies, keyIds) : null
      }
      const res = await _runHfdTransaction(controller, {
        cmd: HFD_CMD.GET_ALL_LIGHTS_RGB_24G,
        packets: buildHfd24gLiveRgb32Packets(keyIds.length),
        customHeaderReply: true,
        checkAddr: false,
        frameVersion: opts.frameVersion ?? 0,
      })
      return res ? unpackHfd24gLiveRgb32(res.replies, keyIds) : null
    }

    const res = await _runHfdTransaction(controller, {
      cmd: HFD_CMD.GET_ALL_LIGHTS_RGB,
      packets: buildHfdUsbLiveRgbPackets(pktSize),
      expectedLength: 512,
      frameVersion: opts.frameVersion ?? 0,
    })
    return res ? { leds: parseHfdCustomLedData(res.payload) } : null
  })
}

export function readHfdKeymap(
  controller: DeviceController,
  frameVersion = 0,
): Promise<Record<number, HfdKeyBinding> | null> {
  return exclusive(async () => {
    const pktSize = getHfdPacketSize(controller)
    const res = await _runHfdTransaction(controller, {
      cmd: HFD_CMD.GET_KEY,
      packets: buildHfdGetKeymapPackets(false, pktSize),
      expectedLength: 512,
      frameVersion,
    })
    return res ? decodeHfdKeymap(res.payload) : null
  })
}

export function writeHfdKeymap(
  controller: DeviceController,
  keymap: Record<number, HfdKeyBinding>,
  frameVersion = 0,
): Promise<void> {
  return exclusive(() =>
    writeHfdChecked(controller, {
      cmd: HFD_CMD.SET_KEY,
      packets: buildHfdSetKeymapPackets(keymap, false, getHfdPacketSize(controller)),
      expectedLength: 512,
      frameVersion,
    }),
  )
}

export function readHfdFnKeymap(
  controller: DeviceController,
  frameVersion = 0,
): Promise<Record<number, HfdKeyBinding> | null> {
  return exclusive(async () => {
    const pktSize = getHfdPacketSize(controller)
    const res = await _runHfdTransaction(controller, {
      cmd: HFD_CMD.GET_FN_KEY,
      packets: buildHfdGetKeymapPackets(true, pktSize),
      expectedLength: 512,
      frameVersion,
    })
    return res ? decodeHfdKeymap(res.payload) : null
  })
}

export function writeHfdFnKeymap(
  controller: DeviceController,
  fnKeymap: Record<number, HfdKeyBinding>,
  frameVersion = 0,
): Promise<void> {
  return exclusive(() =>
    writeHfdChecked(controller, {
      cmd: HFD_CMD.SET_FN_KEY,
      packets: buildHfdSetKeymapPackets(fnKeymap, true, getHfdPacketSize(controller)),
      expectedLength: 512,
      frameVersion,
    }),
  )
}

export function readHfdDefaultFnMatrix(
  controller: DeviceController,
  frameVersion = 0,
): Promise<Record<number, HfdKeyBinding> | null> {
  return exclusive(async () => {
    const pktSize = getHfdPacketSize(controller)
    const res = await _runHfdTransaction(controller, {
      cmd: HFD_CMD.GET_DEFAULT_FN_KEY_MATRIX,
      packets: buildHfdGetDefaultFnMatrixPackets(pktSize),
      expectedLength: 512,
      maxRetries: 1,
      frameVersion,
    })
    return res ? decodeHfdKeymap(res.payload) : null
  })
}

export function readHfdMagneticRT(
  controller: DeviceController,
  rtPrecision = 0,
  frameVersion = 0,
): Promise<HfdMagneticAxisRT[] | null> {
  return exclusive(async () => {
    const pktSize = getHfdPacketSize(controller)
    const res = await _runHfdTransaction(controller, {
      cmd: HFD_CMD.GET_MAGNETIC_AXIS_RT,
      packets: buildHfdGetMagneticRTPackets(pktSize),
      expectedLength: 1024,
      frameVersion,
    })
    return res ? parseHfdMagneticRT(res.payload, rtPrecision) : null
  })
}

export function writeHfdMagneticRT(
  controller: DeviceController,
  entries: readonly HfdMagneticAxisRT[],
  rtPrecision = 0,
  frameVersion = 0,
): Promise<void> {
  return exclusive(() =>
    writeHfdChecked(controller, {
      cmd: HFD_CMD.SET_MAGNETIC_AXIS_RT,
      packets: buildHfdSetMagneticRTPackets(entries, rtPrecision, getHfdPacketSize(controller)),
      expectedLength: 1024,
      frameVersion,
    }),
  )
}

export function readHfdDks(
  controller: DeviceController,
  frameVersion = 0,
): Promise<HfdDksEntry[] | null> {
  return exclusive(async () => {
    const pktSize = getHfdPacketSize(controller)
    const res = await _runHfdTransaction(controller, {
      cmd: HFD_CMD.GET_MAGNETIC_AXIS_DKS_DATA,
      packets: buildHfdGetDksPackets(pktSize),
      expectedLength: 1024,
      frameVersion,
    })
    return res ? parseHfdDks(res.payload) : null
  })
}

export function writeHfdDks(
  controller: DeviceController,
  entries: readonly HfdDksEntry[],
  frameVersion = 0,
): Promise<void> {
  return exclusive(() =>
    writeHfdChecked(controller, {
      cmd: HFD_CMD.SET_MAGNETIC_AXIS_DKS_DATA,
      packets: buildHfdSetDksPackets(entries, getHfdPacketSize(controller)),
      expectedLength: 1024,
      frameVersion,
    }),
  )
}

export function readHfdMacros(
  controller: DeviceController,
  frameVersion = 0,
): Promise<HfdMacro[] | null> {
  return exclusive(async () => {
    const pktSize = getHfdPacketSize(controller)
    const dirRes = await _runHfdTransaction(controller, {
      cmd: HFD_CMD.GET_MACRO,
      packets: buildHfdGetMacroDirPackets(pktSize),
      expectedLength: 400,
      frameVersion,
    })
    if (!dirRes) return null

    const offsets = parseHfdMacroDirectory(dirRes.payload)
    const macros: HfdMacro[] = []
    const chunkCap = Math.max(8, pktSize - 8)

    for (let id = 0; id < offsets.length; id++) {
      const addr = offsets[id]
      if (addr < 400 || addr >= 0x10000) continue
      const firstRes = await _runHfdTransaction(controller, {
        cmd: HFD_CMD.GET_MACRO,
        packets: buildHfdGetMacroReadPackets(addr, chunkCap, pktSize),
        expectedLength: chunkCap,
        frameVersion,
      })
      if (!firstRes) return null
      const eventWordCount = firstRes.payload[0] | (firstRes.payload[1] << 8)
      if (eventWordCount === 0 || eventWordCount === 0xffff || eventWordCount > 8192) continue
      const actionCount = Math.floor(eventWordCount / 2)
      const needed = 4 + actionCount * 4
      let blob = firstRes.payload
      if (needed > firstRes.payload.length) {
        const restLen = needed - firstRes.payload.length
        const restRes = await _runHfdTransaction(controller, {
          cmd: HFD_CMD.GET_MACRO,
          packets: buildHfdGetMacroReadPackets(addr + firstRes.payload.length, restLen, pktSize),
          expectedLength: restLen,
          frameVersion,
        })
        if (!restRes) return null
        blob = new Uint8Array(needed)
        blob.set(firstRes.payload)
        blob.set(restRes.payload, firstRes.payload.length)
      } else {
        blob = firstRes.payload.subarray(0, needed)
      }
      const parsed = parseHfdMacroBlob(id, blob)
      if (parsed) macros.push(parsed)
    }

    return macros
  })
}

export function writeHfdMacros(
  controller: DeviceController,
  macros: readonly HfdMacro[],
  macroSpaceSize = 512,
  frameVersion = 0,
): Promise<void> {
  return exclusive(async () => {
    const pktSize = getHfdPacketSize(controller)
    const usage = calculateHfdMacroUsageBytes(macros)
    if (macroSpaceSize > 0 && usage > macroSpaceSize) {
      throw new Error(`Macros exceed device macro storage (${usage} / ${macroSpaceSize} bytes).`)
    }
    const { directoryPackets, blobPackets } = buildHfdSetMacroPackets(macros, pktSize)
    await writeHfdChecked(controller, {
      cmd: HFD_CMD.SET_MACRO,
      packets: directoryPackets,
      frameVersion,
    })
    if (blobPackets.length > 0) {
      await writeHfdChecked(controller, {
        cmd: HFD_CMD.SET_MACRO,
        packets: blobPackets,
        frameVersion,
      })
    }
  })
}

export function setHfdProfile(
  controller: DeviceController,
  profileIndex0Based: number,
  isMouse = false,
  frameVersion = 0,
): Promise<void> {
  return exclusive(async () => {
    const pktSize = getHfdPacketSize(controller)
    const pkt = buildHfdSetProfilePacket(profileIndex0Based, pktSize, isMouse)
    const res = await _runHfdTransaction(controller, {
      cmd: HFD_CMD.SET_PROFILE,
      packets: [pkt],
      checkAddr: false,
      rawReply: true,
      frameVersion,
    })
    if (controller.isMock) return
    if (!res || !verifyHfdSetProfileReply(res.payload, profileIndex0Based, isMouse)) {
      throw new Error(`Keyboard did not confirm profile slot ${profileIndex0Based + 1}.`)
    }
  })
}

export function sendHfdFactoryReset(
  controller: DeviceController,
  subcmd: number,
): Promise<void> {
  return exclusive(async () => {
    const pkt = buildHfdFactoryResetPacket(subcmd, getHfdPacketSize(controller))
    await _runHfdTransaction(controller, {
      cmd: HFD_CMD.SET_FACTORY_RESET,
      packets: [pkt],
      noReply: true,
    })
  })
}

export function startHfdCalibration(
  controller: DeviceController,
  frameVersion = 0,
): Promise<void> {
  return exclusive(() => {
    const pktSize = getHfdPacketSize(controller)
    const isV2 = frameVersion === 1
    return writeHfdChecked(controller, {
      cmd: isV2 ? HFD_CMD.SET_CALIBRATION_ON_V2 : HFD_CMD.SET_CALIBRATION_ON,
      packets: [isV2 ? buildHfdCalibrationStartV2Packet(pktSize) : buildHfdCalibrationStartV1Packet(pktSize)],
      checkAddr: false,
      rawReply: true,
      frameVersion,
    })
  })
}

export function stopHfdCalibration(
  controller: DeviceController,
  frameVersion = 0,
): Promise<void> {
  return exclusive(async () => {
    const pktSize = getHfdPacketSize(controller)
    const isV2 = frameVersion === 1
    await _runHfdTransaction(controller, {
      cmd: isV2 ? HFD_CMD.SET_CALIBRATION_OFF_V2 : HFD_CMD.SET_CALIBRATION_OFF,
      packets: [isV2 ? buildHfdCalibrationStopV2Packet(pktSize) : buildHfdCalibrationStopV1Packet(pktSize)],
      noReply: true,
      frameVersion,
    })
  })
}

export function pollHfdCalibrationV2(
  controller: DeviceController,
  keySlots: readonly number[],
  rtPrecision = 0,
): Promise<HfdTravelSample[]> {
  return exclusive(async () => {
    const pktSize = getHfdPacketSize(controller)
    const samples: HfdTravelSample[] = []
    for (let i = 0; i < keySlots.length; i += 7) {
      const batchSlots = keySlots.slice(i, i + 7)
      const batchIdx = Math.floor(i / 7)
      const { packets } = buildHfdCalibrationPollV2Batch(batchSlots, batchIdx, pktSize)
      const res = await _runHfdTransaction(controller, {
        cmd: HFD_CMD.GET_MAGNETIC_AXIS_STATUS,
        packets,
        expectedLength: 56,
        checkAddr: true,
        frameVersion: 1,
      })
      if (res) {
        samples.push(...parseHfdCalibrationPollV2Reply(batchSlots, res.payload, rtPrecision))
      }
    }
    return samples
  })
}

export function startHfdSimulation(
  controller: DeviceController,
  frameVersion = 0,
): Promise<void> {
  return exclusive(() =>
    writeHfdChecked(controller, {
      cmd: HFD_CMD.SET_SIMULATION_TEST_ON,
      packets: [buildHfdSimulationStartPacket(getHfdPacketSize(controller))],
      checkAddr: false,
      rawReply: true,
      frameVersion,
    }),
  )
}

export function stopHfdSimulation(
  controller: DeviceController,
  frameVersion = 0,
): Promise<void> {
  return exclusive(async () => {
    await _runHfdTransaction(controller, {
      cmd: HFD_CMD.SET_SIMULATION_TEST_OFF,
      packets: [buildHfdSimulationStopPacket(getHfdPacketSize(controller))],
      noReply: true,
      frameVersion,
    })
  })
}

export interface HfdAsyncHandlers {
  on24gDisconnect?: () => void
  onFactoryReset?: () => void
  on24gSleep?: () => void
  on24gWake?: () => void
  onDeviceNotify?: (notifyType: number, value: number) => void
  onTravelSample?: (sample: HfdTravelSample) => void
}

export function subscribeHfdAsyncEvents(
  controller: DeviceController,
  handlers: HfdAsyncHandlers,
): () => void {
  return controller.onPacket(e => {
    if (e.dir !== 'in') return
    const ev = parseHfdAsyncEvent(e.data)
    if (!ev) return
    switch (ev.type) {
      case '24g-disconnect':
        handlers.on24gDisconnect?.()
        break
      case 'factory-reset':
        handlers.onFactoryReset?.()
        break
      case '24g-sleep':
        handlers.on24gSleep?.()
        break
      case '24g-wake':
        handlers.on24gWake?.()
        break
      case 'device-notify':
        handlers.onDeviceNotify?.(ev.notifyType, ev.value)
        break
      case 'travel-report':
        handlers.onTravelSample?.(ev.sample)
        break
    }
  })
}

// =====================================================================
// useHfdState — complete AK820 MAX ULTRA HE state + demo simulation
// =====================================================================

const ALL_MAX_SLOTS = AK820MAX_KEY_LAYOUT.map(k => k.value)

function initialDemoProfile(): HeProfile {
  const active = heProfileStore.getActiveName()
  const stored = active ? heProfileStore.get(active) : undefined
  return stored ?? createDefaultHeProfile('default')
}

export function useHfdState(
  controller: DeviceController,
  isConnected: boolean,
  family: ProtocolFamilyResolved,
) {
  const [deviceInfo, setDeviceInfo] = useState<HfdDeviceInfo | null>(() =>
    controller.isMock ? defaultHfdDeviceInfo() : null,
  )
  const [profile, setProfile] = useState<HeProfile>(initialDemoProfile)
  const [batteryLevel, setBatteryLevel] = useState<number | null>(() =>
    controller.isMock ? 88 : null,
  )
  const [chargeStatus, setChargeStatus] = useState<number>(0)
  const [is24gSleeping, setIs24gSleeping] = useState(false)
  const [is24gDisconnected, setIs24gDisconnected] = useState(false)
  const [calibration, setCalibration] = useState<HfdCalibrationState>({
    active: false,
    version: 1,
    simulating: false,
    keys: {},
  })
  const [travelSamples, setTravelSamples] = useState<Record<number, HfdTravelSample>>({})
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)

  const controllerRef = useRef(controller)
  controllerRef.current = controller
  const deviceInfoRef = useRef(deviceInfo)
  deviceInfoRef.current = deviceInfo
  const v2PollTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null)
  const v2PollGenRef = useRef(0)
  const refreshGenRef = useRef(0)

  const clearV2Poll = useCallback(() => {
    v2PollGenRef.current += 1
    if (v2PollTimerRef.current !== null) {
      clearTimeout(v2PollTimerRef.current)
      v2PollTimerRef.current = null
    }
  }, [])

  useEffect(() => clearV2Poll, [clearV2Poll])

  const frameVer = deviceInfo?.frameVersion ?? 0
  const rtPrecision = deviceInfo?.rtPrecision ?? 0

  const refreshAll = useCallback(async () => {
    if (family !== 'hfd') return null
    if (controller.isMock || !isConnected) {
      refreshGenRef.current += 1
      const defInfo = defaultHfdDeviceInfo()
      setDeviceInfo(defInfo)
      setBatteryLevel(defInfo.batteryLevel)
      setChargeStatus(defInfo.chargeStatus)
      setIs24gSleeping(false)
      setIs24gDisconnected(false)
      return null
    }

    const gen = ++refreshGenRef.current
    const activeController = controller
    const isStale = () => refreshGenRef.current !== gen || controllerRef.current !== activeController

    setBusy(true)
    setError(null)
    try {
      const di = await readHfdDeviceInfo(activeController)
      if (isStale()) return null
      if (!di) throw new Error('Timed out reading AK820 MAX HE device info.')
      setDeviceInfo(di)
      const is24g = (activeController.info?.connectType ?? getConnectType(di.vid, di.pid)) === '2.4g'
      setBatteryLevel(is24g ? di.batteryLevel : null)
      setChargeStatus(is24g ? di.chargeStatus : 0)
      setIs24gSleeping(false)
      setIs24gDisconnected(false)

      const fv = di.frameVersion
      const [gm, led, customLeds, keymap, fnKeymap, rt, dks, macros] = await Promise.all([
        readHfdGameMode(activeController, fv),
        readHfdLedEffect(activeController, fv),
        readHfdCustomLeds(activeController, fv),
        readHfdKeymap(activeController, fv),
        readHfdFnKeymap(activeController, fv),
        readHfdMagneticRT(activeController, di.rtPrecision, fv),
        readHfdDks(activeController, fv),
        readHfdMacros(activeController, fv),
      ])
      if (isStale()) return null

      const next: HeProfile = {
        name: `Onboard ${di.currentProfile + 1}`,
        deviceId: `${di.vid}:${di.pid}:AK820MAX`,
        deviceInfo: di,
        gameMode: gm ?? defaultHfdGameMode(),
        lighting: led ?? defaultHfdLedEffect(),
        customLeds: customLeds ?? defaultHfdCustomLeds(),
        keymap: keymap ?? {},
        fnKeymap: fnKeymap ?? {},
        magneticAxisRT: rt ?? defaultHfdMagneticRT(),
        rtModeName: 'custom',
        dks: dks ?? [],
        macros: macros ?? [],
      }
      setProfile(next)
      return next
    } catch (e) {
      if (!isStale()) setError(friendlyError(e))
      return null
    } finally {
      if (!isStale()) setBusy(false)
    }
  }, [controller, family, isConnected])

  // Subscribe to async 2.4G sleep/wake/disconnect, factory reset, and V1 travel reports.
  useEffect(() => {
    if (family !== 'hfd' || controller.isMock || !isConnected) return
    return subscribeHfdAsyncEvents(controller, {
      on24gDisconnect: () => setIs24gDisconnected(true),
      on24gSleep: () => setIs24gSleeping(true),
      on24gWake: () => {
        setIs24gSleeping(false)
        setIs24gDisconnected(false)
      },
      onFactoryReset: () => {
        void refreshAll()
      },
      onTravelSample: sample => {
        setTravelSamples(prev => ({ ...prev, [sample.slot]: sample }))
        setCalibration(prev =>
          prev.active ? { ...prev, keys: { ...prev.keys, [sample.slot]: sample } } : prev,
        )
      },
    })
  }, [controller, family, isConnected, refreshAll])

  // Auto-read device state on live HFD connection, reset to demo state on disconnect.
  useEffect(() => {
    if (family !== 'hfd') {
      refreshGenRef.current += 1
      clearV2Poll()
      return
    }
    if (isConnected && !controller.isMock) {
      void refreshAll()
    } else if (controller.isMock) {
      refreshGenRef.current += 1
      clearV2Poll()
      setDeviceInfo(defaultHfdDeviceInfo())
      setBatteryLevel(88)
      setChargeStatus(0)
      setIs24gSleeping(false)
      setIs24gDisconnected(false)
      setCalibration({ active: false, version: 1, simulating: false, keys: {} })
      setTravelSamples({})
      setBusy(false)
      setError(null)
    }
    return () => {
      refreshGenRef.current += 1
      clearV2Poll()
    }
  }, [clearV2Poll, controller.isMock, family, isConnected, refreshAll])

  const applyGameMode = useCallback(async (gm: HfdGameMode) => {
    setProfile(prev => ({ ...prev, gameMode: gm }))
    await writeHfdGameMode(controller, gm, frameVer)
  }, [controller, frameVer])

  const applyLedEffect = useCallback(async (lighting: HfdLedEffect) => {
    setProfile(prev => ({ ...prev, lighting }))
    await writeHfdLedEffect(controller, lighting, frameVer)
  }, [controller, frameVer])

  const applyCustomLeds = useCallback(async (customLeds: HfdCustomLed[]) => {
    setProfile(prev => ({ ...prev, customLeds }))
    await writeHfdCustomLeds(controller, customLeds, frameVer)
  }, [controller, frameVer])

  const applyKeymap = useCallback(async (keymap: Record<number, HfdKeyBinding>) => {
    setProfile(prev => ({ ...prev, keymap }))
    await writeHfdKeymap(controller, keymap, frameVer)
  }, [controller, frameVer])

  const applyFnKeymap = useCallback(async (fnKeymap: Record<number, HfdKeyBinding>) => {
    setProfile(prev => ({ ...prev, fnKeymap }))
    await writeHfdFnKeymap(controller, fnKeymap, frameVer)
  }, [controller, frameVer])

  const applyMagneticRT = useCallback(async (magneticAxisRT: HfdMagneticAxisRT[]) => {
    setProfile(prev => ({ ...prev, magneticAxisRT }))
    await writeHfdMagneticRT(controller, magneticAxisRT, rtPrecision, frameVer)
  }, [controller, frameVer, rtPrecision])

  const applyDks = useCallback(async (dks: HfdDksEntry[]) => {
    setProfile(prev => ({ ...prev, dks }))
    await writeHfdDks(controller, dks, frameVer)
  }, [controller, frameVer])

  const applyMacros = useCallback(async (macros: HfdMacro[]) => {
    setProfile(prev => ({ ...prev, macros }))
    await writeHfdMacros(controller, macros, deviceInfoRef.current?.macroSpaceSize ?? 512, frameVer)
  }, [controller, frameVer])

  const switchOnboardProfile = useCallback(async (slot0Based: number) => {
    await setHfdProfile(controller, slot0Based, false, frameVer)
    setDeviceInfo(prev => (prev ? { ...prev, currentProfile: slot0Based } : prev))
    if (!controller.isMock && isConnected) {
      await refreshAll()
    }
  }, [controller, frameVer, isConnected, refreshAll])

  const factoryReset = useCallback(async (subcmd: number) => {
    await sendHfdFactoryReset(controller, subcmd)
    if (controller.isMock || !isConnected) {
      if (subcmd === HFD_RESET_SUBCMD.CLEAR_CALIBRATION) {
        setCalibration(c => ({ ...c, keys: {} }))
        setTravelSamples({})
        return
      }
      setProfile(prev => {
        if (subcmd === HFD_RESET_SUBCMD.KEYS) return { ...prev, keymap: {}, fnKeymap: {} }
        if (subcmd === HFD_RESET_SUBCMD.LIGHTING) {
          return { ...prev, lighting: defaultHfdLedEffect(), customLeds: defaultHfdCustomLeds() }
        }
        if (subcmd === HFD_RESET_SUBCMD.MACRO) return { ...prev, macros: [] }
        return createDefaultHeProfile(prev.name)
      })
      return
    }
    await refreshAll()
  }, [controller, isConnected, refreshAll])

  const pollLiveRgbAndBattery = useCallback(async () => {
    if (controller.isMock || !isConnected) {
      const simBattery = batteryLevel ?? 88
      return { leds: profile.customLeds, batteryLevel: simBattery }
    }
    const res = await readHfdLiveRgb(controller, {
      connectType: controller.info?.connectType,
      lightingVersion: deviceInfoRef.current?.lightingVersion,
      keyIds: ALL_MAX_SLOTS,
      frameVersion: frameVer,
    })
    if (res?.batteryLevel !== undefined) setBatteryLevel(res.batteryLevel)
    return res
  }, [batteryLevel, controller, frameVer, isConnected, profile.customLeds])

  const startCalibration = useCallback(async () => {
    const version: 1 | 2 = frameVer === 1 ? 2 : 1
    clearV2Poll()
    await startHfdCalibration(controller, frameVer)
    setCalibration({ active: true, version, simulating: false, keys: {} })

    if (version === 2 && !controller.isMock && isConnected) {
      const pollGen = v2PollGenRef.current
      const pollController = controller
      const scheduleNext = () => {
        if (v2PollGenRef.current !== pollGen || controllerRef.current !== pollController) return
        v2PollTimerRef.current = setTimeout(() => {
          if (v2PollGenRef.current !== pollGen || controllerRef.current !== pollController) return
          void pollHfdCalibrationV2(pollController, ALL_MAX_SLOTS, rtPrecision)
            .then(batch => {
              if (v2PollGenRef.current !== pollGen || controllerRef.current !== pollController) return
              if (batch.length) {
                const mapUpdate: Record<number, HfdTravelSample> = {}
                for (const s of batch) mapUpdate[s.slot] = s
                setTravelSamples(prev => ({ ...prev, ...mapUpdate }))
                setCalibration(prev =>
                  prev.active ? { ...prev, keys: { ...prev.keys, ...mapUpdate } } : prev,
                )
              }
            })
            .catch(() => undefined)
            .finally(() => {
              scheduleNext()
            })
        }, 150)
      }
      scheduleNext()
    }
  }, [clearV2Poll, controller, frameVer, isConnected, rtPrecision])

  const stopCalibration = useCallback(async () => {
    clearV2Poll()
    await stopHfdCalibration(controller, frameVer)
    setCalibration(prev => ({ ...prev, active: false }))
  }, [clearV2Poll, controller, frameVer])

  const startSimulation = useCallback(async () => {
    await startHfdSimulation(controller, frameVer)
    setCalibration(prev => ({ ...prev, simulating: true }))
  }, [controller, frameVer])

  const stopSimulation = useCallback(async () => {
    await stopHfdSimulation(controller, frameVer)
    setCalibration(prev => ({ ...prev, simulating: false }))
  }, [controller, frameVer])

  const simulateKeyTravel = useCallback((slot: number, mm: number) => {
    const clampedMm = Math.max(0, Math.min(3.5, Math.round(mm * 100) / 100))
    const sample: HfdTravelSample = {
      slot,
      calibrationStatus: calibration.version === 2 ? 2 : 1,
      calibrated: true,
      currentValue: Math.round(1200 + clampedMm * 520),
      maxValue: 3020,
      minValue: 1200,
      keyStroke: clampedMm,
      maxStroke: 3.5,
      timestamp: Date.now(),
    }
    setTravelSamples(prev => ({ ...prev, [slot]: sample }))
    if (calibration.active) {
      setCalibration(prev => ({ ...prev, keys: { ...prev.keys, [slot]: sample } }))
    }
  }, [calibration.active, calibration.version])

  const loadHeProfile = useCallback(async (next: HeProfile, applyToDevice = false) => {
    setProfile(next)
    if (!applyToDevice) return
    await writeHfdGameMode(controller, next.gameMode, frameVer)
    await writeHfdLedEffect(controller, next.lighting, frameVer)
    await writeHfdCustomLeds(controller, next.customLeds, frameVer)
    await writeHfdKeymap(controller, next.keymap, frameVer)
    await writeHfdFnKeymap(controller, next.fnKeymap, frameVer)
    await writeHfdMagneticRT(controller, next.magneticAxisRT, rtPrecision, frameVer)
    await writeHfdDks(controller, next.dks, frameVer)
    await writeHfdMacros(controller, next.macros, deviceInfoRef.current?.macroSpaceSize ?? 512, frameVer)
  }, [controller, frameVer, rtPrecision])

  return {
    deviceInfo,
    profile,
    setProfile,
    batteryLevel,
    chargeStatus,
    is24gSleeping,
    is24gDisconnected,
    calibration,
    travelSamples,
    busy,
    error,
    refreshAll,
    applyGameMode,
    applyLedEffect,
    applyCustomLeds,
    applyKeymap,
    applyFnKeymap,
    applyMagneticRT,
    applyDks,
    applyMacros,
    switchOnboardProfile,
    factoryReset,
    pollLiveRgbAndBattery,
    startCalibration,
    stopCalibration,
    startSimulation,
    stopSimulation,
    simulateKeyTravel,
    loadHeProfile,
  }
}

