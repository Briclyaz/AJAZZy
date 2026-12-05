import type {
  HfdCustomLed,
  HfdDeviceInfo,
  HfdDksActionState,
  HfdDksEntry,
  HfdDksStageTuple,
  HfdGameMode,
  HfdKeyBinding,
  HfdKeyPageType,
  HfdLedEffect,
  HfdMacro,
  HfdMacroAction,
  HfdMagneticAxisRT,
  HfdTravelSample,
  HeProfile,
} from './types.ts'
import {
  AK820MAX_DEFAULT_DEVICE_INFO,
  AK820MAX_DEVICE_ID,
  AK820MAX_ROWS,
  type Ak820MaxRawKey,
} from './ak820maxLayout.ts'

// =====================================================================
// HFD ("default") Hall-Effect WebHID Protocol Codec
// Reference: docs/ak820max-he-protocol.md
// =====================================================================

export const HFD_VID = 0x0c45 // 3141
export const HFD_WIRED_PIDS = [0x8033, 0x8044, 0x8070, 0x809b, 0x80a0, 0x80b0, 0x80b1] as const
export const HFD_DONGLE_PIDS = [0xfefc, 0xfefd, 0xfefe] as const
export const HFD_ALL_PIDS = [...HFD_WIRED_PIDS, ...HFD_DONGLE_PIDS] as const

// Usage page preference order from ajazz.driveall.cn webHID selector (`ue()`).
// Note: 0xFF70 (MI_03 on 2.4G dongle) is explicitly NOT in this list.
export const HFD_USAGE_PAGES = [0xff68, 0xff80, 0xff60, 0xff00, 0xff01, 0xff1b] as const
export const HFD_IGNORED_DONGLE_USAGE_PAGE = 0xff70
export const HFD_BULK_SCREEN_USAGE_PAGE = 0xff67

export const HFD_MAGIC_OUT = 0xaa
export const HFD_MAGIC_IN = 0x55
export const HFD_ASYNC_WAKE_HEADER = [0xa6, 0xff, 0x01] as const

export const HFD_HEADER_SIZE = 8
export const HFD_DEFAULT_PACKET_SIZE = 32
export const HFD_USB_PACKET_SIZE = 64

export const HFD_DEVICE_INFO_SIZE = 48
export const HFD_GAME_MODE_SIZE = 56
export const HFD_LED_EFFECT_SIZE = 16
export const HFD_MATRIX_SLOTS = 128
export const HFD_KEYMAP_SIZE = HFD_MATRIX_SLOTS * 4 // 512
export const HFD_CUSTOM_LED_SIZE = HFD_MATRIX_SLOTS * 4 // 512
export const HFD_MAGNETIC_RT_SIZE = HFD_MATRIX_SLOTS * 8 // 1024
export const HFD_MAX_DKS = 64
export const HFD_DKS_SIZE = HFD_MAX_DKS * 16 // 1024
export const HFD_MAX_MACROS = 100
export const HFD_MACRO_DIR_SIZE = HFD_MAX_MACROS * 4 // 400
export const HFD_MAX_DEADZONE_MM = 0.5

export const HFD_LED_CUSTOM_MODE = 128
export const HFD_LED_HEARTBEAT_MODE = 254

export const HFD_CMD = {
  COMMUNICATION_START: 0x01,
  COMMUNICATION_END: 0x02,
  SET_FACTORY_RESET: 0x0f,
  GET_DEVICE_INFO: 0x10,
  GET_GAME_MODE: 0x11,
  GET_KEY: 0x12,
  GET_LED_EFFECT: 0x13,
  GET_CUSTOM_LED_DATA: 0x14,
  GET_MACRO: 0x15,
  GET_FN_KEY: 0x16,
  GET_MAGNETIC_AXIS_RT: 0x17,
  GET_MAGNETIC_AXIS_DKS_DATA: 0x18,
  GET_LIGHT_BOX: 0x1b,
  GET_DEFAULT_FN_KEY_MATRIX: 0x1c,
  GET_SIDE_LIGHT: 0x1d,
  GET_TRIGGER_KEY: 0x1e,
  GET_DEFAULT_KEY_MATRIX: 0x1f,
  SET_GAME_MODE: 0x21,
  SET_KEY: 0x22,
  SET_LED_EFFECT: 0x23,
  SET_CUSTOM_LED_DATA: 0x24,
  SET_MACRO: 0x25,
  SET_FN_KEY: 0x26,
  SET_MAGNETIC_AXIS_RT: 0x27,
  SET_MAGNETIC_AXIS_DKS_DATA: 0x28,
  SET_DOT_MATRIX_MODE: 0x2a,
  SET_LIGHT_BOX: 0x2b,
  SET_SIDE_LIGHT: 0x2d,
  SET_TRIGGER_KEY: 0x2e,
  GET_LED_DATA: 0x32,
  GET_ALL_LIGHTS_RGB: 0x33,
  SET_TEMPORARY_COMMAND_DATA: 0x34,
  SET_MUSIC_DATA: 0x35,
  CLEAR_LED_DATA: 0x36,
  GET_ALL_LIGHTS_RGB_24G: 0x37,
  GET_ALL_LIGHTS_RGB_24G_64_BYTE: 0x3b,
  SET_MUSIC_DATA_24G_64_BYTE: 0x3c,
  GET_DOT_MATRIX_CONFIG: 0x3d,
  SET_CALIBRATION_ON: 0x64,
  SET_CALIBRATION_OFF: 0x65,
  SET_SIMULATION_TEST_ON: 0x66,
  SET_SIMULATION_TEST_OFF: 0x67,
  GET_MAGNETIC_AXIS_STATUS: 0x68,
  SET_CALIBRATION_ON_V2: 0x69,
  SET_CALIBRATION_OFF_V2: 0x6a,
  SET_PROFILE: 0x90,
  GET_DEVICE_NOTIFY: 0xfa,
  GET_MAGNETIC_AXIS_CALIBRATION_DATA: 0xfb,
  GET_24G_DISCONNECT_NOTIFY: 0xfc,
} as const

export const HFD_RESET_SUBCMD = {
  KEYS: 1,
  LIGHTING: 2,
  MACRO: 4,
  CLEAR_CALIBRATION: 5,
  ALL: 255,
} as const

export const HFD_REPORT_RATE_HZ: Record<number, number> = {
  0: 125,
  1: 250,
  2: 500,
  3: 1000,
  4: 2000,
  5: 4000,
  6: 8000,
}

export const HFD_STANDARD_REPORT_RATES = [1000, 2000, 4000, 8000] as const

export const HFD_LED_MODES: readonly { id: number; name: string }[] = [
  { id: 0, name: 'Off' },
  { id: 1, name: 'Static' },
  { id: 2, name: 'Single-Key Light' },
  { id: 3, name: 'Single-Key Extinguish' },
  { id: 4, name: 'Stars' },
  { id: 5, name: 'Snowfall' },
  { id: 6, name: 'Blooming' },
  { id: 7, name: 'Breathing' },
  { id: 8, name: 'Spectrum Cycle' },
  { id: 9, name: 'Colorful Fountain' },
  { id: 10, name: 'Colorful Vertical/Horizontal' },
  { id: 11, name: 'Wave Drift' },
  { id: 12, name: 'Winding Path' },
  { id: 13, name: 'Trigger Flash' },
  { id: 14, name: 'Two Birds' },
  { id: 15, name: 'Ripples' },
  { id: 16, name: 'Flowing Stream' },
  { id: 17, name: 'Layered Peaks' },
  { id: 18, name: 'Slanting Rain' },
  { id: 19, name: 'Shuttle' },
  { id: 128, name: 'Custom Per-Key' },
  { id: 254, name: 'Heartbeat' },
]

export const HFD_AXIS_PROFILES: Record<number, string> = {
  0: 'axis_def',
  1: 'axis_def',
  2: 'jade',
  3: 'king',
  4: 'axis_13',
  5: 'axis_9',
}

export function isHfdDonglePid(pid?: number): boolean {
  return pid !== undefined && (HFD_DONGLE_PIDS as readonly number[]).includes(pid)
}

export function isHfdPid(pid?: number): boolean {
  return pid !== undefined && (HFD_ALL_PIDS as readonly number[]).includes(pid)
}

export function isHfdDeviceIds(vid?: number, pid?: number): boolean {
  return vid === HFD_VID && isHfdPid(pid)
}

export function isHfdUsagePage(usagePage?: number): boolean {
  return usagePage !== undefined && (HFD_USAGE_PAGES as readonly number[]).includes(usagePage)
}

export function getConnectType(vid?: number, pid?: number): 'usb' | '2.4g' {
  return vid === HFD_VID && isHfdDonglePid(pid) ? '2.4g' : 'usb'
}

export function hfdReportRateToHz(code: number): number {
  return HFD_REPORT_RATE_HZ[code] ?? 1000
}

export function hzToHfdReportRate(hz: number): number {
  const entry = Object.entries(HFD_REPORT_RATE_HZ).find(([, val]) => val === hz)
  return entry ? Number(entry[0]) : 5
}

// =====================================================================
// INTERNAL BINARY HELPERS
// =====================================================================

function clampInt(v: number, lo: number, hi: number): number {
  if (!Number.isFinite(v)) return lo
  return Math.max(lo, Math.min(hi, Math.round(v)))
}

function clampFloat(v: number, lo: number, hi: number): number {
  if (!Number.isFinite(v)) return lo
  return Math.max(lo, Math.min(hi, v))
}

function roundMm(v: number): number {
  return Math.round(v * 1000) / 1000
}

function u16LE(buf: ArrayLike<number>, off: number): number {
  return (buf[off] & 0xff) | ((buf[off + 1] & 0xff) << 8)
}

function setU16LE(buf: Uint8Array, off: number, val: number): void {
  const v = val & 0xffff
  buf[off] = v & 0xff
  buf[off + 1] = (v >> 8) & 0xff
}

function u32LE(buf: ArrayLike<number>, off: number): number {
  return (
    ((buf[off] & 0xff) |
      ((buf[off + 1] & 0xff) << 8) |
      ((buf[off + 2] & 0xff) << 16) |
      ((buf[off + 3] & 0xff) << 24)) >>> 0
  )
}

function setU32LE(buf: Uint8Array, off: number, val: number): void {
  const v = val >>> 0
  buf[off] = v & 0xff
  buf[off + 1] = (v >>> 8) & 0xff
  buf[off + 2] = (v >>> 16) & 0xff
  buf[off + 3] = (v >>> 24) & 0xff
}

function numOr(v: unknown, fallback: number): number {
  return typeof v === 'number' && Number.isFinite(v) ? v : fallback
}

// =====================================================================
// FRAME BUILDERS & PARSER (0xAA OUTBOUND / 0x55 INBOUND)
// =====================================================================

export interface HfdTransferOptions {
  packetSize?: number
  addrStart?: number
  isNeedLastPacketFlag?: boolean
  otherHeader?: readonly [number, number?, number?]
}

export interface HfdParsedResponse {
  cmd: number
  lenOrStatus: number
  addr: number
  header5: number
  header6: number
  header7: number
  payload: Uint8Array
}

export function normalizeHfdPacketSize(packetSize?: number): number {
  if (typeof packetSize !== 'number' || !Number.isFinite(packetSize) || packetSize < 16) {
    return HFD_DEFAULT_PACKET_SIZE
  }
  return Math.floor(packetSize)
}

export function buildHfdPacket(
  cmd: number,
  dataLen: number,
  addr: number,
  options: {
    packetSize?: number
    payload?: Uint8Array
    other0?: number
    other1?: number
    other2?: number
  } = {},
): Uint8Array {
  const pktSize = normalizeHfdPacketSize(options.packetSize)
  const pkt = new Uint8Array(pktSize)
  pkt[0] = HFD_MAGIC_OUT
  pkt[1] = cmd & 0xff
  pkt[2] = dataLen & 0xff
  setU16LE(pkt, 3, addr)
  pkt[5] = (options.other0 ?? 0) & 0xff
  pkt[6] = (options.other1 ?? 0) & 0xff
  pkt[7] = (options.other2 ?? 0) & 0xff
  if (options.payload && options.payload.length > 0) {
    const maxPayload = pktSize - HFD_HEADER_SIZE
    pkt.set(options.payload.subarray(0, maxPayload), HFD_HEADER_SIZE)
  }
  return pkt
}

export function buildHfdReadPackets(
  cmd: number,
  totalBytes: number,
  opts: HfdTransferOptions = {},
): Uint8Array[] {
  const pktSize = normalizeHfdPacketSize(opts.packetSize)
  const chunkCap = pktSize - HFD_HEADER_SIZE
  const addrStart = opts.addrStart ?? 0
  const needLast = opts.isNeedLastPacketFlag ?? true
  const oh0 = opts.otherHeader?.[0] ?? 0
  const oh1 = opts.otherHeader?.[1]
  const oh2 = opts.otherHeader?.[2] ?? 0

  if (totalBytes <= 0) {
    return [
      buildHfdPacket(cmd, 0, addrStart, {
        packetSize: pktSize,
        other0: oh0,
        other1: oh1 ?? (needLast ? 1 : 0),
        other2: oh2,
      }),
    ]
  }

  const packets: Uint8Array[] = []
  for (let off = 0; off < totalBytes; off += chunkCap) {
    const chunkLen = Math.min(chunkCap, totalBytes - off)
    const isLast = off + chunkLen >= totalBytes
    packets.push(
      buildHfdPacket(cmd, chunkLen, addrStart + off, {
        packetSize: pktSize,
        other0: oh0,
        other1: oh1 ?? (needLast && isLast ? 1 : 0),
        other2: oh2,
      }),
    )
  }
  return packets
}

export function buildHfdWritePackets(
  cmd: number,
  data: Uint8Array,
  opts: HfdTransferOptions = {},
): Uint8Array[] {
  const pktSize = normalizeHfdPacketSize(opts.packetSize)
  const chunkCap = pktSize - HFD_HEADER_SIZE
  const addrStart = opts.addrStart ?? 0
  const needLast = opts.isNeedLastPacketFlag ?? true
  const oh0 = opts.otherHeader?.[0] ?? 0
  const oh1 = opts.otherHeader?.[1]
  const oh2 = opts.otherHeader?.[2] ?? 0

  if (data.length === 0) {
    return [
      buildHfdPacket(cmd, 0, addrStart, {
        packetSize: pktSize,
        other0: oh0,
        other1: oh1 ?? (needLast ? 1 : 0),
        other2: oh2,
      }),
    ]
  }

  const packets: Uint8Array[] = []
  for (let off = 0; off < data.length; off += chunkCap) {
    const slice = data.subarray(off, off + chunkCap)
    const isLast = off + slice.length >= data.length
    packets.push(
      buildHfdPacket(cmd, slice.length, addrStart + off, {
        packetSize: pktSize,
        payload: slice,
        other0: oh0,
        other1: oh1 ?? (needLast && isLast ? 1 : 0),
        other2: oh2,
      }),
    )
  }
  return packets
}

export function parseHfdResponseFrame(frame: Uint8Array): HfdParsedResponse | null {
  if (frame.length < HFD_HEADER_SIZE || frame[0] !== HFD_MAGIC_IN) return null
  return {
    cmd: frame[1],
    lenOrStatus: frame[2],
    addr: u16LE(frame, 3),
    header5: frame[5],
    header6: frame[6],
    header7: frame[7],
    payload: frame.subarray(HFD_HEADER_SIZE),
  }
}

export function buildHfdFactoryResetPacket(
  subcmd: number,
  packetSize = HFD_DEFAULT_PACKET_SIZE,
): Uint8Array {
  return buildHfdPacket(HFD_CMD.SET_FACTORY_RESET, subcmd & 0xff, 0, { packetSize })
}

export function buildHfdSetProfilePacket(
  profileIndex0Based: number,
  packetSize = HFD_DEFAULT_PACKET_SIZE,
  isMouse = false,
): Uint8Array {
  const pktSize = normalizeHfdPacketSize(packetSize)
  const pkt = new Uint8Array(pktSize)
  const slotArg = isMouse ? clampInt(profileIndex0Based, 0, 254) : clampInt(profileIndex0Based, 0, 254) + 1
  pkt[0] = HFD_MAGIC_OUT
  pkt[1] = HFD_CMD.SET_PROFILE
  pkt[2] = slotArg
  return pkt
}

export function verifyHfdSetProfileReply(
  reply: Uint8Array,
  profileIndex0Based: number,
  isMouse = false,
): boolean {
  const expected = isMouse ? clampInt(profileIndex0Based, 0, 254) : clampInt(profileIndex0Based, 0, 254) + 1
  return reply.length >= 3 && reply[0] === HFD_MAGIC_IN && reply[1] === HFD_CMD.SET_PROFILE && reply[2] === expected
}

// =====================================================================
// 0x10 GET_DEVICE_INFO (48-byte payload)
// =====================================================================

export function decodeBcdVersion(raw: number, treatFfffAsEmpty = false): string {
  const v = raw & 0xffff
  if (treatFfffAsEmpty && v === 0xffff) return ''
  const n3 = (v >> 12) & 0x0f
  const n2 = (v >> 8) & 0x0f
  const n1 = (v >> 4) & 0x0f
  const n0 = v & 0x0f
  return n3 > 0 ? `${n3}${n2}.${n1}${n0}` : `${n2}.${n1}${n0}`
}

export function encodeBcdVersion(version: string): number {
  const trimmed = version.trim()
  if (!trimmed) return 0xffff
  const [majRaw, minRaw = '00'] = trimmed.split('.')
  const maj = clampInt(parseInt(majRaw, 10) || 0, 0, 99)
  const minStr = minRaw.padEnd(2, '0').slice(0, 2)
  const n3 = Math.floor(maj / 10) & 0x0f
  const n2 = (maj % 10) & 0x0f
  const n1 = clampInt(parseInt(minStr[0], 10) || 0, 0, 9)
  const n0 = clampInt(parseInt(minStr[1], 10) || 0, 0, 9)
  return (n3 << 12) | (n2 << 8) | (n1 << 4) | n0
}

export function defaultHfdDeviceInfo(): HfdDeviceInfo {
  return {
    ...AK820MAX_DEFAULT_DEVICE_INFO,
    workMode: 15,
    batteryLevel: 100,
    chargeStatus: 0,
    currentProfile: 0,
    frameVersion: 0,
    lightingVersion: 0,
    firmwareStatus: 0,
  }
}

export function buildHfdGetDeviceInfoPackets(packetSize = HFD_DEFAULT_PACKET_SIZE): Uint8Array[] {
  return buildHfdReadPackets(HFD_CMD.GET_DEVICE_INFO, HFD_DEVICE_INFO_SIZE, { packetSize })
}

export function parseHfdDeviceInfo(data: Uint8Array): HfdDeviceInfo | null {
  if (data.length < 34) return null
  const macroSpaceFlag = data[1]
  const macroSpaceRaw = u16LE(data, 2)
  const info: HfdDeviceInfo = {
    romSize: data[0],
    macroSpaceSize: macroSpaceFlag === 1 ? macroSpaceRaw : 512,
    vid: u16LE(data, 4),
    pid: u16LE(data, 6),
    version: decodeBcdVersion(u16LE(data, 8)),
    sensor: u16LE(data, 10),
    manufacturer: u16LE(data, 12),
    product: u16LE(data, 14),
    workMode: data[16],
    batteryLevel: data[17],
    chargeStatus: data[18],
    currentProfile: data[19],
    axisInfo: u16LE(data, 20),
    tftMaxFrames: u16LE(data, 22),
    gifMaxFrames: u16LE(data, 24),
    ledMaxFrames: u16LE(data, 26),
    tftDirection: data[28],
    rtPrecision: data[29],
    frameVersion: data[30],
    lightingVersion: data[31],
    firmwareStatus: data[32],
    maxProfile: data[33],
  }
  if (data.length >= 36) {
    info.tftColorByteOrder = data[35]
  }
  if (data.length >= 38) {
    info.externalVersion = decodeBcdVersion(u16LE(data, 36), true)
  }
  return info
}

export function encodeHfdDeviceInfo(info: HfdDeviceInfo): Uint8Array {
  const out = new Uint8Array(HFD_DEVICE_INFO_SIZE)
  out[0] = info.romSize & 0xff
  out[1] = info.macroSpaceSize !== 512 ? 1 : 0
  setU16LE(out, 2, info.macroSpaceSize)
  setU16LE(out, 4, info.vid)
  setU16LE(out, 6, info.pid)
  setU16LE(out, 8, encodeBcdVersion(info.version))
  setU16LE(out, 10, info.sensor)
  setU16LE(out, 12, info.manufacturer)
  setU16LE(out, 14, info.product)
  out[16] = info.workMode & 0xff
  out[17] = info.batteryLevel & 0xff
  out[18] = info.chargeStatus & 0xff
  out[19] = info.currentProfile & 0xff
  setU16LE(out, 20, info.axisInfo)
  setU16LE(out, 22, info.tftMaxFrames)
  setU16LE(out, 24, info.gifMaxFrames)
  setU16LE(out, 26, info.ledMaxFrames)
  out[28] = info.tftDirection & 0xff
  out[29] = info.rtPrecision & 0xff
  out[30] = info.frameVersion & 0xff
  out[31] = info.lightingVersion & 0xff
  out[32] = info.firmwareStatus & 0xff
  out[33] = (info.maxProfile ?? 0) & 0xff
  out[35] = (info.tftColorByteOrder ?? 0) & 0xff
  setU16LE(out, 36, info.externalVersion ? encodeBcdVersion(info.externalVersion) : 0xffff)
  return out
}

// =====================================================================
// 0x11 / 0x21 GET_GAME_MODE / SET_GAME_MODE (56-byte payload)
// =====================================================================

export function defaultHfdGameMode(): HfdGameMode {
  return {
    gameMode: 0,
    fnSwitch: 0,
    sleepTime: 10,
    keyDelay: 0,
    reportRate: 5, // 4000 Hz
    systemMode: 0, // Windows
    tftDisplayTime: 0,
    topDeadZone: 0,
    bottomDeadZone: 0,
    stabilityMode: 1,
    autoCalibration: 1,
    singleKeyWakeup: 0,
    pushButtonMode: 0,
    nkroSwitch: 0,
    wirelessReportRate: 0,
  }
}

export function decodeLockMask(gameMode: number): {
  isDisableWinKey: boolean
  isDisableAltTab: boolean
  isDisableAltF4: boolean
} {
  return {
    isDisableWinKey: (gameMode & 0x01) !== 0,
    isDisableAltTab: (gameMode & 0x02) !== 0,
    isDisableAltF4: (gameMode & 0x04) !== 0,
  }
}

export function encodeLockMask(locks: {
  isDisableWinKey?: boolean
  isDisableAltTab?: boolean
  isDisableAltF4?: boolean
}): number {
  return (
    (locks.isDisableWinKey ? 0x01 : 0) |
    (locks.isDisableAltTab ? 0x02 : 0) |
    (locks.isDisableAltF4 ? 0x04 : 0)
  )
}

export function parseHfdGameMode(data: Uint8Array): HfdGameMode | null {
  if (data.length < 20) return null
  const gm: HfdGameMode = {
    gameMode: data[1],
    fnSwitch: data[2],
    sleepTime: data[3],
    keyDelay: data[4],
    reportRate: data[5],
    systemMode: data[6],
    tftDisplayTime: data[7],
    topDeadZone: roundMm(data[8] / 100),
    bottomDeadZone: roundMm(data[9] / 100),
    stabilityMode: data[11],
    autoCalibration: data[14],
    singleKeyWakeup: data[15],
    pushButtonMode: data[16],
    nkroSwitch: data[17],
    wirelessReportRate: u16LE(data, 18),
  }
  if (data.length >= 25) {
    gm.powerMode = data[20]
    gm.gamepadSwitch = data[21]
    gm.gamepadType = data[22]
    gm.officeMode = data[23]
    gm.lightPositionControl = data[24]
  }
  return gm
}

export function encodeHfdGameMode(gm: HfdGameMode): Uint8Array {
  const out = new Uint8Array(HFD_GAME_MODE_SIZE)
  out[0] = 0
  out[1] = clampInt(gm.gameMode, 0, 255)
  out[2] = clampInt(gm.fnSwitch, 0, 255)
  out[3] = clampInt(gm.sleepTime, 0, 255)
  out[4] = clampInt(gm.keyDelay, 0, 255)
  out[5] = clampInt(gm.reportRate, 0, 255)
  out[6] = clampInt(gm.systemMode, 0, 255)
  out[7] = clampInt(gm.tftDisplayTime, 0, 255)
  out[8] = clampInt(gm.topDeadZone * 100, 0, 255)
  out[9] = clampInt(gm.bottomDeadZone * 100, 0, 255)
  out[11] = clampInt(gm.stabilityMode, 0, 1)
  out[14] = clampInt(gm.autoCalibration, 0, 1)
  out[15] = clampInt(gm.singleKeyWakeup, 0, 1)
  out[16] = clampInt(gm.pushButtonMode, 0, 255)
  out[17] = clampInt(gm.nkroSwitch, 0, 1)
  setU16LE(out, 18, clampInt(gm.wirelessReportRate, 0, 0xffff))
  out[20] = clampInt(gm.powerMode ?? 0, 0, 255)
  out[21] = clampInt(gm.gamepadSwitch ?? 0, 0, 255)
  out[22] = clampInt(gm.gamepadType ?? 0, 0, 255)
  out[23] = clampInt(gm.officeMode ?? 0, 0, 255)
  out[24] = clampInt(gm.lightPositionControl ?? 0, 0, 255)
  return out
}

export function buildHfdGetGameModePackets(packetSize = HFD_DEFAULT_PACKET_SIZE): Uint8Array[] {
  return buildHfdReadPackets(HFD_CMD.GET_GAME_MODE, HFD_GAME_MODE_SIZE, { packetSize })
}

export function buildHfdSetGameModePackets(
  gm: HfdGameMode,
  packetSize = HFD_DEFAULT_PACKET_SIZE,
): Uint8Array[] {
  return buildHfdWritePackets(HFD_CMD.SET_GAME_MODE, encodeHfdGameMode(gm), { packetSize })
}

// =====================================================================
// 0x12 / 0x22 & 0x16 / 0x26 & 0x1C KEYMAP / FN KEYMAP (128 x 4B)
// =====================================================================

export const HFD_KEY_PAGE_CODE: Record<Exclude<HfdKeyPageType, 'FUNC_V2'>, number> = {
  DEFAULT: 0,
  MOUSE: 1,
  KEYBOARD: 2,
  CONSUMER_KEY: 3,
  MACRO: 6,
  CB: 7,
  DKS: 8,
  MT: 9,
  TGL: 10,
  SOCD: 11,
  RS: 12,
  FUNC: 13,
  END: 14,
  MPT: 15,
  GAMEPAD: 16,
}

const PAGE_BY_CODE: Record<number, HfdKeyPageType> = {
  0: 'DEFAULT',
  1: 'MOUSE',
  2: 'KEYBOARD',
  3: 'CONSUMER_KEY',
  6: 'MACRO',
  7: 'CB',
  8: 'DKS',
  9: 'MT',
  10: 'TGL',
  11: 'SOCD',
  12: 'RS',
  13: 'FUNC',
  14: 'END',
  15: 'MPT',
  16: 'GAMEPAD',
}

export function encodeHfdKeyBinding(binding?: HfdKeyBinding | null): [number, number, number, number] {
  if (!binding || binding.page === 'DEFAULT') return [0, 0, 0, 0]

  switch (binding.page) {
    case 'MOUSE':
      return [
        1,
        (binding.mouseType ?? binding.param1 ?? 1) & 0xff,
        (binding.mouseValue ?? binding.value ?? binding.param2 ?? 0) & 0xff,
        0,
      ]
    case 'KEYBOARD':
      // Per MY() in ajazz.driveall.cn: KEYBOARD always writes [0x02, 0x00, value, 0x00].
      return [2, 0, (binding.keyCode ?? binding.value ?? binding.param2 ?? 0) & 0xff, 0]
    case 'CONSUMER_KEY': {
      const usage = binding.value ?? ((binding.param1 ?? 0) | ((binding.param2 ?? 0) << 8))
      return [3, usage & 0xff, (usage >> 8) & 0xff, 0]
    }
    case 'MACRO':
      return [
        6,
        (binding.macroId ?? binding.value ?? binding.param1 ?? 0) & 0xff,
        (binding.macroMode ?? binding.param2 ?? 0) & 0xff,
        (binding.param3 ?? 0) & 0xff,
      ]
    case 'CB':
      return [
        7,
        (binding.mod1 ?? binding.param1 ?? 0) & 0xff,
        (binding.mod2 ?? binding.param2 ?? 0) & 0xff,
        (binding.keyCode ?? binding.value ?? binding.param3 ?? 0) & 0xff,
      ]
    case 'DKS':
      return [8, (binding.dksIndex ?? binding.value ?? binding.param1 ?? 0) & 0xff, 0, 0]
    case 'MT': {
      const tap = (binding.tapKeyCode ?? binding.param1 ?? 0) & 0xff
      const hold = (binding.holdKeyCode ?? binding.param2 ?? 0) & 0xff
      const holdUnits =
        binding.holdTimeMs !== undefined
          ? clampInt(binding.holdTimeMs / 10, 1, 100)
          : clampInt(binding.param3 ?? 40, 1, 100)
      return [9, tap, hold, holdUnits]
    }
    case 'TGL':
      return [10, (binding.keyCode ?? binding.value ?? binding.param1 ?? 0) & 0xff, 0, 0]
    case 'SOCD':
      return [
        11,
        clampInt(binding.socdMode ?? binding.param1 ?? 3, 1, 4),
        (binding.key1 ?? binding.param2 ?? 0) & 0xff,
        (binding.key2 ?? binding.param3 ?? 0) & 0xff,
      ]
    case 'RS':
      return [
        12,
        0,
        (binding.key1 ?? binding.param2 ?? 0) & 0xff,
        (binding.key2 ?? binding.param3 ?? 0) & 0xff,
      ]
    case 'FUNC': {
      const id =
        binding.funcId ??
        binding.value ??
        (((binding.param1 ?? 0) << 16) | ((binding.param2 ?? 0) << 8) | (binding.param3 ?? 0))
      return [13, (id >> 16) & 0xff, (id >> 8) & 0xff, id & 0xff]
    }
    case 'END':
      return [
        14,
        (binding.pressKeyCode ?? binding.param1 ?? 0) & 0xff,
        (binding.releaseKeyCode ?? binding.param2 ?? 0) & 0xff,
        0,
      ]
    case 'MPT':
      return [
        15,
        (binding.stage1KeyCode ?? binding.param1 ?? 0) & 0xff,
        (binding.stage2KeyCode ?? binding.param2 ?? 0) & 0xff,
        (binding.stage3KeyCode ?? binding.param3 ?? 0) & 0xff,
      ]
    case 'GAMEPAD':
      return [
        16,
        (binding.gamepadType ?? binding.param1 ?? 0) & 0xff,
        (binding.gamepadId ?? binding.param2 ?? 0) & 0xff,
        (binding.gamepadParam ?? binding.param3 ?? 0) & 0xff,
      ]
    case 'FUNC_V2': {
      if (
        binding.pageCode !== undefined &&
        binding.pageCode >= 128 &&
        binding.keyType1 === undefined &&
        binding.value === undefined
      ) {
        return [
          binding.pageCode & 0xff,
          (binding.param1 ?? 0) & 0xff,
          (binding.param2 ?? 0) & 0xff,
          (binding.param3 ?? 0) & 0xff,
        ]
      }
      const k1 = binding.keyType1 ?? binding.value ?? 0
      const k2 = binding.keyType2 ?? 0
      return [
        ((k1 >> 8) & 0x7f) | 0x80,
        k1 & 0xff,
        (k2 >> 8) & 0xff,
        k2 & 0xff,
      ]
    }
    default:
      return [0, 0, 0, 0]
  }
}

export function decodeHfdKeyBinding(bytes: ArrayLike<number>): HfdKeyBinding {
  const pageCode = (bytes[0] ?? 0) & 0xff
  const p1 = (bytes[1] ?? 0) & 0xff
  const p2 = (bytes[2] ?? 0) & 0xff
  const p3 = (bytes[3] ?? 0) & 0xff

  if (pageCode >= 128) {
    const keyType1 = ((pageCode & 0x7f) << 8) | p1
    const keyType2 = (p2 << 8) | p3
    return {
      page: 'FUNC_V2',
      pageCode,
      value: keyType1,
      param1: p1,
      param2: p2,
      param3: p3,
      keyType1,
      keyType2,
    }
  }

  const page = PAGE_BY_CODE[pageCode] ?? 'DEFAULT'
  switch (page) {
    case 'DEFAULT':
      return { page: 'DEFAULT', pageCode: 0 }
    case 'MOUSE':
      return {
        page: 'MOUSE',
        pageCode,
        param1: p1,
        param2: p2,
        param3: p3,
        value: p2,
        mouseType: (p1 === 3 ? 3 : 1) as 1 | 3,
        mouseValue: p2,
      }
    case 'KEYBOARD':
      return {
        page: 'KEYBOARD',
        pageCode,
        value: p2,
        keyCode: p2,
        ...(p1 !== 0 ? { param1: p1 } : {}),
      }
    case 'CONSUMER_KEY': {
      const usage = p1 | (p2 << 8)
      return { page: 'CONSUMER_KEY', pageCode, value: usage, param1: p1, param2: p2 }
    }
    case 'MACRO':
      return {
        page: 'MACRO',
        pageCode,
        value: p1,
        param1: p1,
        param2: p2,
        param3: p3,
        macroId: p1,
        macroMode: p2,
      }
    case 'CB':
      return {
        page: 'CB',
        pageCode,
        value: p3,
        param1: p1,
        param2: p2,
        param3: p3,
        mod1: p1,
        mod2: p2,
        keyCode: p3,
      }
    case 'DKS':
      return { page: 'DKS', pageCode, value: p1, param1: p1, dksIndex: p1 }
    case 'MT':
      return {
        page: 'MT',
        pageCode,
        param1: p1,
        param2: p2,
        param3: p3,
        tapKeyCode: p1,
        holdKeyCode: p2,
        holdTimeMs: p3 * 10,
      }
    case 'TGL':
      return { page: 'TGL', pageCode, value: p1, param1: p1, keyCode: p1 }
    case 'SOCD':
      return {
        page: 'SOCD',
        pageCode,
        param1: p1,
        param2: p2,
        param3: p3,
        socdMode: (p1 >= 1 && p1 <= 4 ? p1 : 3) as 1 | 2 | 3 | 4,
        key1: p2,
        key2: p3,
      }
    case 'RS':
      return {
        page: 'RS',
        pageCode,
        param1: p1,
        param2: p2,
        param3: p3,
        key1: p2,
        key2: p3,
      }
    case 'FUNC': {
      const funcId = (p1 << 16) | (p2 << 8) | p3
      return {
        page: 'FUNC',
        pageCode,
        value: funcId,
        param1: p1,
        param2: p2,
        param3: p3,
        funcId,
      }
    }
    case 'END':
      return {
        page: 'END',
        pageCode,
        param1: p1,
        param2: p2,
        pressKeyCode: p1,
        releaseKeyCode: p2,
      }
    case 'MPT':
      return {
        page: 'MPT',
        pageCode,
        param1: p1,
        param2: p2,
        param3: p3,
        stage1KeyCode: p1,
        stage2KeyCode: p2,
        stage3KeyCode: p3,
      }
    case 'GAMEPAD':
      return {
        page: 'GAMEPAD',
        pageCode,
        param1: p1,
        param2: p2,
        param3: p3,
        gamepadType: p1,
        gamepadId: p2,
        gamepadParam: p3,
      }
    default:
      return { page: 'DEFAULT', pageCode: 0 }
  }
}

export function encodeHfdKeymap(keymap: Record<number, HfdKeyBinding>): Uint8Array {
  const out = new Uint8Array(HFD_KEYMAP_SIZE)
  for (const [slotStr, binding] of Object.entries(keymap)) {
    const slot = Number(slotStr)
    if (!Number.isInteger(slot) || slot < 0 || slot >= HFD_MATRIX_SLOTS) continue
    out.set(encodeHfdKeyBinding(binding), slot * 4)
  }
  return out
}

export function decodeHfdKeymap(data: Uint8Array): Record<number, HfdKeyBinding> {
  const out: Record<number, HfdKeyBinding> = {}
  const slots = Math.min(HFD_MATRIX_SLOTS, Math.floor(data.length / 4))
  for (let i = 0; i < slots; i++) {
    const off = i * 4
    if (data[off] === 0 && data[off + 1] === 0 && data[off + 2] === 0 && data[off + 3] === 0) {
      continue
    }
    const decoded = decodeHfdKeyBinding(data.subarray(off, off + 4))
    if (decoded.page !== 'DEFAULT') {
      out[i] = decoded
    }
  }
  return out
}

export function buildHfdGetKeymapPackets(
  isFn = false,
  packetSize = HFD_DEFAULT_PACKET_SIZE,
): Uint8Array[] {
  return buildHfdReadPackets(isFn ? HFD_CMD.GET_FN_KEY : HFD_CMD.GET_KEY, HFD_KEYMAP_SIZE, {
    packetSize,
  })
}

export function buildHfdGetSingleKeyPackets(
  slot: number,
  isFn = false,
  packetSize = HFD_DEFAULT_PACKET_SIZE,
): Uint8Array[] {
  return buildHfdReadPackets(isFn ? HFD_CMD.GET_FN_KEY : HFD_CMD.GET_KEY, 4, {
    packetSize,
    addrStart: clampInt(slot, 0, HFD_MATRIX_SLOTS - 1) * 4,
  })
}

export function buildHfdSetKeymapPackets(
  keymap: Record<number, HfdKeyBinding>,
  isFn = false,
  packetSize = HFD_DEFAULT_PACKET_SIZE,
): Uint8Array[] {
  return buildHfdWritePackets(isFn ? HFD_CMD.SET_FN_KEY : HFD_CMD.SET_KEY, encodeHfdKeymap(keymap), {
    packetSize,
  })
}

export function buildHfdGetDefaultFnMatrixPackets(
  packetSize = HFD_DEFAULT_PACKET_SIZE,
): Uint8Array[] {
  return buildHfdReadPackets(HFD_CMD.GET_DEFAULT_FN_KEY_MATRIX, HFD_KEYMAP_SIZE, { packetSize })
}

// =====================================================================
// 0x13 / 0x23 GET_LED_EFFECT / SET_LED_EFFECT (16-byte payload)
// =====================================================================

export function defaultHfdLedEffect(): HfdLedEffect {
  return {
    mode: 11, // Wave Drift (matches keyboard_default.json)
    red: 255,
    green: 255,
    blue: 255,
    driverSetting: 0,
    secondaryRed: 0,
    secondaryGreen: 0,
    secondaryBlue: 0,
    colorMode: 1,
    brightness: 5,
    speed: 3,
    direction: 0,
    effectModeType: 0,
    checkCodeL: 0,
    checkCodeH: 0,
  }
}

export function parseHfdLedEffect(data: Uint8Array): HfdLedEffect | null {
  if (data.length < HFD_LED_EFFECT_SIZE) return null
  return {
    mode: data[0],
    red: data[1],
    green: data[2],
    blue: data[3],
    driverSetting: data[4],
    secondaryRed: data[5],
    secondaryGreen: data[6],
    secondaryBlue: data[7],
    colorMode: data[8],
    brightness: data[9],
    speed: data[10],
    direction: data[11],
    effectModeType: data[12],
    checkCodeL: data[14],
    checkCodeH: data[15],
  }
}

export function encodeHfdLedEffect(effect: HfdLedEffect, forWrite = true): Uint8Array {
  const out = new Uint8Array(HFD_LED_EFFECT_SIZE)
  out[0] = clampInt(effect.mode, 0, 255)
  out[1] = clampInt(effect.red, 0, 255)
  out[2] = clampInt(effect.green, 0, 255)
  out[3] = clampInt(effect.blue, 0, 255)
  out[4] = forWrite ? 0xff : clampInt(effect.driverSetting, 0, 255)
  out[5] = clampInt(effect.secondaryRed, 0, 255)
  out[6] = clampInt(effect.secondaryGreen, 0, 255)
  out[7] = clampInt(effect.secondaryBlue, 0, 255)
  out[8] = effect.colorMode ? 1 : 0
  out[9] = clampInt(effect.brightness, 0, 5)
  out[10] = clampInt(effect.speed, 1, 5)
  out[11] = clampInt(effect.direction, 0, 3)
  out[12] = clampInt(effect.effectModeType, 0, 255)
  out[13] = 0
  out[14] = forWrite ? 0xaa : clampInt(effect.checkCodeL, 0, 255)
  out[15] = forWrite ? 0x55 : clampInt(effect.checkCodeH, 0, 255)
  return out
}

export function buildHfdGetLedEffectPackets(packetSize = HFD_DEFAULT_PACKET_SIZE): Uint8Array[] {
  return buildHfdReadPackets(HFD_CMD.GET_LED_EFFECT, HFD_LED_EFFECT_SIZE, { packetSize })
}

export function buildHfdSetLedEffectPackets(
  effect: HfdLedEffect,
  packetSize = HFD_DEFAULT_PACKET_SIZE,
): Uint8Array[] {
  return buildHfdWritePackets(HFD_CMD.SET_LED_EFFECT, encodeHfdLedEffect(effect, true), {
    packetSize,
  })
}

// =====================================================================
// 0x14 / 0x24 CUSTOM LED DATA & 0x33 / 0x37 / 0x3B LIVE RGB + BATTERY
// =====================================================================

export function defaultHfdCustomLeds(): HfdCustomLed[] {
  return Array.from({ length: HFD_MATRIX_SLOTS }, (_, ledId) => ({
    ledId,
    red: 0,
    green: 0,
    blue: 0,
  }))
}

export function parseHfdCustomLedData(data: Uint8Array): HfdCustomLed[] {
  const out = defaultHfdCustomLeds()
  const count = Math.min(HFD_MATRIX_SLOTS, Math.floor(data.length / 4))
  for (let i = 0; i < count; i++) {
    const off = i * 4
    out[i] = {
      ledId: data[off],
      red: data[off + 1],
      green: data[off + 2],
      blue: data[off + 3],
    }
  }
  return out
}

export function encodeHfdCustomLedData(leds: readonly HfdCustomLed[]): Uint8Array {
  const out = new Uint8Array(HFD_CUSTOM_LED_SIZE)
  for (let i = 0; i < HFD_MATRIX_SLOTS; i++) {
    const item = leds[i]
    const off = i * 4
    out[off] = clampInt(item?.ledId ?? i, 0, 255)
    out[off + 1] = clampInt(item?.red ?? 0, 0, 255)
    out[off + 2] = clampInt(item?.green ?? 0, 0, 255)
    out[off + 3] = clampInt(item?.blue ?? 0, 0, 255)
  }
  return out
}

export function buildHfdGetCustomLedPackets(packetSize = HFD_DEFAULT_PACKET_SIZE): Uint8Array[] {
  return buildHfdReadPackets(HFD_CMD.GET_CUSTOM_LED_DATA, HFD_CUSTOM_LED_SIZE, { packetSize })
}

export function buildHfdSetCustomLedPackets(
  leds: readonly HfdCustomLed[],
  packetSize = HFD_DEFAULT_PACKET_SIZE,
): Uint8Array[] {
  return buildHfdWritePackets(HFD_CMD.SET_CUSTOM_LED_DATA, encodeHfdCustomLedData(leds), {
    packetSize,
  })
}

export function packRgb565BE(r: number, g: number, b: number): [number, number] {
  const c = ((clampInt(r, 0, 255) >> 3) << 11) | ((clampInt(g, 0, 255) >> 2) << 5) | (clampInt(b, 0, 255) >> 3)
  return [(c >> 8) & 0xff, c & 0xff]
}

export function unpackRgb565BE(b0: number, b1: number): { red: number; green: number; blue: number } {
  const c = ((b0 & 0xff) << 8) | (b1 & 0xff)
  return {
    red: ((c >> 11) & 0x1f) << 3,
    green: ((c >> 5) & 0x3f) << 2,
    blue: (c & 0x1f) << 3,
  }
}

export function buildHfdUsbLiveRgbPackets(packetSize = HFD_USB_PACKET_SIZE): Uint8Array[] {
  const req = new Uint8Array(HFD_CUSTOM_LED_SIZE)
  for (let i = 0; i < HFD_MATRIX_SLOTS; i++) req[i * 4] = i
  return buildHfdWritePackets(HFD_CMD.GET_ALL_LIGHTS_RGB, req, { packetSize })
}

export function buildHfd24gLiveRgb32Packets(keyCount: number): Uint8Array[] {
  const count = Math.max(1, Math.ceil((keyCount * 2 + 1) / 28))
  const packets: Uint8Array[] = []
  for (let idx = 0; idx < count; idx++) {
    const pkt = new Uint8Array(HFD_DEFAULT_PACKET_SIZE)
    pkt[0] = HFD_MAGIC_OUT
    pkt[1] = HFD_CMD.GET_ALL_LIGHTS_RGB_24G
    pkt[2] = idx & 0xff
    pkt[3] = 0x00
    packets.push(pkt)
  }
  return packets
}

export function unpackHfd24gLiveRgb32(
  replies: readonly Uint8Array[],
  keyIds: readonly number[],
): { batteryLevel: number; leds: HfdCustomLed[] } {
  const batteryLevel = replies[0]?.[3] ?? 0
  const streamLen = replies.reduce((sum, r) => sum + Math.max(0, r.length - 4), 0)
  const stream = new Uint8Array(streamLen)
  let pos = 0
  for (const r of replies) {
    if (r.length <= 4) continue
    stream.set(r.subarray(4), pos)
    pos += r.length - 4
  }
  const leds: HfdCustomLed[] = []
  for (let i = 0; i < keyIds.length; i++) {
    const off = i * 2
    if (off + 1 >= stream.length) break
    const { red, green, blue } = unpackRgb565BE(stream[off], stream[off + 1])
    leds.push({ ledId: keyIds[i], red, green, blue })
  }
  return { batteryLevel, leds }
}

export function buildHfd24gLiveRgb64Packets(keyIds: readonly number[]): Uint8Array[] {
  const req = new Uint8Array(keyIds.length * 2)
  for (let i = 0; i < keyIds.length; i++) setU16LE(req, i * 2, keyIds[i])
  return buildHfdWritePackets(HFD_CMD.GET_ALL_LIGHTS_RGB_24G_64_BYTE, req, {
    packetSize: HFD_USB_PACKET_SIZE,
  })
}

export function unpackHfd24gLiveRgb64(
  replies: readonly Uint8Array[],
  keyIds: readonly number[],
): { batteryLevel: number; leds: HfdCustomLed[] } {
  const batteryLevel = replies[0]?.[5] ?? 0
  const streamLen = replies.reduce((sum, r) => sum + Math.max(0, r.length - HFD_HEADER_SIZE), 0)
  const stream = new Uint8Array(streamLen)
  let pos = 0
  for (const r of replies) {
    if (r.length <= HFD_HEADER_SIZE) continue
    stream.set(r.subarray(HFD_HEADER_SIZE), pos)
    pos += r.length - HFD_HEADER_SIZE
  }
  const leds: HfdCustomLed[] = []
  for (let i = 0; i < keyIds.length; i++) {
    const off = i * 2
    if (off + 1 >= stream.length) break
    const { red, green, blue } = unpackRgb565BE(stream[off], stream[off + 1])
    leds.push({ ledId: keyIds[i], red, green, blue })
  }
  return { batteryLevel, leds }
}

// =====================================================================
// 0x15 / 0x25 MACROS (400-byte directory + action streams)
// =====================================================================

export function encodeHfdMacroBlob(actions: readonly HfdMacroAction[]): Uint8Array {
  const out = new Uint8Array(4 + actions.length * 4)
  setU16LE(out, 0, actions.length * 2)
  for (let i = 0; i < actions.length; i++) {
    const a = actions[i]
    const off = 4 + i * 4
    setU16LE(out, off, clampInt(a.delay, 0, 0xffff))
    out[off + 2] = a.keyCode & 0xff
    const isMouse = a.actionType === 1 || a.actionType === 2
    out[off + 3] = isMouse ? (a.isPress ? 0x90 : 0x10) : (a.isPress ? 0xb0 : 0x30)
  }
  return out
}

export function parseHfdMacroBlob(id: number, blob: Uint8Array, name?: string): HfdMacro | null {
  if (blob.length < 4) return null
  const eventWordCount = u16LE(blob, 0)
  const count = Math.min(Math.floor(eventWordCount / 2), Math.floor((blob.length - 4) / 4))
  const actions: HfdMacroAction[] = []
  for (let i = 0; i < count; i++) {
    const off = 4 + i * 4
    const flags = blob[off + 3]
    const actionTypeRaw = (flags >> 4) & 0x07
    const actionType: 1 | 2 | 3 = actionTypeRaw === 1 ? 1 : actionTypeRaw === 2 ? 2 : 3
    actions.push({
      delay: u16LE(blob, off),
      keyCode: blob[off + 2],
      isPress: (flags & 0x80) !== 0,
      actionType,
    })
  }
  return { id, name: name ?? `M${id + 1}`, actions }
}

export function parseHfdMacroDirectory(dir400: Uint8Array): number[] {
  const offsets: number[] = []
  for (let i = 0; i < HFD_MAX_MACROS; i++) {
    const off = i * 4
    offsets.push(off + 3 < dir400.length ? u32LE(dir400, off) : 0)
  }
  return offsets
}

export function encodeHfdMacros(macros: readonly HfdMacro[]): {
  directory: Uint8Array
  blobs: Uint8Array
  totalBytes: number
} {
  const directory = new Uint8Array(HFD_MACRO_DIR_SIZE)
  const sorted = [...macros]
    .filter(m => m.id >= 0 && m.id < HFD_MAX_MACROS && m.actions.length > 0)
    .sort((a, b) => a.id - b.id)

  const encodedBlobs: Uint8Array[] = []
  let cursor = HFD_MACRO_DIR_SIZE
  for (const m of sorted) {
    setU32LE(directory, m.id * 4, cursor)
    const blob = encodeHfdMacroBlob(m.actions)
    encodedBlobs.push(blob)
    cursor += blob.length
  }

  const blobLen = cursor - HFD_MACRO_DIR_SIZE
  const blobs = new Uint8Array(blobLen)
  let pos = 0
  for (const b of encodedBlobs) {
    blobs.set(b, pos)
    pos += b.length
  }
  return { directory, blobs, totalBytes: cursor }
}

export function parseHfdMacrosCombined(
  dir400: Uint8Array,
  blobs: Uint8Array,
  blobBaseOffset = HFD_MACRO_DIR_SIZE,
): HfdMacro[] {
  const offsets = parseHfdMacroDirectory(dir400)
  const macros: HfdMacro[] = []
  for (let id = 0; id < offsets.length; id++) {
    const addr = offsets[id]
    if (addr < blobBaseOffset) continue
    const rel = addr - blobBaseOffset
    if (rel + 4 > blobs.length) continue
    const parsed = parseHfdMacroBlob(id, blobs.subarray(rel))
    if (parsed) macros.push(parsed)
  }
  return macros
}

export function calculateHfdMacroUsageBytes(macros: readonly HfdMacro[]): number {
  return macros
    .filter(m => m.id >= 0 && m.id < HFD_MAX_MACROS && m.actions.length > 0)
    .reduce((sum, m) => sum + 4 + m.actions.length * 4, 0)
}

export function buildHfdGetMacroDirPackets(packetSize = HFD_DEFAULT_PACKET_SIZE): Uint8Array[] {
  return buildHfdReadPackets(HFD_CMD.GET_MACRO, HFD_MACRO_DIR_SIZE, { packetSize })
}

export function buildHfdGetMacroReadPackets(
  offset: number,
  length: number,
  packetSize = HFD_DEFAULT_PACKET_SIZE,
): Uint8Array[] {
  return buildHfdReadPackets(HFD_CMD.GET_MACRO, length, { packetSize, addrStart: offset })
}

export function buildHfdSetMacroPackets(
  macros: readonly HfdMacro[],
  packetSize = HFD_DEFAULT_PACKET_SIZE,
): { directoryPackets: Uint8Array[]; blobPackets: Uint8Array[]; totalBytes: number } {
  const { directory, blobs, totalBytes } = encodeHfdMacros(macros)
  const directoryPackets = buildHfdWritePackets(HFD_CMD.SET_MACRO, directory, {
    packetSize,
    addrStart: 0,
    isNeedLastPacketFlag: blobs.length === 0,
  })
  const blobPackets =
    blobs.length > 0
      ? buildHfdWritePackets(HFD_CMD.SET_MACRO, blobs, {
          packetSize,
          addrStart: HFD_MACRO_DIR_SIZE,
          isNeedLastPacketFlag: true,
        })
      : []
  return { directoryPackets, blobPackets, totalBytes }
}

// =====================================================================
// 0x17 / 0x27 MAGNETIC AXIS RT (128 x 8B = 1024 bytes)
// =====================================================================

export function defaultHfdMagneticRT(): HfdMagneticAxisRT[] {
  return Array.from({ length: HFD_MATRIX_SLOTS }, () => ({
    axisType: 0,
    isWholeFast: false,
    isRampageMode: false,
    triggerKeyStroke: 0,
    pressRT: 0,
    releaseRT: 0,
  }))
}

export function getRtScales(rtPrecision: number): { trigScale: number; rtScale: number } {
  return {
    trigScale: rtPrecision === 2 ? 1000 : 100,
    rtScale: rtPrecision > 0 ? 1000 : 100,
  }
}

export function parseHfdMagneticRT(data: Uint8Array, rtPrecision = 0): HfdMagneticAxisRT[] {
  const { trigScale, rtScale } = getRtScales(rtPrecision)
  const out = defaultHfdMagneticRT()
  const count = Math.min(HFD_MATRIX_SLOTS, Math.floor(data.length / 8))
  for (let i = 0; i < count; i++) {
    const off = i * 8
    const flags = data[off + 1]
    out[i] = {
      axisType: data[off],
      isWholeFast: (flags & 0x01) !== 0,
      isRampageMode: (flags & 0x02) !== 0,
      triggerKeyStroke: roundMm(u16LE(data, off + 2) / trigScale),
      pressRT: roundMm(u16LE(data, off + 4) / rtScale),
      releaseRT: roundMm(u16LE(data, off + 6) / rtScale),
    }
  }
  return out
}

export function encodeHfdMagneticRT(
  entries: readonly HfdMagneticAxisRT[],
  rtPrecision = 0,
): Uint8Array {
  const { trigScale, rtScale } = getRtScales(rtPrecision)
  const out = new Uint8Array(HFD_MAGNETIC_RT_SIZE)
  for (let i = 0; i < HFD_MATRIX_SLOTS; i++) {
    const e = entries[i]
    if (!e) continue
    const off = i * 8
    out[off] = clampInt(e.axisType, 0, 255)
    out[off + 1] = (e.isWholeFast ? 0x01 : 0) | (e.isRampageMode ? 0x02 : 0)
    setU16LE(out, off + 2, clampInt(e.triggerKeyStroke * trigScale, 0, 0xffff))
    setU16LE(out, off + 4, clampInt(e.pressRT * rtScale, 0, 0xffff))
    setU16LE(out, off + 6, clampInt(e.releaseRT * rtScale, 0, 0xffff))
  }
  return out
}

export function buildHfdGetMagneticRTPackets(packetSize = HFD_DEFAULT_PACKET_SIZE): Uint8Array[] {
  return buildHfdReadPackets(HFD_CMD.GET_MAGNETIC_AXIS_RT, HFD_MAGNETIC_RT_SIZE, { packetSize })
}

export function buildHfdSetMagneticRTPackets(
  entries: readonly HfdMagneticAxisRT[],
  rtPrecision = 0,
  packetSize = HFD_DEFAULT_PACKET_SIZE,
): Uint8Array[] {
  return buildHfdWritePackets(
    HFD_CMD.SET_MAGNETIC_AXIS_RT,
    encodeHfdMagneticRT(entries, rtPrecision),
    { packetSize },
  )
}

// =====================================================================
// 0x18 / 0x28 DKS (64 x 16B = 1024 bytes)
// =====================================================================

function decodeDksStageByte(byte: number): HfdDksStageTuple {
  const singleMask = byte & 0x0f
  const holdMask = (byte >> 4) & 0x0f
  const out: HfdDksActionState[] = []
  for (let a = 0; a < 4; a++) {
    if (holdMask & (1 << a)) out.push(2)
    else if (singleMask & (1 << a)) out.push(1)
    else out.push(0)
  }
  return out as HfdDksStageTuple
}

function encodeDksStageTuple(states: readonly HfdDksActionState[]): number {
  let singleMask = 0
  let holdMask = 0
  for (let a = 0; a < 4; a++) {
    if (states[a] === 1) singleMask |= 1 << a
    else if (states[a] === 2) holdMask |= 1 << a
  }
  return singleMask | ((holdMask & 0x0f) << 4)
}

export function parseHfdDks(data: Uint8Array): HfdDksEntry[] {
  const out: HfdDksEntry[] = []
  const count = Math.min(HFD_MAX_DKS, Math.floor(data.length / 16))
  for (let index = 0; index < count; index++) {
    const off = index * 16
    if (data[off] === 0 && data[off + 1] === 0 && data[off + 2] === 0 && data[off + 3] === 0) {
      continue
    }
    out.push({
      index,
      makeValue1: Math.round(data[off]) / 10,
      makeValue2: Math.round(data[off + 1]) / 10,
      breakValue1: Math.round(data[off + 2]) / 10,
      breakValue2: Math.round(data[off + 3]) / 10,
      actions: [data[off + 5], data[off + 7], data[off + 9], data[off + 11]],
      stageStates: [
        decodeDksStageByte(data[off + 12]),
        decodeDksStageByte(data[off + 13]),
        decodeDksStageByte(data[off + 14]),
        decodeDksStageByte(data[off + 15]),
      ],
    })
  }
  return out
}

export function encodeHfdDks(entries: readonly HfdDksEntry[]): Uint8Array {
  const out = new Uint8Array(HFD_DKS_SIZE)
  for (const e of entries) {
    if (!Number.isInteger(e.index) || e.index < 0 || e.index >= HFD_MAX_DKS) continue
    const off = e.index * 16
    out[off] = clampInt(e.makeValue1 * 10, 0, 255)
    out[off + 1] = clampInt(e.makeValue2 * 10, 0, 255)
    out[off + 2] = clampInt(e.breakValue1 * 10, 0, 255)
    out[off + 3] = clampInt(e.breakValue2 * 10, 0, 255)
    out[off + 5] = e.actions[0] & 0xff
    out[off + 7] = e.actions[1] & 0xff
    out[off + 9] = e.actions[2] & 0xff
    out[off + 11] = e.actions[3] & 0xff
    out[off + 12] = encodeDksStageTuple(e.stageStates[0])
    out[off + 13] = encodeDksStageTuple(e.stageStates[1])
    out[off + 14] = encodeDksStageTuple(e.stageStates[2])
    out[off + 15] = encodeDksStageTuple(e.stageStates[3])
  }
  return out
}

export function buildHfdGetDksPackets(packetSize = HFD_DEFAULT_PACKET_SIZE): Uint8Array[] {
  return buildHfdReadPackets(HFD_CMD.GET_MAGNETIC_AXIS_DKS_DATA, HFD_DKS_SIZE, { packetSize })
}

export function buildHfdSetDksPackets(
  entries: readonly HfdDksEntry[],
  packetSize = HFD_DEFAULT_PACKET_SIZE,
): Uint8Array[] {
  return buildHfdWritePackets(HFD_CMD.SET_MAGNETIC_AXIS_DKS_DATA, encodeHfdDks(entries), {
    packetSize,
  })
}

// =====================================================================
// 0x64..0x6A / 0xFB CALIBRATION V1 & V2 + SIMULATION TRAVEL TEST
// =====================================================================

export function buildHfdCalibrationStartV1Packet(packetSize = HFD_DEFAULT_PACKET_SIZE): Uint8Array {
  return buildHfdPacket(HFD_CMD.SET_CALIBRATION_ON, 0, 0, { packetSize, other1: 1 })
}

export function buildHfdCalibrationStopV1Packet(packetSize = HFD_DEFAULT_PACKET_SIZE): Uint8Array {
  return buildHfdPacket(HFD_CMD.SET_CALIBRATION_OFF, 0, 0, { packetSize, other1: 1 })
}

export function buildHfdSimulationStartPacket(packetSize = HFD_DEFAULT_PACKET_SIZE): Uint8Array {
  return buildHfdPacket(HFD_CMD.SET_SIMULATION_TEST_ON, 0, 0, { packetSize, other1: 1 })
}

export function buildHfdSimulationStopPacket(packetSize = HFD_DEFAULT_PACKET_SIZE): Uint8Array {
  return buildHfdPacket(HFD_CMD.SET_SIMULATION_TEST_OFF, 0, 0, { packetSize, other1: 1 })
}

export function buildHfdCalibrationStartV2Packet(packetSize = HFD_DEFAULT_PACKET_SIZE): Uint8Array {
  return buildHfdPacket(HFD_CMD.SET_CALIBRATION_ON_V2, 0, 0, { packetSize })
}

export function buildHfdCalibrationStopV2Packet(packetSize = HFD_DEFAULT_PACKET_SIZE): Uint8Array {
  return buildHfdPacket(HFD_CMD.SET_CALIBRATION_OFF_V2, 0, 0, { packetSize })
}

export function buildHfdCalibrationPollV2Batch(
  slots7: readonly number[],
  batchIdx: number,
  packetSize = HFD_DEFAULT_PACKET_SIZE,
): { addrStart: number; packets: Uint8Array[] } {
  const pktSize = normalizeHfdPacketSize(packetSize)
  const chunkCap = pktSize - HFD_HEADER_SIZE
  const batch = new Uint8Array(7 * 8) // 56 bytes
  for (let i = 0; i < Math.min(7, slots7.length); i++) {
    batch[i * 8] = slots7[i] & 0xff
  }
  const addrStart = batchIdx * chunkCap
  return {
    addrStart,
    packets: buildHfdWritePackets(HFD_CMD.GET_MAGNETIC_AXIS_STATUS, batch, {
      packetSize: pktSize,
      addrStart,
    }),
  }
}

export function parseHfdCalibrationPollV2Reply(
  slots7: readonly number[],
  data: Uint8Array,
  rtPrecision = 0,
): HfdTravelSample[] {
  const { trigScale } = getRtScales(rtPrecision)
  const now = Date.now()
  const out: HfdTravelSample[] = []
  const count = Math.min(slots7.length, Math.floor(data.length / 8))
  for (let i = 0; i < count; i++) {
    const off = i * 8
    const status = data[off]
    out.push({
      slot: slots7[i],
      calibrationStatus: status,
      calibrated: status === 2,
      currentValue: u16LE(data, off + 1),
      keyStroke: roundMm(u16LE(data, off + 3) / trigScale),
      timestamp: now,
    })
  }
  return out
}

export function parseHfdTravelReportV1(frame: Uint8Array): HfdTravelSample | null {
  if (
    frame.length < 14 ||
    frame[0] !== HFD_MAGIC_IN ||
    frame[1] !== HFD_CMD.GET_MAGNETIC_AXIS_CALIBRATION_DATA
  ) {
    return null
  }
  const calibrationStatus = frame[3]
  return {
    slot: frame[2],
    calibrationStatus,
    calibrated: calibrationStatus === 1,
    maxValue: u16LE(frame, 4),
    minValue: u16LE(frame, 6) & 0x7fff,
    currentValue: u16LE(frame, 8),
    keyStroke: roundMm(u16LE(frame, 10) / 100),
    maxStroke: Math.round(u16LE(frame, 12)) / 10,
    timestamp: Date.now(),
  }
}

// =====================================================================
// 0xFC / 0xA6 / 0xFA ASYNC EVENT DECODER
// =====================================================================

export type HfdAsyncEvent =
  | { type: '24g-disconnect' }
  | { type: 'factory-reset' }
  | { type: '24g-sleep' }
  | { type: '24g-wake' }
  | { type: 'device-notify'; notifyType: number; value: number }
  | { type: 'travel-report'; sample: HfdTravelSample }

export function parseHfdAsyncEvent(frame: Uint8Array): HfdAsyncEvent | null {
  if (frame.length < 3) return null
  if (frame[0] === 0xa6 && frame[1] === 0xff && frame[2] === 0x01) {
    return { type: '24g-wake' }
  }
  if (frame[0] !== HFD_MAGIC_IN) return null
  if (frame[1] === HFD_CMD.GET_24G_DISCONNECT_NOTIFY) {
    if (frame[2] === 4) return { type: '24g-disconnect' }
    if (frame[2] === 5) return { type: 'factory-reset' }
    if (frame[2] === 6) return { type: '24g-sleep' }
    return null
  }
  if (frame[1] === HFD_CMD.GET_DEVICE_NOTIFY && frame.length >= 4) {
    return { type: 'device-notify', notifyType: frame[2], value: frame[3] }
  }
  if (frame[1] === HFD_CMD.GET_MAGNETIC_AXIS_CALIBRATION_DATA) {
    const sample = parseHfdTravelReportV1(frame)
    return sample ? { type: 'travel-report', sample } : null
  }
  return null
}

// =====================================================================
// OFFICIAL AJAZZ BACKUP JSON PARSER & SERIALIZER
// Matches keyboard_default.json & keyboard_game.json
// =====================================================================

export interface OfficialBackupKeyEntry extends Ak820MaxRawKey {
  userKey?: HfdKeyBinding
  fnKey?: HfdKeyBinding
}

export interface OfficialBackupProfile {
  protocol: 'default'
  deviceInfo: HfdDeviceInfo
  keyList: OfficialBackupKeyEntry[][]
  gameModeInfo: HfdGameMode
  ledEffect: HfdLedEffect
  customLedData: HfdCustomLed[]
  macroDataList: HfdMacro[]
  magneticAxisRT: HfdMagneticAxisRT[]
  magneticAxisRTConfig: {
    currentModeName: string
    customModeRT: HfdMagneticAxisRT[]
  }
  magneticAxisDKS: HfdDksEntry[]
  wheelKeys: unknown[]
  profileName: string
}

export interface OfficialBackupFile {
  deviceId: string
  profile: OfficialBackupProfile
}

export function createDefaultHeProfile(name = 'default'): HeProfile {
  return {
    name,
    deviceId: AK820MAX_DEVICE_ID,
    deviceInfo: defaultHfdDeviceInfo(),
    lighting: defaultHfdLedEffect(),
    customLeds: defaultHfdCustomLeds(),
    keymap: {},
    fnKeymap: {},
    magneticAxisRT: defaultHfdMagneticRT(),
    rtModeName: 'custom',
    dks: [],
    macros: [],
    gameMode: defaultHfdGameMode(),
  }
}

const VALID_PAGES = new Set<HfdKeyPageType>([
  'DEFAULT',
  'MOUSE',
  'KEYBOARD',
  'CONSUMER_KEY',
  'MACRO',
  'CB',
  'DKS',
  'MT',
  'TGL',
  'SOCD',
  'RS',
  'FUNC',
  'END',
  'MPT',
  'GAMEPAD',
  'FUNC_V2',
])

export function cleanHfdKeyBinding(raw: unknown): HfdKeyBinding | undefined {
  if (!raw || typeof raw !== 'object' || Array.isArray(raw)) return undefined
  const r = raw as Record<string, unknown>
  const page = typeof r.page === 'string' && VALID_PAGES.has(r.page as HfdKeyPageType)
    ? (r.page as HfdKeyPageType)
    : undefined
  if (!page) return undefined
  return { ...(r as unknown as HfdKeyBinding), page }
}

export function cleanHfdKeymapRecord(raw: unknown): Record<number, HfdKeyBinding> {
  const out: Record<number, HfdKeyBinding> = {}
  if (!raw || typeof raw !== 'object' || Array.isArray(raw)) return out
  for (const [k, v] of Object.entries(raw)) {
    const slot = Number(k)
    if (!Number.isInteger(slot) || slot < 0 || slot >= HFD_MATRIX_SLOTS) continue
    const binding = cleanHfdKeyBinding(v)
    if (binding && binding.page !== 'DEFAULT') out[slot] = binding
  }
  return out
}

function cleanBackupDeviceInfo(raw: unknown): HfdDeviceInfo {
  const d = defaultHfdDeviceInfo()
  if (!raw || typeof raw !== 'object' || Array.isArray(raw)) return d
  const r = raw as Record<string, unknown>
  const out: HfdDeviceInfo = {
    romSize: clampInt(numOr(r.romSize, d.romSize), 0, 255),
    macroSpaceSize: clampInt(numOr(r.macroSpaceSize, d.macroSpaceSize), 0, 0xffff),
    vid: clampInt(numOr(r.vid, d.vid), 0, 0xffff),
    pid: clampInt(numOr(r.pid, d.pid), 0, 0xffff),
    version: typeof r.version === 'string' ? r.version : d.version,
    sensor: clampInt(numOr(r.sensor, d.sensor), 0, 0xffff),
    manufacturer: clampInt(numOr(r.manufacturer, d.manufacturer), 0, 0xffff),
    product: clampInt(numOr(r.product, d.product), 0, 0xffff),
    workMode: clampInt(numOr(r.workMode, d.workMode), 0, 255),
    batteryLevel: clampInt(numOr(r.batteryLevel, d.batteryLevel), 0, 100),
    chargeStatus: clampInt(numOr(r.chargeStatus, d.chargeStatus), 0, 255),
    currentProfile: clampInt(numOr(r.currentProfile, d.currentProfile), 0, 255),
    axisInfo: clampInt(numOr(r.axisInfo, d.axisInfo), 0, 0xffff),
    tftMaxFrames: clampInt(numOr(r.tftMaxFrames, d.tftMaxFrames), 0, 0xffff),
    gifMaxFrames: clampInt(numOr(r.gifMaxFrames, d.gifMaxFrames), 0, 0xffff),
    ledMaxFrames: clampInt(numOr(r.ledMaxFrames, d.ledMaxFrames), 0, 0xffff),
    tftDirection: clampInt(numOr(r.tftDirection, d.tftDirection), 0, 255),
    rtPrecision: clampInt(numOr(r.rtPrecision, d.rtPrecision), 0, 255),
    frameVersion: clampInt(numOr(r.frameVersion, d.frameVersion), 0, 255),
    lightingVersion: clampInt(numOr(r.lightingVersion, d.lightingVersion), 0, 255),
    firmwareStatus: clampInt(numOr(r.firmwareStatus, d.firmwareStatus), 0, 255),
  }
  if (typeof r.maxProfile === 'number' && Number.isFinite(r.maxProfile)) {
    out.maxProfile = clampInt(r.maxProfile, 0, 255)
  }
  if (typeof r.tftColorByteOrder === 'number' && Number.isFinite(r.tftColorByteOrder)) {
    out.tftColorByteOrder = clampInt(r.tftColorByteOrder, 0, 255)
  }
  if (typeof r.externalVersion === 'string') {
    out.externalVersion = r.externalVersion
  }
  return out
}

function cleanBackupGameMode(raw: unknown): HfdGameMode {
  const d = defaultHfdGameMode()
  if (!raw || typeof raw !== 'object' || Array.isArray(raw)) return d
  const r = raw as Record<string, unknown>
  const out: HfdGameMode = {
    gameMode: clampInt(numOr(r.gameMode, d.gameMode), 0, 255),
    fnSwitch: clampInt(numOr(r.fnSwitch, d.fnSwitch), 0, 255),
    sleepTime: clampInt(numOr(r.sleepTime, d.sleepTime), 0, 255),
    keyDelay: clampInt(numOr(r.keyDelay, d.keyDelay), 0, 255),
    reportRate: clampInt(numOr(r.reportRate, d.reportRate), 0, 255),
    systemMode: clampInt(numOr(r.systemMode, d.systemMode), 0, 255),
    tftDisplayTime: clampInt(numOr(r.tftDisplayTime, d.tftDisplayTime), 0, 255),
    topDeadZone: roundMm(clampFloat(numOr(r.topDeadZone, d.topDeadZone), 0, 2.55)),
    bottomDeadZone: roundMm(clampFloat(numOr(r.bottomDeadZone, d.bottomDeadZone), 0, 2.55)),
    stabilityMode: clampInt(numOr(r.stabilityMode, d.stabilityMode), 0, 1),
    autoCalibration: clampInt(numOr(r.autoCalibration, d.autoCalibration), 0, 1),
    singleKeyWakeup: clampInt(numOr(r.singleKeyWakeup, d.singleKeyWakeup), 0, 1),
    pushButtonMode: clampInt(numOr(r.pushButtonMode, d.pushButtonMode), 0, 255),
    nkroSwitch: clampInt(numOr(r.nkroSwitch, d.nkroSwitch), 0, 1),
    wirelessReportRate: clampInt(numOr(r.wirelessReportRate, d.wirelessReportRate), 0, 0xffff),
  }
  if (typeof r.powerMode === 'number') out.powerMode = clampInt(r.powerMode, 0, 255)
  if (typeof r.gamepadSwitch === 'number') out.gamepadSwitch = clampInt(r.gamepadSwitch, 0, 255)
  if (typeof r.gamepadType === 'number') out.gamepadType = clampInt(r.gamepadType, 0, 255)
  if (typeof r.officeMode === 'number') out.officeMode = clampInt(r.officeMode, 0, 255)
  if (typeof r.lightPositionControl === 'number') {
    out.lightPositionControl = clampInt(r.lightPositionControl, 0, 255)
  }
  return out
}

function cleanBackupLedEffect(raw: unknown): HfdLedEffect {
  const d = defaultHfdLedEffect()
  if (!raw || typeof raw !== 'object' || Array.isArray(raw)) return d
  const r = raw as Record<string, unknown>
  return {
    mode: clampInt(numOr(r.mode, d.mode), 0, 255),
    red: clampInt(numOr(r.red, d.red), 0, 255),
    green: clampInt(numOr(r.green, d.green), 0, 255),
    blue: clampInt(numOr(r.blue, d.blue), 0, 255),
    driverSetting: clampInt(numOr(r.driverSetting, d.driverSetting), 0, 255),
    secondaryRed: clampInt(numOr(r.secondaryRed, d.secondaryRed), 0, 255),
    secondaryGreen: clampInt(numOr(r.secondaryGreen, d.secondaryGreen), 0, 255),
    secondaryBlue: clampInt(numOr(r.secondaryBlue, d.secondaryBlue), 0, 255),
    colorMode: clampInt(numOr(r.colorMode, d.colorMode), 0, 1),
    brightness: clampInt(numOr(r.brightness, d.brightness), 0, 5),
    speed: clampInt(numOr(r.speed, d.speed), 1, 5),
    direction: clampInt(numOr(r.direction, d.direction), 0, 3),
    effectModeType: clampInt(numOr(r.effectModeType, d.effectModeType), 0, 255),
    checkCodeL: clampInt(numOr(r.checkCodeL, d.checkCodeL), 0, 255),
    checkCodeH: clampInt(numOr(r.checkCodeH, d.checkCodeH), 0, 255),
  }
}

function cleanBackupCustomLeds(raw: unknown): HfdCustomLed[] {
  const out = defaultHfdCustomLeds()
  if (!Array.isArray(raw)) return out
  for (let i = 0; i < Math.min(HFD_MATRIX_SLOTS, raw.length); i++) {
    const item = raw[i]
    if (!item || typeof item !== 'object' || Array.isArray(item)) continue
    const r = item as Record<string, unknown>
    out[i] = {
      ledId: clampInt(numOr(r.ledId, i), 0, 255),
      red: clampInt(numOr(r.red, 0), 0, 255),
      green: clampInt(numOr(r.green, 0), 0, 255),
      blue: clampInt(numOr(r.blue, 0), 0, 255),
    }
  }
  return out
}

function cleanBackupMagneticRT(raw: unknown): HfdMagneticAxisRT[] {
  const out = defaultHfdMagneticRT()
  if (!Array.isArray(raw)) return out
  for (let i = 0; i < Math.min(HFD_MATRIX_SLOTS, raw.length); i++) {
    const item = raw[i]
    if (!item || typeof item !== 'object' || Array.isArray(item)) continue
    const r = item as Record<string, unknown>
    out[i] = {
      axisType: clampInt(numOr(r.axisType, 0), 0, 255),
      isWholeFast: Boolean(r.isWholeFast),
      isRampageMode: Boolean(r.isRampageMode),
      triggerKeyStroke: roundMm(clampFloat(numOr(r.triggerKeyStroke, 0), 0, 4.0)),
      pressRT: roundMm(clampFloat(numOr(r.pressRT, 0), 0, 4.0)),
      releaseRT: roundMm(clampFloat(numOr(r.releaseRT, 0), 0, 4.0)),
    }
  }
  return out
}

export function parseOfficialBackupJson(input: unknown): HeProfile {
  const parsed = typeof input === 'string' ? (JSON.parse(input) as unknown) : input
  if (!parsed || typeof parsed !== 'object' || Array.isArray(parsed)) {
    throw new Error('Invalid AJAZZ backup JSON: expected object')
  }
  const root = parsed as Record<string, unknown>
  const p = root.profile
  if (!p || typeof p !== 'object' || Array.isArray(p)) {
    throw new Error('Invalid AJAZZ backup JSON: missing profile object')
  }
  const prof = p as Record<string, unknown>
  if (prof.protocol !== undefined && prof.protocol !== 'default') {
    throw new Error(`Unsupported backup protocol "${String(prof.protocol)}" (expected "default")`)
  }
  if (!prof.ledEffect && !prof.magneticAxisRT && !prof.gameModeInfo) {
    throw new Error('Invalid AJAZZ backup JSON: missing HFD profile sections')
  }

  const keymap: Record<number, HfdKeyBinding> = {}
  const fnKeymap: Record<number, HfdKeyBinding> = {}
  if (Array.isArray(prof.keyList)) {
    for (const row of prof.keyList) {
      if (!Array.isArray(row)) continue
      for (const k of row) {
        if (!k || typeof k !== 'object' || Array.isArray(k)) continue
        const entry = k as Record<string, unknown>
        const slot = entry.value
        if (typeof slot !== 'number' || !Number.isInteger(slot) || slot < 0 || slot >= HFD_MATRIX_SLOTS) {
          continue
        }
        const uk = cleanHfdKeyBinding(entry.userKey)
        if (uk && uk.page !== 'DEFAULT') keymap[slot] = uk
        const fk = cleanHfdKeyBinding(entry.fnKey)
        if (fk && fk.page !== 'DEFAULT') fnKeymap[slot] = fk
      }
    }
  }

  const rtConfig =
    prof.magneticAxisRTConfig && typeof prof.magneticAxisRTConfig === 'object'
      ? (prof.magneticAxisRTConfig as Record<string, unknown>)
      : undefined
  const rawRtList = Array.isArray(prof.magneticAxisRT)
    ? prof.magneticAxisRT
    : rtConfig?.customModeRT

  const macros: HfdMacro[] = Array.isArray(prof.macroDataList)
    ? prof.macroDataList
        .filter((m): m is Record<string, unknown> => Boolean(m && typeof m === 'object' && !Array.isArray(m)))
        .map((m, idx) => ({
          id: clampInt(numOr(m.id, idx), 0, HFD_MAX_MACROS - 1),
          name: typeof m.name === 'string' && m.name.trim() ? m.name.trim() : `M${idx + 1}`,
          actions: Array.isArray(m.actions)
            ? m.actions
                .filter((a): a is Record<string, unknown> => Boolean(a && typeof a === 'object'))
                .map(a => ({
                  delay: clampInt(numOr(a.delay, 10), 0, 0xffff),
                  keyCode: clampInt(numOr(a.keyCode, 0), 0, 255),
                  isPress: Boolean(a.isPress),
                  actionType: (a.actionType === 1 || a.actionType === 2 ? a.actionType : 3) as 1 | 2 | 3,
                }))
            : [],
        }))
    : []

  const dks: HfdDksEntry[] = Array.isArray(prof.magneticAxisDKS)
    ? prof.magneticAxisDKS
        .filter((d): d is Record<string, unknown> => Boolean(d && typeof d === 'object' && !Array.isArray(d)))
        .map((d, idx) => {
          const rawActions = Array.isArray(d.actions) ? (d.actions as unknown[]) : null
          const rawStages = Array.isArray(d.stageStates) ? (d.stageStates as unknown[]) : null
          return {
            index: clampInt(numOr(d.index, idx), 0, HFD_MAX_DKS - 1),
            ...(typeof d.keySlot === 'number' ? { keySlot: d.keySlot } : {}),
            makeValue1: clampFloat(numOr(d.makeValue1, 1.6), 0, 4.0),
            makeValue2: clampFloat(numOr(d.makeValue2, 3.0), 0, 4.0),
            breakValue1: clampFloat(numOr(d.breakValue1, 3.0), 0, 4.0),
            breakValue2: clampFloat(numOr(d.breakValue2, 1.6), 0, 4.0),
            actions: rawActions
              ? ([0, 1, 2, 3].map(i => clampInt(numOr(rawActions[i], 0), 0, 255)) as [number, number, number, number])
              : [0, 0, 0, 0],
            stageStates: rawStages
              ? ([0, 1, 2, 3].map(s => {
                  const row = Array.isArray(rawStages[s]) ? (rawStages[s] as unknown[]) : []
                  return [0, 1, 2, 3].map(a => clampInt(numOr(row[a], 0), 0, 2) as HfdDksActionState) as HfdDksStageTuple
                }) as [HfdDksStageTuple, HfdDksStageTuple, HfdDksStageTuple, HfdDksStageTuple])
              : [
                  [0, 0, 0, 0],
                  [0, 0, 0, 0],
                  [0, 0, 0, 0],
                  [0, 0, 0, 0],
                ],
          }
        })
    : []

  const name =
    typeof prof.profileName === 'string' && prof.profileName.trim()
      ? prof.profileName.trim().slice(0, 64)
      : 'Imported HE'

  return {
    name,
    deviceId: typeof root.deviceId === 'string' ? root.deviceId : AK820MAX_DEVICE_ID,
    deviceInfo: cleanBackupDeviceInfo(prof.deviceInfo),
    lighting: cleanBackupLedEffect(prof.ledEffect),
    customLeds: cleanBackupCustomLeds(prof.customLedData),
    keymap,
    fnKeymap,
    magneticAxisRT: cleanBackupMagneticRT(rawRtList),
    rtModeName: typeof rtConfig?.currentModeName === 'string' ? rtConfig.currentModeName : 'custom',
    dks,
    macros,
    gameMode: cleanBackupGameMode(prof.gameModeInfo),
  }
}

export function exportOfficialBackupJson(profile: HeProfile): OfficialBackupFile {
  const keyList: OfficialBackupKeyEntry[][] = AK820MAX_ROWS.map(row =>
    row.map(k => {
      const entry: OfficialBackupKeyEntry = {
        className: k.className,
        value: k.value,
        name: k.name,
        keyCode: k.keyCode,
        key: k.key,
      }
      const uk = profile.keymap[k.value]
      if (uk && uk.page !== 'DEFAULT') entry.userKey = { ...uk }
      const fk = profile.fnKeymap[k.value]
      if (fk && fk.page !== 'DEFAULT') entry.fnKey = { ...fk }
      return entry
    }),
  )

  const rtCopy = cleanBackupMagneticRT(profile.magneticAxisRT)
  return {
    deviceId: profile.deviceId ?? AK820MAX_DEVICE_ID,
    profile: {
      protocol: 'default',
      deviceInfo: cleanBackupDeviceInfo(profile.deviceInfo),
      keyList,
      gameModeInfo: cleanBackupGameMode(profile.gameMode),
      ledEffect: cleanBackupLedEffect(profile.lighting),
      customLedData: cleanBackupCustomLeds(profile.customLeds),
      macroDataList: profile.macros.map(m => ({
        id: m.id,
        name: m.name,
        actions: m.actions.map(a => ({ ...a })),
      })),
      magneticAxisRT: rtCopy,
      magneticAxisRTConfig: {
        currentModeName: profile.rtModeName ?? 'custom',
        customModeRT: rtCopy.map(x => ({ ...x })),
      },
      magneticAxisDKS: profile.dks.map(d => ({
        ...d,
        actions: [...d.actions] as [number, number, number, number],
        stageStates: d.stageStates.map(s => [...s] as HfdDksStageTuple) as [
          HfdDksStageTuple,
          HfdDksStageTuple,
          HfdDksStageTuple,
          HfdDksStageTuple,
        ],
      })),
      wheelKeys: [],
      profileName: profile.name,
    },
  }
}

export function serializeOfficialBackupJson(profile: HeProfile): string {
  return JSON.stringify(exportOfficialBackupJson(profile), null, 2)
}
