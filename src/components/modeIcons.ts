import {
  Waves, Cloud, Spline, Rainbow, Wind, Lightbulb, Zap, Radar, MoveRight, Sparkles, Flower2, RotateCw,
  AudioWaveform, Smile, CloudRain, ScanLine, ChevronsUp, Gauge, Palette, AudioLines, MonitorUp,
  PowerOff, Snowflake, Droplets, HeartPulse, Orbit, Flame, type LucideIcon,
} from 'lucide-react'

// One icon per EVision firmware lighting mode (index = mode id).
const ICONS: Record<number, LucideIcon> = {
  0: Waves, 1: Waves, 2: Cloud, 3: Spline, 4: Rainbow, 5: Wind, 6: Lightbulb, 7: Zap, 8: Radar,
  9: MoveRight, 10: Sparkles, 11: Flower2, 12: RotateCw, 13: AudioWaveform, 14: Smile, 15: CloudRain,
  16: ScanLine, 17: ChevronsUp, 18: Gauge, 20: Palette, 29: AudioLines, 30: MonitorUp,
}

// One icon per HFD (AK820 MAX ULTRA HE) lighting mode (index = mode id).
const HFD_ICONS: Record<number, LucideIcon> = {
  0: PowerOff,
  1: Lightbulb,
  2: Zap,
  3: Flame,
  4: Sparkles,
  5: Snowflake,
  6: Flower2,
  7: Wind,
  8: Rainbow,
  9: Droplets,
  10: Spline,
  11: Waves,
  12: RotateCw,
  13: AudioWaveform,
  14: Orbit,
  15: Radar,
  16: MoveRight,
  17: ChevronsUp,
  18: CloudRain,
  19: Gauge,
  128: Palette,
  254: HeartPulse,
}

export const modeIcon = (mode: number): LucideIcon => ICONS[mode] ?? Lightbulb
export const hfdModeIcon = (mode: number): LucideIcon => HFD_ICONS[mode] ?? Lightbulb
