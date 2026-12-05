export type ReportIdMode = 'auto' | 'payload' | 'native'

// Which wire protocol the keyboard speaks. 'auto' picks by USB VID/PID/usage page:
//   • 0x0C45 + 0x8009                    -> 'sonix'  (AK820 Pro)
//   • 0x0C45 + HFD PID / HFD usage page  -> 'hfd'    (AK820 MAX ULTRA HE)
//   • 0x320F / 0x0C45:0x1007 / fallback  -> 'evision' (AK820)
export type ProtocolFamily = 'auto' | 'evision' | 'sonix' | 'hfd'
export type ProtocolFamilyResolved = 'evision' | 'sonix' | 'hfd'

export type Direction = 0 | 1 | 2 | 3

export interface LightingState {
  mode: number
  r: number
  g: number
  b: number
  brightness: number
  speed: number
  direction: Direction
  rainbow: boolean
}

export interface DeviceInfo {
  vendorId: number
  productId: number
  productName: string
  // Diagnostics from the chosen HID collection — populated for real WebHID
  // connections so the user can confirm we landed on the vendor control
  // interface and see what report IDs the firmware actually declares.
  usagePage?: number
  usage?: number
  featureReportIds?: number[]
  outputReportIds?: number[]
  collectionsCount?: number
  matchedVendorInterface?: boolean
  packetSize?: number
  connectType?: 'usb' | '2.4g'
}

export interface Profile extends LightingState {
  name: string
}

export interface Settings {
  vid: number
  pid: number
  reportIdMode: ReportIdMode
  protocolFamily: ProtocolFamily
  modes: string[]
  showAllDevices: boolean
  enableCapture?: boolean
  demoModel?: 'ak820' | 'ak820max-he'
}

export interface StatusMessage {
  message: string
  type: '' | 'success' | 'error' | 'info'
}

export type TabId = 'lighting' | 'perkey' | 'keys' | 'he' | 'profiles' | 'capture' | 'settings'

export interface SentPacket {
  reportId: number
  data: Uint8Array
  timestamp: number
}

// One entry in the raw I/O capture log. The capture environment records every
// byte that crosses the HID boundary in either direction so the user can
// compare the web driver's wire format against the official driver (e.g. with
// a Wireshark/USBPcap capture) and verify the keyboard's replies.
//   • dir 'out' = host → device (OUTPUT or FEATURE report we sent)
//   • dir 'in'  = device → host (INPUT report the keyboard sent unsolicited,
//     delivered via WebHID's `inputreportevent`)
export type PacketDirection = 'in' | 'out'
export type PacketTransport = 'output' | 'feature' | 'input'

export interface PacketLogEntry {
  id: number
  dir: PacketDirection
  transport: PacketTransport
  reportId: number
  data: Uint8Array
  timestamp: number
}

// =====================================================================
// HFD / AK820 MAX ULTRA HE PROTOCOL TYPES (docs/ak820max-he-protocol.md)
// =====================================================================

export interface HfdDeviceInfo {
  romSize: number
  macroSpaceSize: number
  vid: number
  pid: number
  version: string
  sensor: number
  manufacturer: number
  product: number
  workMode: number
  batteryLevel: number
  chargeStatus: number
  currentProfile: number
  axisInfo: number
  tftMaxFrames: number
  gifMaxFrames: number
  ledMaxFrames: number
  tftDirection: number
  rtPrecision: number
  frameVersion: number
  lightingVersion: number
  firmwareStatus: number
  maxProfile?: number
  tftColorByteOrder?: number
  externalVersion?: string
}

export interface HfdGameMode {
  /** Lock bitmask: bit 0=Win, bit 1=Alt+Tab, bit 2=Alt+F4. */
  gameMode: number
  fnSwitch: number
  /** Sleep timeout in minutes (0 = off, 1..30). */
  sleepTime: number
  keyDelay: number
  /** USB polling rate index: 3=1000Hz, 4=2000Hz, 5=4000Hz, 6=8000Hz. */
  reportRate: number
  /** 0=Windows, 1=macOS, 2=iOS, 3=Android. */
  systemMode: number
  tftDisplayTime: number
  /** Top dead zone in mm (0..0.50; wire byte = Math.round(mm * 100)). */
  topDeadZone: number
  /** Bottom dead zone in mm (0..0.50; wire byte = Math.round(mm * 100)). */
  bottomDeadZone: number
  stabilityMode: number
  autoCalibration: number
  singleKeyWakeup: number
  /** Push button mode (0..2). */
  pushButtonMode: number
  nkroSwitch: number
  /** Wireless polling rate in raw Hz (0 if unused). */
  wirelessReportRate: number
  powerMode?: number
  gamepadSwitch?: number
  gamepadType?: number
  /** 0=custom, 1=work, 2=novice, 3=game. */
  officeMode?: number
  /** Top/bottom LED zone: 1=up, 2=down, 3=all, 4=off. */
  lightPositionControl?: number
}

export interface HfdLedEffect {
  mode: number
  red: number
  green: number
  blue: number
  driverSetting: number
  secondaryRed: number
  secondaryGreen: number
  secondaryBlue: number
  /** 0=picked RGB, 1=rainbow cycle. */
  colorMode: number
  /** 0=off, 1..5 on AK820 MAX HE. */
  brightness: number
  /** 1..5. */
  speed: number
  /** 0=right/default, 1=left, 2=up, 3=down. */
  direction: number
  effectModeType: number
  checkCodeL: number
  checkCodeH: number
}

export interface HfdCustomLed {
  ledId: number
  red: number
  green: number
  blue: number
}

export type HfdKeyPageType =
  | 'DEFAULT'
  | 'MOUSE'
  | 'KEYBOARD'
  | 'CONSUMER_KEY'
  | 'MACRO'
  | 'CB'
  | 'DKS'
  | 'MT'
  | 'TGL'
  | 'SOCD'
  | 'RS'
  | 'FUNC'
  | 'END'
  | 'MPT'
  | 'GAMEPAD'
  | 'FUNC_V2'

export interface HfdKeyBinding {
  page: HfdKeyPageType
  pageCode?: number
  name?: string
  value?: number
  param1?: number
  param2?: number
  param3?: number
  /** MOUSE: 1=Button, 3=Wheel. */
  mouseType?: 1 | 3
  /** MOUSE: button bitmask or wheel direction (1=Up, 255=Down). */
  mouseValue?: number
  /** MACRO: 0..99. */
  macroId?: number
  /** MACRO: loop/mode byte. */
  macroMode?: number
  /** CB: modifier 1 HID usage (224..231 or 0). */
  mod1?: number
  /** CB: modifier 2 HID usage (224..231 or 0). */
  mod2?: number
  /** KEYBOARD / CB / TGL: HID usage ID. */
  keyCode?: number
  /** DKS: 0..63 table index. */
  dksIndex?: number
  /** MT: tap HID usage ID. */
  tapKeyCode?: number
  /** MT: hold HID usage ID. */
  holdKeyCode?: number
  /** MT: hold threshold in ms (10..1000, wire uses 10ms units). */
  holdTimeMs?: number
  /** SOCD: mode 1..4 (default 3). */
  socdMode?: 1 | 2 | 3 | 4
  /** SOCD / RS: paired HID key 1. */
  key1?: number
  /** SOCD / RS: paired HID key 2. */
  key2?: number
  /** FUNC: 24-bit function ID (1..308). */
  funcId?: number
  /** END: press HID usage ID. */
  pressKeyCode?: number
  /** END: release HID usage ID. */
  releaseKeyCode?: number
  /** MPT: stage 1..3 HID usage IDs. */
  stage1KeyCode?: number
  stage2KeyCode?: number
  stage3KeyCode?: number
  /** GAMEPAD: 1=Button, 2=Axis/Trigger, 3=D-Pad. */
  gamepadType?: number
  gamepadId?: number
  gamepadParam?: number
  /** FUNC_V2: 15-bit primary function/keyType ID. */
  keyType1?: number
  /** FUNC_V2: 16-bit secondary parameter. */
  keyType2?: number
  deText?: string
  ptText?: string
}

export interface HfdMacroAction {
  delay: number
  keyCode: number
  isPress: boolean
  /** 1|2=Mouse, 3=Keyboard. */
  actionType: 1 | 2 | 3
}

export interface HfdMacro {
  id: number
  name: string
  actions: HfdMacroAction[]
}

export interface HfdMagneticAxisRT {
  axisType: number
  isWholeFast: boolean
  isRampageMode: boolean
  /** Actuation travel in mm. */
  triggerKeyStroke: number
  /** Press RT sensitivity in mm (0 = RT off). */
  pressRT: number
  /** Release RT sensitivity in mm (0 = RT off). */
  releaseRT: number
}

export type HfdDksActionState = 0 | 1 | 2

export type HfdDksStageTuple = [
  HfdDksActionState,
  HfdDksActionState,
  HfdDksActionState,
  HfdDksActionState,
]

export interface HfdDksEntry {
  index: number
  keySlot?: number
  /** Thresholds in mm (wire-encoded in 0.1 mm units). */
  makeValue1: number
  makeValue2: number
  breakValue1: number
  breakValue2: number
  actions: [number, number, number, number]
  stageStates: [HfdDksStageTuple, HfdDksStageTuple, HfdDksStageTuple, HfdDksStageTuple]
}

export interface HfdTravelSample {
  slot: number
  calibrationStatus: number
  calibrated: boolean
  currentValue: number
  maxValue?: number
  minValue?: number
  /** Current key travel in mm. */
  keyStroke: number
  /** Max calibrated travel in mm (V1). */
  maxStroke?: number
  timestamp: number
}

export interface HfdCalibrationState {
  active: boolean
  version: 1 | 2
  simulating: boolean
  keys: Record<number, HfdTravelSample>
}

export interface HeProfile {
  name: string
  deviceId?: string
  deviceInfo?: HfdDeviceInfo
  lighting: HfdLedEffect
  customLeds: HfdCustomLed[]
  keymap: Record<number, HfdKeyBinding>
  fnKeymap: Record<number, HfdKeyBinding>
  magneticAxisRT: HfdMagneticAxisRT[]
  rtModeName?: string
  dks: HfdDksEntry[]
  macros: HfdMacro[]
  gameMode: HfdGameMode
  updatedAt?: number
}

