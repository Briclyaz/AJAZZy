// Plain-text problem report behind Settings → Report a problem: app and browser,
// the keyboard's USB IDs, its info and lighting blocks, every keymap slot that
// differs from factory, and the packets sent and received this session.
import type { DeviceInfo, HfdDeviceInfo, HfdGameMode, HfdLedEffect } from './types'
import type { DeviceController } from './device'
import { defaultKeymap, hexDump, type KeyAssignment } from './protocol.ts'
import { decodeLockMask, hfdReportRateToHz } from './hfdProtocol.ts'
import { KEY_LAYOUT } from './keymap.ts'

export interface KeyboardReads {
  infoBlock: Uint8Array | null
  lighting: Uint8Array | null
  keymap: KeyAssignment[] | null
  hfdDeviceInfo?: HfdDeviceInfo | null
  hfdGameMode?: HfdGameMode | null
  hfdLedEffect?: HfdLedEffect | null
  hfdBattery?: { level: number; charging: boolean } | null
  hfdKeymapCount?: number | null
}

const h4 = (n?: number) => (n === undefined ? '?' : '0x' + n.toString(16).toUpperCase().padStart(4, '0'))
const time = (t: number) => new Date(t).toISOString().slice(11, 23)
const slotName = (slot: number) => KEY_LAYOUT.find(k => k.id === slot)?.label ?? `slot ${slot}`
const triple = (a: KeyAssignment) => a.map(b => b.toString(16).toUpperCase().padStart(2, '0')).join(' ')

const SYSTEM_MODES = ['Windows', 'macOS', 'iOS', 'Android'] as const

function formatHfdSection(out: string[], reads: KeyboardReads, info: DeviceInfo | null): void {
  const di = reads.hfdDeviceInfo
  if (di) {
    out.push(
      `HFD DeviceInfo (0x10): VID ${h4(di.vid)} PID ${h4(di.pid)} · fw v${di.version || '?'} · workMode=${di.workMode} · rtPrecision=${di.rtPrecision} · frameVer=${di.frameVersion} · lightVer=${di.lightingVersion} · macroSpace=${di.macroSpaceSize}B · profile=${di.currentProfile}/${di.maxProfile ?? 1} · fwStatus=${di.firmwareStatus} · axis=${di.axisInfo}`,
    )
  } else {
    out.push('HFD DeviceInfo (0x10): no reply')
  }

  const is24g = info?.connectType === '2.4g'
  const batLevel = reads.hfdBattery?.level ?? (is24g ? di?.batteryLevel : undefined)
  const batCharging = reads.hfdBattery?.charging ?? (is24g && di ? di.chargeStatus === 1 : undefined)
  if (batLevel !== undefined) {
    out.push(`HFD Battery: ${batLevel}% (${batCharging ? 'charging' : 'discharging'})`)
  } else {
    out.push('HFD Battery: — (USB wired)')
  }

  const gm = reads.hfdGameMode
  if (gm) {
    const locks = decodeLockMask(gm.gameMode)
    const lockList = [
      locks.isDisableWinKey ? 'Win' : '',
      locks.isDisableAltTab ? 'Alt+Tab' : '',
      locks.isDisableAltF4 ? 'Alt+F4' : '',
    ].filter(Boolean)
    const osName = SYSTEM_MODES[gm.systemMode] ?? `OS#${gm.systemMode}`
    out.push(
      `HFD GameMode (0x11): ${hfdReportRateToHz(gm.reportRate)} Hz (code ${gm.reportRate})${gm.wirelessReportRate ? ` · 2.4G ${gm.wirelessReportRate} Hz` : ''} · deadZone=${gm.topDeadZone}/${gm.bottomDeadZone} mm · stability=${gm.stabilityMode} · autoCal=${gm.autoCalibration} · nkro=${gm.nkroSwitch} · sleep=${gm.sleepTime}m · ${osName} · locks=[${lockList.join(', ') || 'none'}] · pushBtn=${gm.pushButtonMode}${gm.officeMode !== undefined ? ` · office=${gm.officeMode}` : ''}${gm.lightPositionControl !== undefined ? ` · lightZone=${gm.lightPositionControl}` : ''}`,
    )
  } else {
    out.push('HFD GameMode (0x11): no reply')
  }

  const led = reads.hfdLedEffect
  if (led) {
    out.push(
      `HFD Lighting (0x13): mode=${led.mode} · RGB=(${led.red},${led.green},${led.blue}) · colorMode=${led.colorMode} · bright=${led.brightness} · speed=${led.speed} · dir=${led.direction}`,
    )
  }

  if (typeof reads.hfdKeymapCount === 'number') {
    out.push(`HFD Keymap (0x12): ${reads.hfdKeymapCount} non-default binding(s)`)
  }
}

export function buildReport(controller: DeviceController, info: DeviceInfo | null, family: string, reads: KeyboardReads | null) {
  const out: string[] = []
  const appVer = typeof __APP_VERSION__ === 'string' ? __APP_VERSION__ : 'dev'
  const ua = typeof navigator !== 'undefined' ? navigator.userAgent : 'node'
  out.push(`AJAZZy v${appVer} · ${new Date().toISOString()}`)
  out.push(`Browser: ${ua}`)
  out.push(info
    ? `Device: ${info.productName} · VID ${h4(info.vendorId)} PID ${h4(info.productId)} · usage page ${h4(info.usagePage)}${info.connectType ? ` · ${info.connectType.toUpperCase()}` : ''}${info.packetSize ? ` · pkt ${info.packetSize}B` : ''} · output [${info.outputReportIds?.join(', ') ?? ''}] feature [${info.featureReportIds?.join(', ') ?? ''}] · ${family}`
    : 'Device: not connected')
  if (reads) {
    if (family === 'hfd') {
      formatHfdSection(out, reads, info)
    } else {
      out.push(`Info block (03 22): ${reads.infoBlock ? hexDump(reads.infoBlock) : 'no reply'}`)
      out.push(`Lighting block (05 1D): ${reads.lighting ? hexDump(reads.lighting) : 'no reply'}`)
      if (!reads.keymap) out.push('Keymap (07): no reply')
      else {
        const factory = defaultKeymap()
        const diff = reads.keymap.map((a, i) => [a, i] as const).filter(([a, i]) => triple(a) !== triple(factory[i]))
        out.push(`Keymap (07): ${diff.length} key(s) differ from factory`)
        diff.forEach(([a, i]) => out.push(`  ${slotName(i)} (slot ${i}): ${triple(a)}, factory ${triple(factory[i])}`))
      }
    }
  }
  const summary = out.join('\n')
  const log = controller.log.slice(-400)
  const packets = [`Packets this session (last ${log.length}):`,
    ...log.map(e => `${time(e.timestamp)} ${e.dir === 'in' ? 'IN ' : 'OUT'} rid=${e.reportId} ${hexDump(e.data)}`)].join('\n')
  const title = `Problem report: ${info ? `${h4(info.vendorId)}:${h4(info.productId)}` : 'not connected'} v${appVer}`
  return { title, summary, full: `${summary}\n\n${packets}` }
}
