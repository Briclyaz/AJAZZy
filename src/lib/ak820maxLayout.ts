import type { KeyOverlay } from '../components/BoardRender'
import type { KeyDef } from './keymap'

// Physical key layout and matrix slot table for the AJAZZ AK820 MAX ULTRA HE
// (VID 0x0C45 / PID 0x8033 wired, 0x0C45 / 0xFEFC 2.4G dongle), parsed from
// f:\PC\Backups\keyboard_default.json ("deviceId": "3141:32819:AK820MAX").
//
// Audit note vs. legacy src/lib/keymap.ts (AK820 EVision column-major):
//   • Physical chassis is identical (82 keys, 6 rows, top-right knob, no TFT).
//   • Firmware slot indices (`value`, 0..108 inside a 128-slot matrix) changed
//     from column-major (stride 8) to row-major (stride 16 + nav keys 60, 76,
//     90, 91, 92, 104..108). 80 of 82 keys changed slot index (only Esc=0 and
//     Fn=85 match), and 64 numeric slots collide with different keys in keymap.ts.
//   • Accent keys Esc/Enter/Space are slots 0 / 76 / 83 (not 0 / 107 / 45).
//   • `customLedData` and `magneticAxisRTConfig.customModeRT` (128 entries each)
//     index directly by `value`.

export const AK820MAX_DEVICE_ID = '3141:32819:AK820MAX'
export const AK820MAX_VID = 0x0c45 // 3141
export const AK820MAX_PID = 0x8033 // 32819
export const AK820MAX_DONGLE_PID = 0xfefc
export const AK820MAX_KEY_COUNT = 82
export const AK820MAX_MATRIX_SLOTS = 128

export const AK820MAX_SPACE_SLOT = 83
export const AK820MAX_FN_SLOT = 85
export const AK820MAX_ACCENT_SLOTS = new Set<number>([0, 76, 83]) // Esc, Enter, Spacebar

export const AK820MAX_DEFAULT_DEVICE_INFO = {
  romSize: 0,
  macroSpaceSize: 512,
  vid: AK820MAX_VID,
  pid: AK820MAX_PID,
  version: '1.31',
  sensor: 0,
  manufacturer: 358,
  product: 4100,
  axisInfo: 5,
  tftMaxFrames: 0,
  gifMaxFrames: 0,
  ledMaxFrames: 0,
  tftDirection: 0,
  rtPrecision: 0,
} as const

export interface Ak820MaxRawKey {
  className: string
  value: number
  name: string
  keyCode: number
  key: string
}

export type KeyTone = 'accent' | 'mod' | 'alpha'

export interface Ak820MaxKeyDef extends KeyDef {
  /** Firmware matrix slot index from keyList (0..127; matches customLedData & magneticAxisRT). */
  value: number
  /** Corresponding legacy column-major id from src/lib/keymap.ts for BoardRender bridging. */
  legacyId: number
  /** Exact key label from keyboard_default.json (`name`). */
  name: string
  /** HID Keyboard/Keypad usage code (0x00 for firmware-only Fn). */
  keyCode: number
  /** DOM KeyboardEvent.code (`'-1'` for firmware-only Fn). */
  key: string
  /** Vendor web driver CSS modifier/width class (`w-22`, `w-30`, `mr-auto`, `flex-1`, etc.). */
  className: string
  /** Physical row index (0 = Esc/F-row .. 5 = bottom row). */
  row: number
  /** Column index within the row. */
  col: number
  /** Physical keycap width in standard 1u key units. */
  u: number
  /** Physical horizontal gap after this key in 1u units (exploded F-row / nav / arrow gaps). */
  gapAfterU: number
  /** Keycap visual tone for BoardRender styling. */
  tone: KeyTone
  isSpace: boolean
  isHoming: boolean
}

const WIDTH_BY_CLASS: Record<string, number> = {
  'w-22': 1.5,
  'w-23': 1.5,
  'w-25': 1.75,
  'w-27': 1.75,
  'w-30': 2,
  'w-33': 2.25,
  'w-34': 2.25,
  'flex-1': 6.25,
}

const MOD_LABELS = new Set([
  'Tab', 'CapsLock', 'Shift', 'Rightshift', 'Ctrl', 'Win', 'Alt', 'Right Alt', 'Fn', 'Right Ctrl',
  'BackSpace', 'Delete', 'Home', 'PageUp', 'PageDown', 'End', 'Up', 'Down', 'Left', 'Right',
  'F5', 'F6', 'F7', 'F8',
])

// [value, legacyId, keyCode, key, name, label, className, x, y, w, h, gapAfterU]
type KeyTuple = readonly [number, number, number, string, string, string, string, number, number, number, number, number]

const RAW_KEY_ROWS: readonly (readonly KeyTuple[])[] = [
  // Row 0: Function row + Delete (14 keys; rotary knob sits to the right of Delete)
  [
    [0, 0, 41, 'Escape', 'Esc', 'Esc', 'mr-auto', 100, 18, 27, 26, 0.5],
    [1, 8, 58, 'F1', 'F1', 'F1', '', 136, 17, 28, 28, 0],
    [2, 16, 59, 'F2', 'F2', 'F2', '', 165, 17, 28, 28, 0],
    [3, 24, 60, 'F3', 'F3', 'F3', '', 194, 17, 28, 28, 0],
    [4, 32, 61, 'F4', 'F4', 'F4', 'mr-auto', 223, 17, 28, 28, 0.25],
    [5, 40, 62, 'F5', 'F5', 'F5', '', 259, 17, 28, 28, 0],
    [6, 48, 63, 'F6', 'F6', 'F6', '', 288, 17, 28, 28, 0],
    [7, 56, 64, 'F7', 'F7', 'F7', '', 317, 17, 28, 28, 0],
    [8, 64, 65, 'F8', 'F8', 'F8', 'mr-auto', 346, 17, 28, 28, 0.25],
    [9, 72, 66, 'F9', 'F9', 'F9', '', 382, 17, 28, 28, 0],
    [10, 80, 67, 'F10', 'F10', 'F10', '', 411, 17, 28, 28, 0],
    [11, 88, 68, 'F11', 'F11', 'F11', '', 440, 17, 28, 28, 0],
    [12, 96, 69, 'F12', 'F12', 'F12', '', 469, 17, 27, 28, 0.25],
    [106, 114, 76, 'Delete', 'Delete', 'Delete', 'mr-15', 505, 17, 28, 28, 1.25],
  ],
  // Row 1: Number row + Backspace + Home (15 keys)
  [
    [16, 1, 53, 'Backquote', '` ~', '`', '', 100, 53, 27, 27, 0],
    [17, 9, 30, 'Digit1', '1 !', '1', '', 129, 54, 27, 26, 0],
    [18, 17, 31, 'Digit2', '2 @', '2', '', 158, 54, 27, 26, 0],
    [19, 25, 32, 'Digit3', '3 #', '3', '', 187, 54, 27, 26, 0],
    [20, 33, 33, 'Digit4', '4 $', '4', '', 216, 54, 27, 26, 0],
    [21, 41, 34, 'Digit5', '5 %', '5', '', 245, 54, 27, 26, 0],
    [22, 49, 35, 'Digit6', '6 ^', '6', '', 274, 54, 27, 26, 0],
    [23, 57, 36, 'Digit7', '7 &', '7', '', 303, 54, 27, 26, 0],
    [24, 65, 37, 'Digit8', '8 *', '8', '', 332, 54, 27, 26, 0],
    [25, 73, 38, 'Digit9', '9 (', '9', '', 361, 54, 26, 26, 0],
    [26, 81, 39, 'Digit0', '0 )', '0', '', 390, 54, 26, 26, 0],
    [27, 89, 45, 'Minus', 'ˉ -', '-', '', 419, 54, 26, 26, 0],
    [28, 97, 46, 'Equal', '= +', '+', '', 448, 54, 26, 26, 0],
    [92, 105, 42, 'Backspace', 'Backspace', 'BackSpace', 'w-30', 476, 54, 56, 26, 0.5],
    [104, 121, 74, 'Home', 'Home', 'Home', '', 547, 53, 27, 27, 0],
  ],
  // Row 2: Top alpha row + PgUp (15 keys)
  [
    [32, 2, 43, 'Tab', 'Tab', 'Tab', 'w-22', 100, 82, 42, 27, 0],
    [33, 10, 20, 'KeyQ', 'Q', 'Q', '', 143, 82, 27, 27, 0],
    [34, 18, 26, 'KeyW', 'W', 'W', '', 172, 82, 27, 27, 0],
    [35, 26, 8, 'KeyE', 'E', 'E', '', 201, 82, 27, 27, 0],
    [36, 34, 21, 'KeyR', 'R', 'R', '', 230, 82, 27, 27, 0],
    [37, 42, 23, 'KeyT', 'T', 'T', '', 259, 82, 27, 27, 0],
    [38, 50, 28, 'KeyY', 'Y', 'Y', '', 288, 82, 27, 27, 0],
    [39, 58, 24, 'KeyU', 'U', 'U', '', 317, 82, 27, 27, 0],
    [40, 66, 12, 'KeyI', 'I', 'I', '', 346, 82, 27, 27, 0],
    [41, 74, 18, 'KeyO', 'O', 'O', '', 375, 82, 27, 27, 0],
    [42, 82, 19, 'KeyP', 'P', 'P', '', 404, 82, 27, 27, 0],
    [43, 90, 47, 'BracketLeft', '[ {', '[', '', 433, 82, 27, 27, 0],
    [44, 98, 48, 'BracketRight', '] }', ']', '', 462, 82, 27, 27, 0],
    [60, 106, 49, 'Backslash', '\\ | ', '\\', 'w-23', 491, 82, 41, 27, 0.5],
    [105, 122, 75, 'PageUp', 'PgUp', 'PageUp', '', 547, 82, 27, 27, 0],
  ],
  // Row 3: Home row + PgDn (14 keys)
  [
    [48, 3, 57, 'CapsLock', 'Caps', 'CapsLock', 'w-27', 100, 111, 49, 27, 0],
    [49, 11, 4, 'KeyA', 'A', 'A', '', 150, 111, 28, 27, 0],
    [50, 19, 22, 'KeyS', 'S', 'S', '', 179, 111, 28, 27, 0],
    [51, 27, 7, 'KeyD', 'D', 'D', '', 208, 111, 28, 27, 0],
    [52, 35, 9, 'KeyF', 'F', 'F', '', 237, 111, 28, 27, 0],
    [53, 43, 10, 'KeyG', 'G', 'G', '', 266, 111, 28, 27, 0],
    [54, 51, 11, 'KeyH', 'H', 'H', '', 295, 111, 28, 27, 0],
    [55, 59, 13, 'KeyJ', 'J', 'J', '', 324, 111, 28, 27, 0],
    [56, 67, 14, 'KeyK', 'K', 'K', '', 353, 111, 28, 27, 0],
    [57, 75, 15, 'KeyL', 'L', 'L', '', 382, 111, 28, 27, 0],
    [58, 83, 51, 'Semicolon', '; :', ';', '', 411, 111, 28, 27, 0],
    [59, 91, 52, 'Quote', '\' "', '\'', '', 440, 111, 28, 27, 0],
    [76, 107, 40, 'Enter', 'Enter', 'Enter', 'w-33', 469, 111, 63, 27, 0.5],
    [108, 115, 78, 'PageDown', 'PgDn', 'PageDown', '', 547, 111, 27, 27, 0],
  ],
  // Row 4: Bottom alpha row + Up + End (14 keys)
  [
    [64, 4, 225, 'ShiftLeft', 'L-Shift', 'Shift', 'w-34', 100, 140, 63, 27, 0],
    [65, 20, 29, 'KeyZ', 'Z', 'Z', '', 165, 140, 27, 27, 0],
    [66, 28, 27, 'KeyX', 'X', 'X', '', 194, 140, 27, 27, 0],
    [67, 36, 6, 'KeyC', 'C', 'C', '', 223, 140, 27, 27, 0],
    [68, 44, 25, 'KeyV', 'V', 'V', '', 252, 140, 27, 27, 0],
    [69, 52, 5, 'KeyB', 'B', 'B', '', 281, 140, 27, 27, 0],
    [70, 60, 17, 'KeyN', 'N', 'N', '', 310, 140, 27, 27, 0],
    [71, 68, 16, 'KeyM', 'M', 'M', '', 339, 140, 27, 27, 0],
    [72, 76, 54, 'Comma', ', <', ',', '', 368, 140, 27, 27, 0],
    [73, 84, 55, 'Period', '. >', '.', '', 397, 140, 27, 27, 0],
    [74, 92, 56, 'Slash', '/ ?', '/', '', 426, 140, 27, 27, 0],
    [75, 108, 229, 'ShiftRight', 'R-Shift', 'Rightshift', 'w-25', 454, 140, 49, 27, 0.25],
    [90, 116, 82, 'ArrowUp', '↑', 'Up', '', 512, 147, 26, 26, 0.25],
    [107, 123, 77, 'End', 'End', 'End', '', 547, 140, 27, 27, 0],
  ],
  // Row 5: Bottom modifier row + Spacebar + Left/Down/Right (10 keys)
  [
    [80, 5, 224, 'ControlLeft', 'L-Ctrl', 'Ctrl', '', 100, 170, 34, 26, 0],
    [81, 13, 227, 'MetaLeft', 'L-Win', 'Win', '', 136, 170, 34, 26, 0],
    [82, 21, 226, 'AltLeft', 'L-Alt', 'Alt', '', 172, 170, 35, 26, 0],
    [83, 45, 44, 'Space', 'Spacebar', 'Space', 'flex-1', 208, 170, 179, 26, 0],
    [84, 77, 230, 'AltRight', 'R-Alt', 'Right Alt', '', 389, 170, 28, 26, 0],
    [85, 85, 0, '-1', 'Fn', 'Fn', '', 418, 170, 28, 26, 0],
    [87, 93, 228, 'ControlRight', 'R-Ctrl', 'Right Ctrl', 'mr-5', 447, 170, 28, 26, 0.25],
    [88, 109, 80, 'ArrowLeft', '←', 'Left', '', 483, 176, 26, 26, 0],
    [89, 117, 81, 'ArrowDown', '↓', 'Down', '', 512, 176, 26, 26, 0],
    [91, 125, 79, 'ArrowRight', '→', 'Right', '', 541, 176, 26, 26, 0],
  ],
]

export function getCssWidthUnits(className: string, row: number, col: number): number {
  if (WIDTH_BY_CLASS[className]) return WIDTH_BY_CLASS[className]
  // Bottom-left 3 modifiers are physically 1.25u on the 75% ANSI chassis.
  if (row === 5 && col <= 2) return 1.25
  return 1
}

export function maxKeyTone(value: number, label: string): KeyTone {
  if (AK820MAX_ACCENT_SLOTS.has(value)) return 'accent'
  return MOD_LABELS.has(label) ? 'mod' : 'alpha'
}

export const AK820MAX_ROWS: readonly (readonly Ak820MaxKeyDef[])[] = RAW_KEY_ROWS.map((row, r) =>
  row.map(([value, legacyId, keyCode, key, name, label, className, x, y, w, h, gapAfterU], c) => ({
    id: value,
    value,
    legacyId,
    name,
    label,
    keyCode,
    key,
    className,
    row: r,
    col: c,
    u: getCssWidthUnits(className, r, c),
    gapAfterU,
    x,
    y,
    w,
    h,
    tone: maxKeyTone(value, label),
    isSpace: value === AK820MAX_SPACE_SLOT,
    isHoming: key === 'KeyF' || key === 'KeyJ',
  })),
)

export const AK820MAX_KEY_LAYOUT: readonly Ak820MaxKeyDef[] = AK820MAX_ROWS.flat()

const BY_SLOT = new Map<number, Ak820MaxKeyDef>(AK820MAX_KEY_LAYOUT.map(k => [k.value, k]))
const BY_LEGACY_ID = new Map<number, Ak820MaxKeyDef>(AK820MAX_KEY_LAYOUT.map(k => [k.legacyId, k]))
const BY_LABEL = new Map<string, Ak820MaxKeyDef>(AK820MAX_KEY_LAYOUT.map(k => [k.label, k]))
const BY_CODE = new Map<string, Ak820MaxKeyDef>(
  AK820MAX_KEY_LAYOUT.filter(k => k.key !== '-1').map(k => [k.key, k]),
)
const BY_HID = new Map<number, Ak820MaxKeyDef>(
  AK820MAX_KEY_LAYOUT.filter(k => k.keyCode > 0).map(k => [k.keyCode, k]),
)

export function getMaxKeyBySlot(slot: number): Ak820MaxKeyDef | undefined {
  return BY_SLOT.get(slot)
}

export function getMaxKeyByLegacyId(legacyId: number): Ak820MaxKeyDef | undefined {
  return BY_LEGACY_ID.get(legacyId)
}

export function getMaxKeyByCode(code: string): Ak820MaxKeyDef | undefined {
  return BY_CODE.get(code)
}

export function getMaxKeyByHidUsage(keyCode: number): Ak820MaxKeyDef | undefined {
  return BY_HID.get(keyCode)
}

export function maxSlotFromLegacyId(legacyId: number): number | undefined {
  return BY_LEGACY_ID.get(legacyId)?.value
}

export function legacyIdFromMaxSlot(slot: number): number | undefined {
  return BY_SLOT.get(slot)?.legacyId
}

/**
 * Resolve a KeyDef emitted by BoardRender (whether BoardRender is iterating
 * legacy src/lib/keymap.ts IDs or AK820MAX_KEY_LAYOUT IDs) to its Ak820MaxKeyDef.
 * Uses label lookup / explicit `value` property first because 64 numeric slots
 * overlap between the column-major legacy table and the row-major MAX HE table.
 */
export function resolveBoardKey(boardKey: KeyDef): Ak820MaxKeyDef | undefined {
  if ('value' in boardKey && typeof (boardKey as Partial<Ak820MaxKeyDef>).value === 'number') {
    return BY_SLOT.get((boardKey as Ak820MaxKeyDef).value)
  }
  return BY_LABEL.get(boardKey.label) ?? BY_LEGACY_ID.get(boardKey.id)
}

/**
 * Project AK820MAX_KEY_LAYOUT to plain KeyDef[] (`id = value`) for components
 * expecting the BoardRender KeyDef shape.
 */
export function toBoardKeyDefs(): KeyDef[] {
  return AK820MAX_KEY_LAYOUT.map(({ id, label, x, y, w, h }) => ({ id, label, x, y, w, h }))
}

/**
 * Wrap an overlay callback keyed by Ak820MaxKeyDef so it works seamlessly with
 * BoardRender regardless of whether BoardRender passes legacy or MAX KeyDefs.
 */
export function adaptOverlayForBoardRender(
  overlayForMaxKey: (key: Ak820MaxKeyDef) => KeyOverlay | undefined,
): (boardKey: KeyDef) => KeyOverlay | undefined {
  return boardKey => {
    const resolved = resolveBoardKey(boardKey)
    return resolved ? overlayForMaxKey(resolved) : undefined
  }
}

/**
 * Wrap a click handler expecting Ak820MaxKeyDef so it receives the exact MAX HE
 * key definition when attached to BoardRender's `onKeyClick`.
 */
export function adaptKeyClickForBoardRender(
  onMaxKeyClick: (key: Ak820MaxKeyDef) => void,
): (boardKey: KeyDef) => void {
  return boardKey => {
    const resolved = resolveBoardKey(boardKey)
    if (resolved) onMaxKeyClick(resolved)
  }
}

/**
 * Parse a raw `profile.keyList` 2D array from an exported AJAZZ JSON backup
 * (e.g. keyboard_default.json / keyboard_game.json) into Ak820MaxKeyDef rows,
 * preserving firmware slot `value`, HID `keyCode`, `KeyboardEvent.code`, and
 * matching chassis coordinates where known.
 */
export function parseKeyListJson(keyList: readonly (readonly Ak820MaxRawKey[])[]): Ak820MaxKeyDef[][] {
  return keyList.map((row, r) =>
    row.map((raw, c) => {
      const known =
        BY_SLOT.get(raw.value) ??
        (raw.key !== '-1' ? BY_CODE.get(raw.key) : undefined) ??
        AK820MAX_ROWS[r]?.[c]
      const label = known?.label ?? raw.name.trim()
      return {
        id: raw.value,
        value: raw.value,
        legacyId: known?.legacyId ?? raw.value,
        name: raw.name,
        label,
        keyCode: raw.keyCode,
        key: raw.key,
        className: raw.className,
        row: r,
        col: c,
        u: getCssWidthUnits(raw.className, r, c),
        gapAfterU: known?.gapAfterU ?? 0,
        x: known?.x ?? 100 + c * 29,
        y: known?.y ?? 18 + r * 30,
        w: known?.w ?? 27,
        h: known?.h ?? 27,
        tone: maxKeyTone(raw.value, label),
        isSpace: raw.value === AK820MAX_SPACE_SLOT,
        isHoming: raw.key === 'KeyF' || raw.key === 'KeyJ',
      }
    }),
  )
}
