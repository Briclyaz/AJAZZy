// Byte-exact checks against live vendor-app traffic captured with a WriteFile hook,
// plus golden HFD (AK820 MAX ULTRA HE) protocol tests against real backups.
// Run: node scripts/check-protocol.ts
import assert from 'node:assert/strict'
import fs from 'node:fs'
import {
  buildLightingPackets, buildKeymapPackets, buildCustomColorPackets, defaultKeymap, hexDump, LED_COUNT,
  buildMacroPackets, textToMacro, buildReadPacket, buildKeyboardOptionsPackets, readKeyboardOptions, cleanProfiles,
  resolveProtocolFamily, buildApplyPackets,
} from '../src/lib/protocol.ts'
import {
  HFD_CMD,
  HFD_DONGLE_PIDS,
  HFD_RESET_SUBCMD,
  HFD_VID,
  HFD_WIRED_PIDS,
  buildHfd24gLiveRgb32Packets,
  buildHfd24gLiveRgb64Packets,
  buildHfdCalibrationPollV2Batch,
  buildHfdFactoryResetPacket,
  buildHfdGetDeviceInfoPackets,
  buildHfdReadPackets,
  buildHfdSetLedEffectPackets,
  buildHfdSetMacroPackets,
  buildHfdSetProfilePacket,
  decodeHfdKeyBinding,
  decodeHfdKeymap,
  decodeLockMask,
  encodeHfdCustomLedData,
  encodeHfdDeviceInfo,
  encodeHfdDks,
  encodeHfdGameMode,
  encodeHfdKeyBinding,
  encodeHfdKeymap,
  encodeHfdLedEffect,
  encodeHfdMacros,
  encodeHfdMagneticRT,
  encodeLockMask,
  exportOfficialBackupJson,
  getConnectType,
  hfdReportRateToHz,
  hzToHfdReportRate,
  packRgb565BE,
  parseHfdAsyncEvent,
  parseHfdCalibrationPollV2Reply,
  parseHfdCustomLedData,
  parseHfdDeviceInfo,
  parseHfdDks,
  parseHfdGameMode,
  parseHfdLedEffect,
  parseHfdMacrosCombined,
  parseHfdMagneticRT,
  parseHfdResponseFrame,
  parseHfdTravelReportV1,
  parseOfficialBackupJson,
  unpackHfd24gLiveRgb32,
  unpackHfd24gLiveRgb64,
  verifyHfdSetProfileReply,
} from '../src/lib/hfdProtocol.ts'
import { computeOutputPacketSize, MockController, pickVendorDevice, type DeviceController } from '../src/lib/device.ts'
import { readHfdDeviceInfo, readHfdMacros, sendHfdTransaction, writeHfdGameMode } from '../src/lib/hooks.ts'
import { buildReport } from '../src/lib/report.ts'
import { cleanHeProfiles, defaultSettings, heProfileStore, settingsStore } from '../src/lib/store.ts'
import type {
  HfdDksEntry,
  HfdKeyBinding,
  HfdMacro,
  LightingState,
  PacketLogEntry,
} from '../src/lib/types.ts'

const pad = (s: string) => {
  const b = s.trim().split(/\s+/)
  return [...b, ...Array(64 - b.length).fill('00')].join(' ')
}
const BLOCK_TAIL = '00 00 00 00 00 00 00 00 00 00 00 FF 00 00 00 00 02'
const light = (o: Partial<LightingState>): LightingState =>
  ({ mode: 1, brightness: 3, speed: 4, r: 0, g: 0, b: 0, direction: 0, rainbow: false, ...o })
const cmd = (o: Partial<LightingState>) => hexDump(buildLightingPackets(light(o))[1])

// Lighting block: WR98 (session 1), WR104 / WR193 (session 2)
const [begin, , end] = buildLightingPackets(light({}))
assert.equal(hexDump(begin), pad('04 01 00 01'))
assert.equal(hexDump(end), pad('04 02 00 02'))
assert.equal(cmd({ r: 0xff, g: 0xf0, b: 0x05 }),
  pad('04 20 03 06 1D 00 00 00 00 01 03 04 00 00 FF F0 05 ' + BLOCK_TAIL))
assert.equal(cmd({ mode: 2, brightness: 1, speed: 2, direction: 1, r: 0xff }),
  pad('04 29 02 06 1D 00 00 00 00 02 01 02 01 00 FF 00 00 ' + BLOCK_TAIL), 'direction → data[4]')
assert.equal(cmd({ mode: 2, brightness: 1, speed: 2, rainbow: true, r: 0xff }),
  pad('04 29 02 06 1D 00 00 00 00 02 01 02 00 01 FF 00 00 ' + BLOCK_TAIL), 'random color → data[5]')

// Keymap: sync, begin, 7 chunks, end. Chunk 0 is the vendor's WR3703 verbatim.
const km = buildKeymapPackets(defaultKeymap())
assert.equal(km.length, 10)
assert.equal(hexDump(km[0]), pad('04 25 00 03 22'))
assert.equal(hexDump(km[2]), pad(
  '04 EA 07 09 38 00 00 00 20 00 29 20 00 35 20 00 2B 20 00 39 20 02 00 20 01 00 20 00 53 D0 A2 01 ' +
  '20 00 3A 20 00 1E 20 00 14 20 00 04 20 00 64 20 08 00 20 00 54 D0 A2 02 20 00 3B 20 00 1F 20 00'))
// Last chunk: the vendor leaves stale bytes after its 0x30 data bytes; compare the header and data only.
assert.equal(hexDump(km[8]).slice(9, 3 * (8 + 0x30)), pad(
  '04 D0 08 09 30 50 01 00 20 00 47 20 00 49 20 00 4C 20 00 4E 20 00 52 20 00 51 20 00 63 20 00 00 ' +
  '20 00 48 20 00 4A 20 00 4B 20 00 4D 20 00 59 20 00 4F 20 00 58 20 00 00').slice(9, 3 * (8 + 0x30)))

// Per-key: Esc (LED 0) blue lands at offset 0x400, as in the vendor's percustom_blue_esc write.
const buf = new Uint8Array(LED_COUNT * 3)
buf.set([0x31, 0x53, 0xff], 0)
const pk = buildCustomColorPackets(buf)
assert.equal(pk.length, 9)
assert.equal(hexDump(pk[1]).slice(0, 3 * 11 - 1), '04 CA 01 0B 38 00 04 00 31 53 FF')
assert.equal(hexDump(pk[7]).slice(9, 3 * 7 - 1), '0B 30 50 05')

// Macro: vendor upload of macro_2 (X/Y/Z, log marker macro3_assign). Bytes 6..15 and
// 20..21 of the block are stale memory in the vendor app, so they (and the checksum) are skipped.
const VENDOR_MACRO = '04 52 07 15 2E 00 00 00 AA 55 2E 00 01 00 59 04 48 3D 59 04 01 00 5A 74 12 00 06 00 19 00 ' +
  '1F 00 8A 1B 68 01 0A 1B 2F 00 8A 1C 67 01 0A 1C 1F 00 8A 1D 00 00 0A 1D'
const ev = (usage: number, down: boolean, delay: number) => ({ usage, down, delay })
const mp = buildMacroPackets([
  ev(0x1b, true, 31), ev(0x1b, false, 360), ev(0x1c, true, 47), ev(0x1c, false, 359), ev(0x1d, true, 31), ev(0x1d, false, 0),
])
assert.equal(mp.length, 4)
assert.equal(hexDump(mp[0]), pad('04 25 00 03 22'))
const ours = hexDump(mp[2]).split(' '), theirs = pad(VENDOR_MACRO).split(' ')
const junk = (i: number) => i === 1 || i === 2 || (i >= 8 + 6 && i < 8 + 16) || i === 8 + 20 || i === 8 + 21
theirs.forEach((b, i) => { if (!junk(i)) assert.equal(ours[i], b, `macro byte ${i}`) })
assert.deepEqual(textToMacro('ab').map(e => [e.usage, e.down]), [[4, true], [4, false], [5, true], [5, false]])

// Read-modify-write. BLOCK is the keyboard's reply to `05 1d` (read 2026-11-19).
const BLOCK = Uint8Array.from(
  '00 06 04 03 00 00 FF 72 00 00 00 00 00 00 00 00 00 00 00 00 FF 00 00 00 00 02 00 00 00'.split(' '), h => parseInt(h, 16))
assert.equal(hexDump(buildReadPacket(0x05, 0x1d)), pad('04 22 00 05 1D'))
assert.deepEqual(readKeyboardOptions(BLOCK), { wasdSwap: false, winLock: false, pollingRate: 0 })
// Vendor WR108: report rate 500 Hz → only data[22] changes.
assert.equal(hexDump(buildKeyboardOptionsPackets(BLOCK, { wasdSwap: false, winLock: false, pollingRate: 1 })[1]),
  pad('04 A3 02 06 1D 00 00 00 00 06 04 03 00 00 FF 72 00 00 00 00 00 00 00 00 00 00 00 00 FF 00 01 00 00 02'))
// A lighting write on top of a block with Win lock on keeps it on.
const locked = BLOCK.slice(); locked[21] = 1
assert.equal(buildLightingPackets(light({}), locked)[1][8 + 21], 1, 'lighting write must preserve Win lock')

// Saved/imported profiles: junk dropped, values clamped, never a crash.
assert.deepEqual(cleanProfiles('nope'), [])
assert.deepEqual(cleanProfiles([null, 'x', {}, { name: '  ' }]), [])
assert.deepEqual(cleanProfiles([{ name: ' A ', b: 300, brightness: 9, direction: 7, rainbow: 'yes' }]),
  [{ name: 'A', mode: 6, r: 255, g: 255, b: 255, brightness: 4, speed: 2, direction: 3, rainbow: false }])

assert.equal(cleanProfiles(Array.from({ length: 500 }, (_, i) => ({ name: 'p' + i }))).length, 200, 'import capped')

console.log('protocol ok: EVision lighting, keymap, per-key, macro and options match vendor captures')

// =====================================================================
// HFD (AK820 MAX ULTRA HE) GOLDEN PROTOCOL TESTS
// =====================================================================

// 1. Protocol family resolution & transport IDs
assert.equal(resolveProtocolFamily('auto', 0x320f, 0x505b), 'evision')
assert.equal(resolveProtocolFamily('auto', 0x0c45, 0x1007, 0xff1c), 'evision')
assert.equal(resolveProtocolFamily('auto', 0x0c45, 0x8009), 'sonix')
assert.equal(resolveProtocolFamily('auto', undefined, undefined), 'evision')
for (const pid of [...HFD_WIRED_PIDS, ...HFD_DONGLE_PIDS]) {
  assert.equal(resolveProtocolFamily('auto', HFD_VID, pid), 'hfd', `PID 0x${pid.toString(16)} -> hfd`)
}
assert.equal(resolveProtocolFamily('auto', HFD_VID, 0x9999, 0xff80), 'hfd', 'HFD usagePage fallback')
assert.equal(resolveProtocolFamily('hfd', 0x320f, 0x505b), 'hfd', 'explicit hfd override')
assert.equal(getConnectType(HFD_VID, 0xfefc), '2.4g')
assert.equal(getConnectType(HFD_VID, 0xfefd), '2.4g')
assert.equal(getConnectType(HFD_VID, 0xfefe), '2.4g')
assert.equal(getConnectType(HFD_VID, 0x8033), 'usb')

// 2. WebHID interface selection (ignore MI_03 0xFF70, pick MI_02 0xFF80) & packetSize calculation
const fakeDongleDevices = [
  {
    vendorId: 0x0c45,
    productId: 0xfefc,
    collections: [{ usagePage: 0x0001, usage: 0x0006, outputReports: [{ reportId: 1, items: [{ reportSize: 8, reportCount: 1 }] }] }],
  },
  {
    vendorId: 0x0c45,
    productId: 0xfefc,
    collections: [{ usagePage: 0xff70, usage: 0x0071, outputReports: [{ reportId: 0, items: [{ isRange: false, reportSize: 8, reportCount: 64 }] }] }],
  },
  {
    vendorId: 0x0c45,
    productId: 0xfefc,
    collections: [{
      usagePage: 0xff80,
      usage: 0x0001,
      outputReports: [{ reportId: 0, items: [{ isRange: true, usageMinimum: 0x0000, usageMaximum: 0x001f, reportSize: 8, reportCount: 1 }] }],
    }],
  },
] as unknown as HIDDevice[]
const picked = pickVendorDevice(fakeDongleDevices)
assert.equal(picked.matched, true)
assert.equal(picked.collection?.usagePage, 0xff80, '0xFF80 must win over 0xFF70')
assert.equal(computeOutputPacketSize(picked.collection, 64), 32, 'ranged 0x0000..0x001F with reportCount=1 -> 32B')
assert.equal(
  computeOutputPacketSize({
    outputReports: [{ reportId: 0, items: [{ isRange: true, usageMinimum: 0, usageMaximum: 0x1f, reportSize: 8, reportCount: 32 }] }],
  } as unknown as HIDCollectionInfo),
  32,
  'ranged 0x0000..0x001F with reportCount=32 -> 32B',
)
assert.equal(
  computeOutputPacketSize({
    outputReports: [{ reportId: 0, items: [{ isRange: false, reportSize: 8, reportCount: 64 }] }],
  } as unknown as HIDCollectionInfo),
  64,
  'USB-C 64B collection -> 64B',
)

// 3. Frame chunking (0xAA outbound, 0x55 inbound, lastPacketFlag)
const diPackets32 = buildHfdGetDeviceInfoPackets(32)
assert.equal(diPackets32.length, 2)
assert.equal(hexDump(diPackets32[0].subarray(0, 8)), 'AA 10 18 00 00 00 00 00')
assert.equal(hexDump(diPackets32[1].subarray(0, 8)), 'AA 10 18 18 00 00 01 00')
const parsedSampleResp = parseHfdResponseFrame(Uint8Array.from([0x55, 0x10, 0x18, 0x18, 0x00, 0x00, 0x01, 0x00, 0xaa, 0xbb]))
assert.equal(parsedSampleResp?.cmd, 0x10)
assert.equal(parsedSampleResp?.addr, 24)
assert.equal(parsedSampleResp?.payload.length, 2)
assert.equal(parseHfdResponseFrame(Uint8Array.from([0xaa, 0x10, 0, 0, 0, 0, 0, 0])), null)
const diPackets64 = buildHfdGetDeviceInfoPackets(64)
assert.equal(diPackets64.length, 1)
assert.equal(hexDump(diPackets64[0].subarray(0, 8)), 'AA 10 30 00 00 00 01 00')
const keyReadPackets32 = buildHfdReadPackets(HFD_CMD.GET_KEY, 512, { packetSize: 32 })
assert.equal(keyReadPackets32.length, 22)
assert.equal(keyReadPackets32[20][6], 0)
assert.equal(keyReadPackets32[21][2], 8)
assert.equal(keyReadPackets32[21][6], 1)

// Factory reset & profile switch
assert.equal(hexDump(buildHfdFactoryResetPacket(HFD_RESET_SUBCMD.CLEAR_CALIBRATION, 32).subarray(0, 8)), 'AA 0F 05 00 00 00 00 00')
assert.equal(hexDump(buildHfdFactoryResetPacket(HFD_RESET_SUBCMD.ALL, 32).subarray(0, 8)), 'AA 0F FF 00 00 00 00 00')
const setProfPkt = buildHfdSetProfilePacket(2, 32, false)
assert.equal(hexDump(setProfPkt.subarray(0, 4)), 'AA 90 03 00')
assert.equal(verifyHfdSetProfileReply(Uint8Array.from([0x55, 0x90, 0x03]), 2, false), true)
assert.equal(verifyHfdSetProfileReply(Uint8Array.from([0x55, 0x90, 0x02]), 2, false), false)

// 4. Official Backup JSON golden parsing & round-trip (keyboard_default.json & keyboard_game.json)
const defaultJsonRaw = JSON.parse(fs.readFileSync('f:/PC/Backups/keyboard_default.json', 'utf8'))
const gameJsonRaw = JSON.parse(fs.readFileSync('f:/PC/Backups/keyboard_game.json', 'utf8'))

const parsedDefault = parseOfficialBackupJson(defaultJsonRaw)
assert.equal(parsedDefault.name, 'default')
assert.equal(parsedDefault.deviceInfo?.vid, 0x0c45)
assert.equal(parsedDefault.deviceInfo?.pid, 0x8033)
assert.equal(parsedDefault.deviceInfo?.version, '1.31')
assert.equal(parsedDefault.deviceInfo?.rtPrecision, 0)
assert.equal(parsedDefault.gameMode.reportRate, 5)
assert.equal(hfdReportRateToHz(parsedDefault.gameMode.reportRate), 4000)
assert.equal(hzToHfdReportRate(8000), 6)
assert.equal(parsedDefault.lighting.mode, 11)
assert.equal(parsedDefault.lighting.brightness, 5)
assert.equal(parsedDefault.customLeds.length, 128)
assert.equal(Object.keys(parsedDefault.keymap).length, 0)
assert.equal(parsedDefault.magneticAxisRT[33].triggerKeyStroke, 0)
assert.deepEqual(exportOfficialBackupJson(parsedDefault), defaultJsonRaw, 'keyboard_default.json round-trip must be exact')

const parsedGame = parseOfficialBackupJson(gameJsonRaw)
assert.equal(parsedGame.name, 'game')
assert.equal(parsedGame.lighting.mode, 2)
assert.equal(parsedGame.lighting.brightness, 3)
assert.equal(parsedGame.keymap[104]?.value, 70, 'Home -> Print (70)')
assert.equal(parsedGame.keymap[60]?.value, 49, '\\ | -> 49')
assert.equal(parsedGame.keymap[81]?.value, 227, 'L-Win -> 227')
assert.equal(parsedGame.keymap[81]?.param1, 8, 'L-Win param1 -> 8')
assert.equal(parsedGame.keymap[82]?.value, 226, 'L-Alt -> 226')
assert.equal(parsedGame.magneticAxisRT[0].triggerKeyStroke, 1.1)
assert.equal(parsedGame.magneticAxisRT[0].pressRT, 0)
for (const rtSlot of [33, 34, 35, 36, 49, 50, 51, 52]) {
  assert.deepEqual(parsedGame.magneticAxisRT[rtSlot], {
    axisType: 0,
    isWholeFast: false,
    isRampageMode: false,
    triggerKeyStroke: 1.1,
    pressRT: 0.3,
    releaseRT: 0.3,
  }, `QWER/ASDF RT slot ${rtSlot}`)
}
assert.equal(parsedGame.magneticAxisRT[13].triggerKeyStroke, 0, 'unpopulated slot untouched')
assert.deepEqual(exportOfficialBackupJson(parsedGame), gameJsonRaw, 'keyboard_game.json round-trip must be exact')

// 5. DeviceInfo (0x10) wire encode/decode
const encodedDi = encodeHfdDeviceInfo({ ...parsedDefault.deviceInfo!, maxProfile: 4, externalVersion: '1.08' })
assert.equal(encodedDi[8], 0x31)
assert.equal(encodedDi[9], 0x01)
const decodedDi = parseHfdDeviceInfo(encodedDi)!
assert.equal(decodedDi.vid, 3141)
assert.equal(decodedDi.pid, 32819)
assert.equal(decodedDi.version, '1.31')
assert.equal(decodedDi.macroSpaceSize, 512)
assert.equal(decodedDi.maxProfile, 4)
assert.equal(decodedDi.externalVersion, '1.08')

// 6. GameMode (0x11 / 0x21) wire encode/decode
const gmSample = {
  ...parsedDefault.gameMode,
  gameMode: encodeLockMask({ isDisableWinKey: true, isDisableAltTab: true, isDisableAltF4: true }),
  topDeadZone: 0.25,
  bottomDeadZone: 0.35,
  reportRate: 6, // 8000 Hz
  wirelessReportRate: 4000,
  nkroSwitch: 1,
  pushButtonMode: 2,
  officeMode: 3,
  lightPositionControl: 2,
}
const gmWire = encodeHfdGameMode(gmSample)
assert.equal(gmWire[1], 7)
assert.equal(gmWire[5], 6)
assert.equal(gmWire[8], 25)
assert.equal(gmWire[9], 35)
assert.equal(gmWire[11], 1)
assert.equal(gmWire[14], 1)
assert.equal(gmWire[16], 2)
assert.equal(gmWire[17], 1)
assert.equal(gmWire[18] | (gmWire[19] << 8), 4000)
assert.equal(gmWire[23], 3)
assert.equal(gmWire[24], 2)
const gmParsed = parseHfdGameMode(gmWire)!
assert.deepEqual(decodeLockMask(gmParsed.gameMode), {
  isDisableWinKey: true,
  isDisableAltTab: true,
  isDisableAltF4: true,
})
assert.equal(gmParsed.topDeadZone, 0.25)
assert.equal(gmParsed.bottomDeadZone, 0.35)
assert.equal(gmParsed.reportRate, 6)
assert.equal(gmParsed.wirelessReportRate, 4000)

// 7. LED Effect (0x13 / 0x23) & Custom LEDs (0x14 / 0x24)
const ledPkt = buildHfdSetLedEffectPackets(parsedDefault.lighting, 32)
assert.equal(ledPkt.length, 1)
assert.equal(ledPkt[0][8 + 0], 11)
assert.equal(ledPkt[0][8 + 4], 0xff, 'driverSetting=0xFF on SET_LED_EFFECT')
assert.equal(ledPkt[0][8 + 9], 5)
assert.equal(ledPkt[0][8 + 14], 0xaa, 'checkCodeL=0xAA')
assert.equal(ledPkt[0][8 + 15], 0x55, 'checkCodeH=0x55')
const ledRaw = encodeHfdLedEffect(parsedGame.lighting, false)
assert.equal(parseHfdLedEffect(ledRaw)?.mode, 2)
assert.equal(parseHfdLedEffect(ledRaw)?.brightness, 3)

const customLeds = parsedDefault.customLeds.slice()
customLeds[83] = { ledId: 83, red: 0x31, green: 0x53, blue: 0xff }
const customWire = encodeHfdCustomLedData(customLeds)
assert.equal(customWire.length, 512)
assert.deepEqual(parseHfdCustomLedData(customWire)[83], { ledId: 83, red: 0x31, green: 0x53, blue: 0xff })

// 8. Keymap: keyboard_game.json MY() detail + ALL 16 pageTypes round-trip
assert.deepEqual(encodeHfdKeyBinding(parsedGame.keymap[81]), [2, 0, 227, 0], 'MY() clears param1 on KEYBOARD outbound')
assert.deepEqual(decodeHfdKeyBinding([2, 8, 227, 0]), {
  page: 'KEYBOARD',
  pageCode: 2,
  value: 227,
  keyCode: 227,
  param1: 8,
})

const allPageCases: HfdKeyBinding[] = [
  { page: 'MOUSE', mouseType: 1, mouseValue: 4 },
  { page: 'KEYBOARD', keyCode: 70 },
  { page: 'CONSUMER_KEY', value: 0x00e9 },
  { page: 'MACRO', macroId: 3, macroMode: 1, param3: 0 },
  { page: 'CB', mod1: 224, mod2: 225, keyCode: 4 },
  { page: 'DKS', dksIndex: 7 },
  { page: 'MT', tapKeyCode: 41, holdKeyCode: 224, holdTimeMs: 400 },
  { page: 'TGL', keyCode: 20 },
  { page: 'SOCD', socdMode: 3, key1: 4, key2: 7 },
  { page: 'RS', key1: 26, key2: 22 },
  { page: 'FUNC', funcId: 308 },
  { page: 'END', pressKeyCode: 4, releaseKeyCode: 5 },
  { page: 'MPT', stage1KeyCode: 4, stage2KeyCode: 5, stage3KeyCode: 6 },
  { page: 'GAMEPAD', gamepadType: 1, gamepadId: 2, gamepadParam: 3 },
  { page: 'FUNC_V2', keyType1: 4096, keyType2: 0x1234 },
  { page: 'FUNC_V2', keyType1: 28683, keyType2: 0x0001 },
]
const testMap: Record<number, HfdKeyBinding> = {}
allPageCases.forEach((b, idx) => { testMap[idx] = b })
const kmEncoded = encodeHfdKeymap(testMap)
assert.equal(kmEncoded.length, 512)
const kmDecoded = decodeHfdKeymap(kmEncoded)
assert.equal(kmDecoded[0].mouseType, 1)
assert.equal(kmDecoded[0].mouseValue, 4)
assert.equal(kmDecoded[2].value, 0x00e9)
assert.equal(kmDecoded[3].macroId, 3)
assert.equal(kmDecoded[4].mod1, 224)
assert.equal(kmDecoded[4].mod2, 225)
assert.equal(kmDecoded[4].keyCode, 4)
assert.equal(kmDecoded[5].dksIndex, 7)
assert.equal(kmDecoded[6].holdTimeMs, 400)
assert.equal(kmDecoded[7].keyCode, 20)
assert.equal(kmDecoded[8].socdMode, 3)
assert.equal(kmDecoded[8].key1, 4)
assert.equal(kmDecoded[8].key2, 7)
assert.equal(kmDecoded[9].key1, 26)
assert.equal(kmDecoded[10].funcId, 308)
assert.equal(kmDecoded[11].pressKeyCode, 4)
assert.equal(kmDecoded[11].releaseKeyCode, 5)
assert.equal(kmDecoded[12].stage3KeyCode, 6)
assert.equal(kmDecoded[13].gamepadType, 1)
assert.equal(kmDecoded[14].keyType1, 4096)
assert.equal(kmDecoded[14].keyType2, 0x1234)
assert.equal(kmDecoded[15].keyType1, 28683)

// 9. Magnetic Axis RT scaling across rtPrecision 0, 1, 2
const rtWire0 = encodeHfdMagneticRT(parsedGame.magneticAxisRT, 0)
assert.equal(hexDump(rtWire0.subarray(33 * 8, 33 * 8 + 8)), '00 00 6E 00 1E 00 1E 00', 'Q slot RT=0 (1.1/0.3/0.3)')
const rtParsed0 = parseHfdMagneticRT(rtWire0, 0)
assert.deepEqual(rtParsed0[33], parsedGame.magneticAxisRT[33])

const rtSampleHi = [{ axisType: 2, isWholeFast: true, isRampageMode: true, triggerKeyStroke: 1.25, pressRT: 0.015, releaseRT: 0.025 }]
const rtWire1 = encodeHfdMagneticRT(rtSampleHi, 1)
assert.equal(rtWire1[1], 0x03)
assert.equal(rtWire1[2] | (rtWire1[3] << 8), 125, 'rtPrecision=1 trig*100')
assert.equal(rtWire1[4] | (rtWire1[5] << 8), 15, 'rtPrecision=1 pressRT*1000')
assert.deepEqual(parseHfdMagneticRT(rtWire1, 1)[0], rtSampleHi[0])
const rtWire2 = encodeHfdMagneticRT(rtSampleHi, 2)
assert.equal(rtWire2[2] | (rtWire2[3] << 8), 1250, 'rtPrecision=2 trig*1000')
assert.deepEqual(parseHfdMagneticRT(rtWire2, 2)[0], rtSampleHi[0])

// 10. DKS (0x18 / 0x28)
const dksEntry: HfdDksEntry = {
  index: 2,
  makeValue1: 1.6,
  makeValue2: 3.0,
  breakValue1: 3.0,
  breakValue2: 1.6,
  actions: [4, 22, 0, 0],
  stageStates: [
    [1, 0, 0, 0],
    [2, 1, 0, 0],
    [0, 2, 0, 0],
    [0, 0, 0, 0],
  ],
}
const dksWire = encodeHfdDks([dksEntry])
assert.equal(dksWire.length, 1024)
assert.deepEqual(Array.from(dksWire.subarray(2 * 16, 2 * 16 + 16)), [16, 30, 30, 16, 0, 4, 0, 22, 0, 0, 0, 0, 0x01, 0x12, 0x20, 0x00])
const dksParsed = parseHfdDks(dksWire)
assert.equal(dksParsed.length, 1)
assert.equal(dksParsed[0].index, 2)
assert.equal(dksParsed[0].makeValue1, 1.6)
assert.deepEqual(dksParsed[0].stageStates, dksEntry.stageStates)

// 11. Macros (0x15 / 0x25)
const macros: HfdMacro[] = [{
  id: 0,
  name: 'M1',
  actions: [
    { delay: 25, keyCode: 0x04, isPress: true, actionType: 3 },
    { delay: 50, keyCode: 0x04, isPress: false, actionType: 3 },
    { delay: 10, keyCode: 0x01, isPress: true, actionType: 1 },
  ],
}]
const { directory, blobs } = encodeHfdMacros(macros)
assert.equal(directory[0] | (directory[1] << 8), 400)
assert.equal(blobs[0], 6) // 3 * 2
assert.equal(blobs[7], 0xb0) // keyboard press
assert.equal(blobs[11], 0x30) // keyboard release
assert.equal(blobs[15], 0x90) // mouse press
const decodedMacros = parseHfdMacrosCombined(directory, blobs)
assert.equal(decodedMacros.length, 1)
assert.deepEqual(decodedMacros[0].actions, macros[0].actions)
const macroPkts = buildHfdSetMacroPackets(macros, 32)
assert.equal(macroPkts.directoryPackets[macroPkts.directoryPackets.length - 1][6], 0, 'dir lastFlag=0 when blobs follow')
assert.equal(macroPkts.blobPackets[0][3] | (macroPkts.blobPackets[0][4] << 8), 400, 'blobs addrStart=400')
assert.equal(macroPkts.blobPackets[macroPkts.blobPackets.length - 1][6], 1, 'blobs lastFlag=1')

// 12. Live RGB & 2.4G Battery unpacker (0x37 32B & 0x3B 64B)
const rgb32Req = buildHfd24gLiveRgb32Packets(82)
assert.equal(rgb32Req.length, 6)
assert.equal(hexDump(rgb32Req[0].subarray(0, 4)), 'AA 37 00 00')
const [hi0, lo0] = packRgb565BE(0xf8, 0x40, 0x18)
const [hi1, lo1] = packRgb565BE(0x00, 0xfc, 0x00)
const reply37 = new Uint8Array(32)
reply37.set([0x55, 0x37, 0x00, 87, hi0, lo0, hi1, lo1])
const unpacked37 = unpackHfd24gLiveRgb32([reply37], [0, 1])
assert.equal(unpacked37.batteryLevel, 87)
assert.deepEqual(unpacked37.leds[0], { ledId: 0, red: 0xf8, green: 0x40, blue: 0x18 })
assert.deepEqual(unpacked37.leds[1], { ledId: 1, red: 0x00, green: 0xfc, blue: 0x00 })

const rgb64Req = buildHfd24gLiveRgb64Packets([0, 83])
assert.equal(rgb64Req[0][1], 0x3b)
const reply3b = new Uint8Array(64)
reply3b.set([0x55, 0x3b, 4, 0, 0, 92, 0, 0, hi0, lo0, hi1, lo1])
const unpacked3b = unpackHfd24gLiveRgb64([reply3b], [0, 83])
assert.equal(unpacked3b.batteryLevel, 92)
assert.equal(unpacked3b.leds[1].ledId, 83)
assert.equal(unpacked3b.leds[1].green, 0xfc)

// 13. Calibration V1/V2 & 2.4G Async Events
const fbSample = parseHfdTravelReportV1(Uint8Array.from([
  0x55, 0xfb, 33, 1, 0xb8, 0x0b, 0xb0, 0x84, 0x90, 0x06, 0x6e, 0x00, 0x23, 0x00,
]))!
assert.equal(fbSample.slot, 33)
assert.equal(fbSample.calibrated, true)
assert.equal(fbSample.minValue, 0x04b0, 'minValue masked with 0x7FFF')
assert.equal(fbSample.keyStroke, 1.1)
assert.equal(fbSample.maxStroke, 3.5)

const v2Batch = buildHfdCalibrationPollV2Batch([0, 1, 2, 3, 4, 5, 6], 1, 32)
assert.equal(v2Batch.addrStart, 24)
const v2Reply = new Uint8Array(56)
v2Reply.set([2, 0x40, 0x06, 0x6e, 0x00, 0, 0, 0], 0)
const v2Parsed = parseHfdCalibrationPollV2Reply([0, 1], v2Reply, 0)
assert.equal(v2Parsed[0].calibrated, true)
assert.equal(v2Parsed[0].keyStroke, 1.1)

assert.equal(parseHfdAsyncEvent(Uint8Array.from([0x55, 0xfc, 4]))?.type, '24g-disconnect')
assert.equal(parseHfdAsyncEvent(Uint8Array.from([0x55, 0xfc, 5]))?.type, 'factory-reset')
assert.equal(parseHfdAsyncEvent(Uint8Array.from([0x55, 0xfc, 6]))?.type, '24g-sleep')
assert.equal(parseHfdAsyncEvent(Uint8Array.from([0xa6, 0xff, 0x01]))?.type, '24g-wake')

// 14. Transport transaction & diagnostics report integration test
const mockCtrl = new MockController()
const mockInfo = await mockCtrl.connect(HFD_VID, 0xfefc, false)
assert.equal(mockInfo.connectType, '2.4g')
assert.equal(mockInfo.packetSize, 32)
await writeHfdGameMode(mockCtrl, parsedDefault.gameMode)
assert.equal(mockCtrl.log.length, 3, 'MockController logs 56B GameMode across 3 32B chunks')

class FakeHfdController implements DeviceController {
  info = { vendorId: HFD_VID, productId: 0x8033, productName: 'AK820MAX', packetSize: 32, connectType: 'usb' as const }
  isMock = false
  featureReportIds: number[] = []
  outputReportIds = [0]
  log: PacketLogEntry[] = []
  private subs = new Set<(e: PacketLogEntry) => void>()
  private id = 1
  private dropFirst = true
  onPacket(cb: (e: PacketLogEntry) => void) { this.subs.add(cb); return () => { this.subs.delete(cb) } }
  clearLog() { this.log.length = 0 }
  async connect() { return this.info }
  async disconnect() {}
  async sendFeatureReport() {}
  async listGranted() { return [] }
  async sendOutputReport(reportId: number, data: Uint8Array) {
    this.log.push({ id: this.id++, dir: 'out', transport: 'output', reportId, data: new Uint8Array(data), timestamp: Date.now() })
    if (data[0] === 0xaa && data[1] === 0x10) {
      if (this.dropFirst) { this.dropFirst = false; return } // exercise retry
      const off = data[3] | (data[4] << 8)
      const reply = new Uint8Array(32)
      reply.set(data.subarray(0, 8))
      reply[0] = 0x55
      reply.set(encodedDi.subarray(off, off + 24), 8)
      queueMicrotask(() => {
        const entry: PacketLogEntry = { id: this.id++, dir: 'in', transport: 'input', reportId: 0, data: reply, timestamp: Date.now() }
        this.log.push(entry)
        for (const cb of this.subs) cb(entry)
      })
    }
  }
}

const fakeHfd = new FakeHfdController()
const txDi = await readHfdDeviceInfo(fakeHfd)
assert.equal(txDi?.version, '1.31', 'sendHfdTransaction recovers on retry and assembles 48B DeviceInfo')
const emptyTx = await sendHfdTransaction(fakeHfd, { cmd: 0x1c, packets: buildHfdReadPackets(0x1c, 32, { packetSize: 32 }), maxRetries: 1, timeoutMs: 20 })
assert.equal(emptyTx, null, 'maxRetries=1 returns null on timeout')

const hfdReport = buildReport(fakeHfd, fakeHfd.info, 'hfd', {
  infoBlock: null,
  lighting: null,
  keymap: null,
  hfdDeviceInfo: txDi,
  hfdGameMode: parsedGame.gameMode,
  hfdLedEffect: parsedGame.lighting,
  hfdBattery: { level: 87, charging: false },
  hfdKeymapCount: 4,
})
assert.match(hfdReport.summary, /HFD DeviceInfo \(0x10\).*fw v1\.31/)
assert.match(hfdReport.summary, /HFD Battery: 87% \(discharging\)/)
assert.match(hfdReport.summary, /HFD GameMode \(0x11\): 4000 Hz/)
assert.equal(buildApplyPackets({ mode: 2, r: 255, g: 0, b: 0, brightness: 3, speed: 3, direction: 0, rainbow: false }, 'hfd')[0][1], 0x23)

// 15. Store defaults, HE profile sanitization, erased-flash macro guards, and JSON round-trip
const dSet = defaultSettings()
assert.equal(dSet.enableCapture, false)
assert.equal(dSet.demoModel, 'ak820max-he')
assert.equal(settingsStore.load().protocolFamily, 'auto')
const exportedFromStore = heProfileStore.exportOfficialJson(parsedGame)
assert.deepEqual(JSON.parse(exportedFromStore), gameJsonRaw)

assert.deepEqual(
  encodeHfdKeyBinding({ page: 'BAD' as unknown as HfdKeyBinding['page'] }),
  [0, 0, 0, 0],
  'unknown binding page falls back safely',
)
const sanitizedProfiles = cleanHeProfiles([
  {
    name: 'corrupt-keymap-test',
    lighting: parsedDefault.lighting,
    keymap: {
      0: { page: 'BAD' },
      999: { page: 'KEYBOARD', value: 4 },
      '-1': { page: 'KEYBOARD', value: 5 },
      33: { page: 'KEYBOARD', value: 20 },
    },
    fnKeymap: {
      abc: { page: 'KEYBOARD', value: 6 },
      1: { page: 'BOGUS' },
      2: { page: 'CONSUMER_KEY', value: 0x00e9 },
    },
  },
])
assert.equal(sanitizedProfiles.length, 1)
assert.deepEqual(Object.keys(sanitizedProfiles[0].keymap), ['33'])
assert.deepEqual(Object.keys(sanitizedProfiles[0].fnKeymap), ['2'])
assert.equal(encodeHfdKeymap(sanitizedProfiles[0].keymap).length, 512)

// Erased flash (0xFFFFFFFF dir offset / 0xFFFF eventWordCount) must not loop in readHfdMacros
class ErasedMacroController implements DeviceController {
  info = { vendorId: HFD_VID, productId: 0x8033, productName: 'AK820MAX', packetSize: 32, connectType: 'usb' as const }
  isMock = false
  featureReportIds: number[] = []
  outputReportIds = [0]
  log: PacketLogEntry[] = []
  private subs = new Set<(e: PacketLogEntry) => void>()
  private id = 1
  onPacket(cb: (e: PacketLogEntry) => void) { this.subs.add(cb); return () => { this.subs.delete(cb) } }
  clearLog() { this.log.length = 0 }
  async connect() { return this.info }
  async disconnect() {}
  async sendFeatureReport() {}
  async listGranted() { return [] }
  async sendOutputReport(reportId: number, data: Uint8Array) {
    this.log.push({ id: this.id++, dir: 'out', transport: 'output', reportId, data: new Uint8Array(data), timestamp: Date.now() })
    if (data[0] === 0xaa && data[1] === HFD_CMD.GET_MACRO) {
      const off = data[3] | (data[4] << 8)
      const reply = new Uint8Array(32)
      reply.set(data.subarray(0, 8))
      reply[0] = 0x55
      reply.fill(0xff, 8)
      if (off === 0) {
        // slot 0 -> 0xFFFFFFFF (erased), slot 1 -> valid offset 400 (0x0190) whose blob header is 0xFFFF (erased)
        reply[8] = 0xff; reply[9] = 0xff; reply[10] = 0xff; reply[11] = 0xff
        reply[12] = 0x90; reply[13] = 0x01; reply[14] = 0x00; reply[15] = 0x00
      }
      queueMicrotask(() => {
        const entry: PacketLogEntry = { id: this.id++, dir: 'in', transport: 'input', reportId: 0, data: reply, timestamp: Date.now() }
        this.log.push(entry)
        for (const cb of this.subs) cb(entry)
      })
    }
  }
}
const erasedMacrosCtrl = new ErasedMacroController()
const erasedMacros = await readHfdMacros(erasedMacrosCtrl)
assert.deepEqual(erasedMacros, [], 'erased 0xFFFFFFFF / 0xFFFF flash macros must safely yield []')
assert.ok(erasedMacrosCtrl.log.filter(e => e.dir === 'out').length < 25, 'must not trigger huge erased-flash read loop')

console.log('protocol ok: HFD AK820 MAX ULTRA HE codec, backup round-trip, routing, and transport verified')
